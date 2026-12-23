//! Library Health: what in the font collection needs a look.
//!
//! - **Duplicates**: the same font (PostScript name) in more than one file. One copy is kept,
//!   chosen by fixed rules (highest version, then OpenType over TrueType, then the one that is
//!   on, then the newest); the other copies in Kernship's libraries can go to the Trash. Copies
//!   installed in macOS are shown but never touched.
//! - **Conflicts**: two copies of the same font switched on at once; apps then pick either one.
//! - **Missing files**: library fonts whose file is no longer on disk.
use crate::model::{FontFace, Source};
use std::collections::HashMap;
use std::path::Path;

/// One group of copies of the same font, as indices into the list it was read from.
#[derive(Clone, Debug, PartialEq)]
pub struct Duplicates {
    pub ps_name: String,
    /// Every copy, the one to keep first.
    pub copies: Vec<usize>,
}

impl Duplicates {
    /// The copy the rules keep.
    pub fn keep(&self) -> usize {
        self.copies[0]
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    /// Groups with at least one library copy that can go.
    pub duplicates: Vec<Duplicates>,
    /// Groups of copies that are on at the same time.
    pub conflicts: Vec<Vec<usize>>,
    /// Library fonts whose file is gone.
    pub missing: Vec<usize>,
}

impl Report {
    pub fn issues(&self) -> usize {
        self.duplicates.len() + self.conflicts.len() + self.missing.len()
    }
}

/// The number of a font version as written: "Version 2.003;hotconv" → "2.003".
pub fn version_text(v: &str) -> String {
    let s = v.trim();
    let s = s.strip_prefix("Version").or_else(|| s.strip_prefix("version")).unwrap_or(s).trim_start();
    s.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<String>().trim_matches('.').to_string()
}

/// A version for comparing. Font versions are decimals (the head table's fixed-point
/// revision): 1.050 is 1.05 and 1.10 is newer than 1.050. The fraction is read to six places;
/// further parts, if any, follow. Missing or unreadable versions sort first.
pub fn version_key(v: &str) -> Vec<u32> {
    let text = version_text(v);
    let mut parts = text.split('.');
    let mut key = vec![parts.next().and_then(|p| p.parse().ok()).unwrap_or(0)];
    if let Some(frac) = parts.next() {
        let digits: String = frac.chars().chain(std::iter::repeat('0')).take(6).collect();
        key.push(digits.parse().unwrap_or(0));
    }
    key.extend(parts.map(|p| p.parse().unwrap_or(0)));
    while key.last() == Some(&0) {
        key.pop();
    }
    key
}

/// OpenType (CFF) before TrueType before collections and anything else.
pub fn format_rank(path: &Path) -> u8 {
    match path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref() {
        Some("otf") => 3,
        Some("ttf") => 2,
        Some("ttc" | "otc") => 1,
        _ => 0,
    }
}

/// A copy Kernship may move to the Trash: a font of one of its libraries.
pub fn removable(f: &FontFace) -> bool {
    matches!(f.source, Source::Library(_))
}

/// Reads the list. `active` says whether a font is on (system fonts always are).
/// `managed` says whether a copy sits in one of Kernship's library folders: between copies
/// otherwise equal, that one stays.
pub fn analyse(all: &[FontFace], active: impl Fn(&FontFace) -> bool, managed: impl Fn(&FontFace) -> bool, exists: impl Fn(&Path) -> bool) -> Report {
    let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
    let mut report = Report::default();
    for (i, f) in all.iter().enumerate() {
        if f.icon_font {
            continue;
        }
        let Some(path) = &f.path else { continue };
        if removable(f) && !exists(path) {
            report.missing.push(i);
            continue;
        }
        if f.ps_name.trim().is_empty() {
            continue;
        }
        by_name.entry(f.ps_name.to_lowercase()).or_default().push(i);
    }
    let mut names: Vec<&String> = by_name.keys().collect();
    names.sort();
    for name in names {
        let group = &by_name[name];
        // One entry per file: the same file listed twice is not a duplicate.
        let mut copies: Vec<usize> = Vec::new();
        for &i in group {
            if !copies.iter().any(|&j| all[j].path == all[i].path) {
                copies.push(i);
            }
        }
        if copies.len() < 2 {
            continue;
        }
        copies.sort_by(|&a, &b| {
            let (fa, fb) = (&all[a], &all[b]);
            let rank = |f: &FontFace| (version_key(&f.version), format_rank(f.path.as_deref().unwrap_or(Path::new(""))), active(f), managed(f), f.added);
            rank(fb).cmp(&rank(fa)).then_with(|| fa.path.cmp(&fb.path))
        });
        let on: Vec<usize> = copies.iter().copied().filter(|&i| active(&all[i])).collect();
        // copies of macOS's own are its business: a conflict needs a library copy in it
        if on.len() > 1 && on.iter().any(|&i| removable(&all[i])) {
            report.conflicts.push(on);
        }
        if copies[1..].iter().any(|&i| removable(&all[i])) {
            report.duplicates.push(Duplicates { ps_name: all[copies[0]].ps_name.clone(), copies });
        }
    }
    report
}

/// Moves `path` into the person's Trash (~/.Trash), under a free name. Returns false when it
/// cannot (another volume, no permission); the file is then left where it is.
pub fn move_to_trash(path: &Path) -> bool {
    let Some(trash) = dirs::home_dir().map(|h| h.join(".Trash")) else { return false };
    let _ = std::fs::create_dir_all(&trash);
    let Some(name) = path.file_name() else { return false };
    let mut target = trash.join(name);
    let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let mut n = 2;
    while target.exists() {
        target = trash.join(format!("{stem} {n}{ext}"));
        n += 1;
    }
    std::fs::rename(path, &target).is_ok()
}

// ----- what the app does with the report -----

use crate::app::KernshipApp;
use crate::model::ActivatedBy;
use std::rc::Rc;

impl KernshipApp {
    /// The report, read once after each change to the fonts.
    pub fn health(&self) -> Rc<Report> {
        if let Some(r) = self.health_cache.borrow().as_ref() {
            return r.clone();
        }
        let managed = |f: &FontFace| match (&f.source, &f.path) {
            (Source::Library(id), Some(p)) => self.st.libraries.iter().any(|l| &l.id == id && p.starts_with(&l.location)),
            _ => false,
        };
        let r = Rc::new(analyse(&self.all, |f| self.is_active(f), managed, |p| p.exists()));
        *self.health_cache.borrow_mut() = Some(r.clone());
        r
    }

