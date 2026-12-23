//! Import from Font Book: its font collections (the ones in the sidebar of Apple's Font Book)
//! become Kernship tags with the same names, holding the fonts Kernship knows. Read through
//! macOS's own NSFontCollection API; Font Book's data is never changed.
use crate::app::KernshipApp;
use crate::model::{new_id, Tag};
use std::collections::HashMap;

/// JavaScript for Automation: { collection name: [PostScript names] } as JSON.
const SCRIPT: &str = r#"ObjC.import('AppKit');
var out = {};
var names = ObjC.deepUnwrap($.NSFontCollection.allFontCollectionNames) || [];
names.forEach(function (n) {
  if (n.indexOf('com.apple.') === 0) return;
  var c = $.NSFontCollection.fontCollectionWithName(n);
  if (!c || c.isNil()) return;
  var d = c.matchingDescriptors;
  var ps = [];
  if (d && !d.isNil()) {
    for (var i = 0; i < d.count; i++) {
      var v = d.objectAtIndex(i).objectForKey($.NSFontNameAttribute);
      if (v && !v.isNil()) ps.push(ObjC.unwrap(v));
    }
  }
  out[n] = ps;
});
JSON.stringify(out);"#;

/// Font Book's collections, by name, with the PostScript names of their fonts.
pub fn collections() -> Result<Vec<(String, Vec<String>)>, String> {
    let out = std::process::Command::new("osascript")
        .args(["-l", "JavaScript", "-e", SCRIPT])
        .output()
        .map_err(|_| "Font Book's collections could not be read.".to_string())?;
    if !out.status.success() {
        return Err("Font Book's collections could not be read.".into());
    }
    let map: HashMap<String, Vec<String>> = serde_json::from_slice(&out.stdout).map_err(|_| "Font Book's collections could not be read.".to_string())?;
    let mut v: Vec<(String, Vec<String>)> = map.into_iter().collect();
    v.sort_by_key(|(n, _)| n.to_lowercase());
    Ok(v)
}

/// Tags from collections: (tags created or extended, fonts placed, PostScript names Kernship
/// does not have). A tag of the same name gets the fonts added.
pub fn apply(tags: &mut Vec<Tag>, collections: &[(String, Vec<String>)], ids_by_ps: &HashMap<String, Vec<String>>) -> (usize, usize, usize) {
    let (mut made, mut placed, mut unknown) = (0, 0, 0);
    for (name, names) in collections {
        let mut ids: Vec<String> = Vec::new();
        for ps in names {
            match ids_by_ps.get(&ps.to_lowercase()) {
                Some(found) => ids.extend(found.iter().cloned()),
                None => unknown += 1,
            }
        }
        if ids.is_empty() {
            continue;
        }
        let tag = match tags.iter().position(|t| t.name.eq_ignore_ascii_case(name)) {
            Some(i) => &mut tags[i],
            None => {
                tags.push(Tag { id: new_id(), name: name.clone(), font_ids: vec![] });
                tags.last_mut().unwrap()
            }
        };
        made += 1;
        for id in ids {
            if !tag.font_ids.contains(&id) {
                tag.font_ids.push(id);
                placed += 1;
            }
        }
    }
    (made, placed, unknown)
}

impl KernshipApp {
    /// File › Import Font Book Collections.
    pub fn import_font_book(&mut self, now: f64) {
        let cols = match collections() {
            Ok(c) => c,
            Err(e) => {
                self.toast(e, now);
                return;
            }
        };
        if cols.is_empty() {
            self.toast("Font Book has no collections of its own to import.", now);
            return;
        }
        let mut ids_by_ps: HashMap<String, Vec<String>> = HashMap::new();
        for f in self.all.iter().filter(|f| !f.ps_name.is_empty()) {
            ids_by_ps.entry(f.ps_name.to_lowercase()).or_default().push(f.id.clone());
        }
        let (made, placed, unknown) = apply(&mut self.st.tags, &cols, &ids_by_ps);
        self.dirty = true;
        self.save_soon(now);
        let mut msg = format!("Font Book: {made} {} as tags, {placed} fonts placed", if made == 1 { "collection" } else { "collections" });
        if unknown > 0 {
            msg.push_str(&format!(", {unknown} not in Kernship"));
        }
        self.toast(msg, now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collections_become_tags_and_merge_by_name() {
        let mut tags = vec![Tag { id: "t".into(), name: "Web".into(), font_ids: vec!["a".into()] }];
        let ids: HashMap<String, Vec<String>> = [("lato-regular".to_string(), vec!["a".to_string()]), ("lato-bold".to_string(), vec!["b".to_string(), "b2".to_string()])].into();
        let cols = vec![("web".to_string(), vec!["Lato-Regular".into(), "Lato-Bold".into(), "Missing-One".into()]), ("Empty".to_string(), vec!["Nope".into()])];
        let (made, placed, unknown) = apply(&mut tags, &cols, &ids);
        assert_eq!((made, placed, unknown), (1, 2, 2));
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].font_ids, vec!["a", "b", "b2"]);
    }

    /// Reads this Mac's Font Book collections: cargo test --release -- --ignored font_book --nocapture
    #[test]
    #[ignore]
    fn reads_font_book() {
        for (n, ps) in collections().expect("collections") {
            println!("{n}: {}", ps.len());
        }
    }
}