    /// The copy to keep in a group: the person's choice, or the rules'.
    pub fn health_keeper(&self, g: &Duplicates) -> usize {
        if let Some(id) = self.health_keep.get(&g.ps_name.to_lowercase()) {
            if let Some(&i) = g.copies.iter().find(|&&i| &self.all[i].id == id) {
                return i;
            }
        }
        g.keep()
    }

    /// A library copy whose file sits in its library's own folder, shared with no other entry:
    /// that file can go to the Trash. Other copies only leave Kernship.
    pub fn trashable(&self, id: &str, leaving: &[String]) -> Option<std::path::PathBuf> {
        let f = self.st.library_fonts.iter().find(|f| f.id == id)?;
        let (Some(p), Source::Library(lib)) = (&f.path, &f.source) else { return None };
        let inside = self.st.libraries.iter().any(|l| &l.id == lib && p.starts_with(&l.location));
        let shared = self.st.library_fonts.iter().any(|o| !leaving.contains(&o.id) && o.id != f.id && o.path.as_ref() == Some(p));
        (inside && !shared).then(|| p.clone())
    }

    /// For these groups: (copy kept, library copies removed), with how many files go to the
    /// Trash and their size.
    pub fn cleanup_plan(&self, groups: &[Duplicates]) -> (Vec<(String, Vec<String>)>, usize, u64) {
        let mut plan = Vec::new();
        for g in groups {
            let keep = self.health_keeper(g);
            let remove: Vec<String> = g.copies.iter().filter(|&&i| i != keep && removable(&self.all[i])).map(|&i| self.all[i].id.clone()).collect();
            if !remove.is_empty() {
                plan.push((self.all[keep].id.clone(), remove));
            }
        }
        let leaving: Vec<String> = plan.iter().flat_map(|(_, r)| r.iter().cloned()).collect();
        let files: Vec<std::path::PathBuf> = leaving.iter().filter_map(|id| self.trashable(id, &leaving)).collect();
        let bytes = files.iter().filter_map(|p| std::fs::metadata(p).ok()).map(|m| m.len()).sum();
        (plan, files.len(), bytes)
    }

    /// Carries stars, tags, sets and the category of `from` over to `to`.
    fn carry_over(&mut self, from: &str, to: &str) {
        if self.st.starred.remove(from) {
            self.st.starred.insert(to.to_string());
        }
        for t in self.st.tags.iter_mut() {
            if t.font_ids.iter().any(|i| i == from) {
                t.font_ids.retain(|i| i != from);
                if !t.font_ids.iter().any(|i| i == to) {
                    t.font_ids.push(to.to_string());
                }
            }
        }
        for l in self.st.libraries.iter_mut() {
            for c in l.collections.iter_mut() {
                if c.font_ids.iter().any(|i| i == from) {
                    c.font_ids.retain(|i| i != from);
                    if !c.font_ids.iter().any(|i| i == to) {
                        c.font_ids.push(to.to_string());
                    }
                }
            }
        }
        if let Some(cat) = self.st.categories.remove(from) {
            self.st.categories.entry(to.to_string()).or_insert(cat);
        }
    }

    /// Removes the extra copies: their stars, tags and sets go to the copy kept, a copy that
    /// was on hands that over too, and their files go to the Trash when they sit in a
    /// Kernship library folder.
    pub fn clean_duplicates(&mut self, plan: &[(String, Vec<String>)], now: f64) {
        let leaving: Vec<String> = plan.iter().flat_map(|(_, r)| r.iter().cloned()).collect();
        let files: Vec<(String, std::path::PathBuf)> = leaving.iter().filter_map(|id| self.trashable(id, &leaving).map(|p| (id.clone(), p))).collect();
        for (keep, remove) in plan {
            for r in remove {
                self.carry_over(r, keep);
                if let Some(by) = self.st.active.get(r).map(|e| e.by) {
                    self.set_active_by(std::slice::from_ref(r), false, by, now);
                    let keep_on = self.font(keep).map(|f| self.is_active(f)).unwrap_or(true);
                    if !keep_on {
                        self.set_active_by(std::slice::from_ref(keep), true, by, now);
                    }
                }
            }
        }
        let mut trashed = 0;
        let mut stayed = 0;
        for (_, p) in &files {
            if move_to_trash(p) {
                trashed += 1;
            } else {
                stayed += 1;
            }
        }
        self.st.library_fonts.retain(|f| !leaving.contains(&f.id));
        for id in &leaving {
            self.st.used.remove(id);
        }
        self.dirty = true;
        self.save_soon(now);
        let mut msg = format!("{} {} removed", leaving.len(), if leaving.len() == 1 { "copy" } else { "copies" });
        if trashed > 0 {
            msg.push_str(&format!(", {trashed} in the Trash"));
        }
        if stayed > 0 {
            msg.push_str(&format!(", {stayed} left on disk"));
        }
        self.toast(msg, now);
    }

    /// Turns off the copies of a font that are on besides the best one (macOS copies stay).
    pub fn fix_conflicts(&mut self, groups: &[Vec<usize>], now: f64) {
        let mut off: Vec<(String, ActivatedBy)> = Vec::new();
        for g in groups {
            for &i in g.iter().skip(1) {
                let f = &self.all[i];
                if let (true, Some(e)) = (removable(f), self.st.active.get(&f.id)) {
                    off.push((f.id.clone(), e.by));
                }
            }
        }
        for (id, by) in &off {
            self.set_active_by(std::slice::from_ref(id), false, *by, now);
        }
        self.dirty = true;
        self.toast(format!("{} extra {} turned off", off.len(), if off.len() == 1 { "copy" } else { "copies" }), now);
    }

    /// Forgets library fonts whose file is gone.
    pub fn forget_missing(&mut self, ids: &[String], now: f64) {
        for id in ids {
            self.st.active.remove(id);
            self.st.starred.remove(id);
            self.st.used.remove(id);
        }
        for t in self.st.tags.iter_mut() {
            t.font_ids.retain(|i| !ids.contains(i));
        }
        self.st.library_fonts.retain(|f| !ids.contains(&f.id));
        self.remove_from_sets(ids, now);
        self.toast(format!("{} missing {} removed from Kernship", ids.len(), if ids.len() == 1 { "font" } else { "fonts" }), now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn face(id: &str, ps: &str, path: &str, version: &str, source: Source) -> FontFace {
        let mut f: FontFace = serde_json::from_str(r#"{"id":"","family":"","style":"","full_name":"","ps_name":"","path":null,"index":0,"weight":400,"italic":false,"source":"System","category":"SansSerif","gf_variant":null,"version":"","designer":"","copyright":"","license":"","manufacturer":"","glyph_count":0,"monospaced":false,"icon_font":false,"variable":false,"popularity":0,"date_added":""}"#).unwrap();
        f.id = id.into();
        f.ps_name = ps.into();
        f.path = Some(PathBuf::from(path));
        f.version = version.into();
        f.source = source;
        f
    }

    fn lib() -> Source {
        Source::Library("L".into())
    }

    #[test]
    fn reads_versions_as_numbers() {
        assert_eq!(version_text("Version 2.003;hotconv 1.0"), "2.003");
        assert_eq!(version_key("Version 1.050"), version_key("1.05"));
        assert!(version_key("Version 1.10") > version_key("Version 1.050"));
        // decimals: 1.9 is 1.900, newer than 1.10
        assert!(version_key("Version 1.9") > version_key("Version 1.10"));
        assert!(version_key("2.1.3") > version_key("2.1"));
        assert_eq!(version_key("Version 2.000"), version_key("2"));
        assert_eq!(version_key("junk"), Vec::<u32>::new());
    }

    #[test]
    fn keeps_the_highest_version_then_opentype() {
        let all = vec![
            face("a", "Inter-Bold", "/l/Inter-Bold.ttf", "Version 3.019", lib()),
            face("b", "Inter-Bold", "/l/Inter-Bold.otf", "Version 3.019", lib()),
            face("c", "Inter-Bold", "/l/old/Inter-Bold.otf", "Version 3.001", lib()),
        ];
        let r = analyse(&all, |_| false, |_| false, |_| true);
        assert_eq!(r.duplicates.len(), 1);
        assert_eq!(r.duplicates[0].copies, vec![1, 0, 2]);
        assert!(r.conflicts.is_empty() && r.missing.is_empty());
    }

    #[test]
    fn macos_copies_count_but_are_never_removable() {
        let all = vec![
            face("s", "Helvetica", "/System/Library/Fonts/Helvetica.ttc", "Version 17", Source::System),
            face("l", "Helvetica", "/l/Helvetica.ttf", "Version 1", lib()),
        ];
        let r = analyse(&all, |f| f.source == Source::System, |_| false, |_| true);
        assert_eq!(r.duplicates[0].keep(), 0);
        // only macOS copies besides the kept one: nothing to clean up
        let only_system = vec![all[0].clone(), face("s2", "Helvetica", "/Library/Fonts/Helvetica.ttc", "Version 1", Source::System)];
        let r2 = analyse(&only_system, |_| true, |_| false, |_| true);
        assert!(r2.duplicates.is_empty() && r2.conflicts.is_empty());
    }

    #[test]
    fn finds_conflicts_and_missing_files() {
        let all = vec![
            face("a", "Lato-Regular", "/l/a/Lato-Regular.ttf", "1", lib()),
            face("b", "Lato-Regular", "/l/b/Lato-Regular.ttf", "2", lib()),
            face("m", "Gone-Regular", "/l/Gone-Regular.otf", "1", lib()),
        ];
        let r = analyse(&all, |_| true, |_| false, |p| !p.ends_with("Gone-Regular.otf"));
        assert_eq!(r.conflicts, vec![vec![1, 0]]);
        assert_eq!(r.missing, vec![2]);
        assert_eq!(r.issues(), 3);
    }

    #[test]
    fn between_equal_copies_the_one_in_a_library_folder_stays() {
        let all = vec![face("d", "Lato-Bold", "/Desktop/Lato-Bold.ttf", "1", lib()), face("k", "Lato-Bold", "/Kernship/Lato-Bold.ttf", "1", lib())];
        let r = analyse(&all, |_| false, |f| f.id == "k", |_| true);
        assert_eq!(r.duplicates[0].keep(), 1);
    }

    #[test]
    fn the_same_file_twice_is_not_a_duplicate() {
        let all = vec![face("a", "Lato-Regular", "/l/Lato-Regular.ttf", "1", lib()), face("b", "Lato-Regular", "/l/Lato-Regular.ttf", "1", lib())];
        assert!(analyse(&all, |_| false, |_| false, |_| true).duplicates.is_empty());
    }
}
