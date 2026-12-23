//! The Library Health view: duplicates, conflicts and missing files, each with what can be
//! done about it (see health.rs).
use crate::app::{Dialog, KernshipApp};
use crate::health::{removable, Duplicates};
use crate::model::Source;
use crate::theme::*;
use egui::{vec2, RichText, Sense, Ui};

/// "/Users/name/Kernship/Libraries/x.otf" → "~/Kernship/Libraries/x.otf".
fn short_path(p: &std::path::Path) -> String {
    match dirs::home_dir().and_then(|h| p.strip_prefix(h).ok().map(|r| r.to_path_buf())) {
        Some(rel) => format!("~/{}", rel.display()),
        None => p.display().to_string(),
    }
}

fn format_of(p: &std::path::Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_uppercase()).unwrap_or_else(|| "—".into())
}

/// A column `w` wide, its text left-aligned and cut with "…" when too long.
fn cell(ui: &mut Ui, w: f32, text: RichText) {
    ui.allocate_ui_with_layout(vec2(w, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_width(w);
        ui.add(egui::Label::new(text).truncate());
    });
}

fn heading(ui: &mut Ui, text: &str, n: usize) {
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(text).font(ui_bold(15.0)).color(pal().ink));
        ui.label(RichText::new(crate::ui_main::thousands(n)).font(ui_font(13.0)).color(pal().dim));
    });
    ui.add_space(6.0);
}

fn note(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).font(ui_font(13.0)).color(pal().dim)).wrap());
}

fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new().fill(pal().panel).corner_radius(CARD_RADIUS).inner_margin(egui::Margin::symmetric(14, 12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    });
    ui.add_space(8.0);
}

/// One copy of a font: what happens to it, then its version, format, place and file.
fn copy_row(app: &KernshipApp, ui: &mut Ui, i: usize, keep: usize, trash: bool) -> bool {
    let c = pal();
    let f = &app.all[i];
    let kept = i == keep;
    let fate = if kept {
        "Keep"
    } else if !removable(f) {
        "Stays (macOS)"
    } else if trash {
        "To the Trash"
    } else {
        "Leaves Kernship"
    };
    let place = match &f.source {
        Source::Library(id) => app.library_name(id),
        Source::System => "macOS".into(),
        Source::Google => "Google Fonts".into(),
    };
    let path = f.path.as_deref().map(short_path).unwrap_or_default();
    let version = crate::health::version_text(&f.version);
    let on = app.is_active(f) && f.source != Source::System;
    let resp = ui
        .horizontal(|ui| {
            // the choice: a ring, filled for the copy kept; any copy can be chosen, and a macOS
            // copy chosen to stay sends the library copies away (macOS copies are never removed)
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
            let ctr = r.center();
            if kept {
                ui.painter().circle_filled(ctr, 5.0, c.ink);
            } else {
                ui.painter().circle_stroke(ctr, 5.0, hairline(c.dim));
            }
            let col = if kept { c.ink } else { c.dim };
            cell(ui, 120.0, RichText::new(fate).font(if kept { ui_bold(13.0) } else { ui_font(13.0) }).color(col));
            cell(ui, 70.0, RichText::new(if version.is_empty() { "—".to_string() } else { format!("v{version}") }).font(ui_font(13.0)).color(c.ink));
            cell(ui, 44.0, RichText::new(format_of(f.path.as_deref().unwrap_or(std::path::Path::new("")))).font(ui_font(12.5)).color(c.dim));
            cell(ui, 130.0, RichText::new(place).font(ui_medium(13.0)).color(c.ink));
            if on {
                ui.label(RichText::new("On").font(ui_bold(12.0)).color(c.ink));
            }
            ui.add(egui::Label::new(RichText::new(path).font(egui::FontId::monospace(11.5)).color(c.faint)).truncate());
        })
        .response;
    let resp = ui.interact(resp.rect, ui.id().with(("health-copy", i)), Sense::click());
    if resp.hovered() && !kept {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.on_hover_text(if kept { "The copy that stays" } else { "Keep this copy instead" }).clicked() && !kept
}

fn duplicates(app: &mut KernshipApp, ui: &mut Ui, groups: &[Duplicates], now: f64) {
    heading(ui, "Duplicates", groups.len());
    note(ui, "The same font in more than one file. One copy stays, chosen by the highest version, then OpenType over TrueType, then the copy that is on; click another copy to keep it instead. Copies installed in macOS are never removed.");
    ui.add_space(10.0);
    for g in groups {
        let keep = app.health_keeper(g);
        // the copies that leave if this group is cleaned up, and which of their files go to the Trash
        let (plan, _, _) = app.cleanup_plan(std::slice::from_ref(g));
        let leaving: Vec<String> = plan.iter().flat_map(|(_, r)| r.iter().cloned()).collect();
        let mut choose: Option<String> = None;
        let mut clean = false;
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(app.all[keep].display_name()).font(ui_bold(14.0)).color(pal().ink));
                ui.label(RichText::new(&g.ps_name).font(egui::FontId::monospace(12.0)).color(pal().dim));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if button(ui, "Clean Up", Btn::Plain) {
                        clean = true;
                    }
                });
            });
            ui.add_space(4.0);
            for &i in &g.copies {
                let trash = app.trashable(&app.all[i].id, &leaving).is_some();
                if copy_row(app, ui, i, keep, trash) {
                    choose = Some(app.all[i].id.clone());
                }
            }
        });
        if let Some(id) = choose {
            app.health_keep.insert(g.ps_name.to_lowercase(), id);
        }
        if clean {
            let (plan, trash, bytes) = app.cleanup_plan(std::slice::from_ref(g));
            app.dialog = Dialog::CleanUpDuplicates { plan, trash, bytes };
        }
    }
    let _ = now;
}

fn conflicts(app: &mut KernshipApp, ui: &mut Ui, groups: &[Vec<usize>], now: f64) {
    heading(ui, "Conflicts", groups.len());
    note(ui, "Two copies of the same font are on at once, so each app picks either one. Turning off the extra copies leaves on the best one; copies installed in macOS stay on.");
    ui.add_space(10.0);
    let fixable: Vec<Vec<usize>> = groups.iter().filter(|g| g.iter().skip(1).any(|&i| removable(&app.all[i]))).cloned().collect();
    if !fixable.is_empty() && button(ui, &format!("Turn Off Extra Copies ({})", fixable.len()), Btn::Plain) {
        app.fix_conflicts(&fixable, now);
    }
    ui.add_space(8.0);
    for g in groups {
        card(ui, |ui| {
            ui.label(RichText::new(app.all[g[0]].display_name()).font(ui_bold(14.0)).color(pal().ink));
            for &i in g {
                let f = &app.all[i];
                let place = match &f.source {
                    Source::Library(id) => app.library_name(id),
                    Source::System => "macOS".into(),
                    Source::Google => "Google Fonts".into(),
                };
                ui.horizontal(|ui| {
                    cell(ui, 130.0, RichText::new(place).font(ui_medium(13.0)).color(pal().ink));
                    ui.add(egui::Label::new(RichText::new(f.path.as_deref().map(short_path).unwrap_or_default()).font(egui::FontId::monospace(11.5)).color(pal().faint)).truncate());
                });
            }
        });
    }
}

fn missing(app: &mut KernshipApp, ui: &mut Ui, ids: &[usize], now: f64) {
    heading(ui, "Missing Files", ids.len());
    note(ui, "These library fonts point to files that are no longer on disk. Removing them from Kernship deletes nothing.");
    ui.add_space(10.0);
    if button(ui, &format!("Remove from Kernship ({})", ids.len()), Btn::Plain) {
        let ids: Vec<String> = ids.iter().map(|&i| app.all[i].id.clone()).collect();
        app.forget_missing(&ids, now);
    }
    ui.add_space(8.0);
    card(ui, |ui| {
        for &i in ids {
            let f = &app.all[i];
            ui.horizontal(|ui| {
                cell(ui, 220.0, RichText::new(f.display_name()).font(ui_medium(13.0)).color(pal().ink));
                ui.add(egui::Label::new(RichText::new(f.path.as_deref().map(short_path).unwrap_or_default()).font(egui::FontId::monospace(11.5)).color(pal().faint)).truncate());
            });
        }
    });
}

pub fn draw(app: &mut KernshipApp, ui: &mut Ui, rect: egui::Rect, now: f64) {
    let report = app.health();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(4.0, 0.0))));
    egui::ScrollArea::vertical().id_salt("health-scroll").auto_shrink([false, false]).show(&mut child, |ui| {
        ui.set_width(ui.available_width() - 16.0);
        if report.issues() == 0 {
            ui.add_space(rect.height() * 0.32);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Nothing needs a look").font(ui_bold(18.0)).color(pal().ink));
                ui.add_space(4.0);
                ui.label(RichText::new("No duplicates, no conflicts, no missing files.").font(ui_font(13.5)).color(pal().dim));
            });
            return;
        }
        ui.add_space(6.0);
        if !report.duplicates.is_empty() {
            let (plan, trash, bytes) = app.cleanup_plan(&report.duplicates);
            let copies: usize = plan.iter().map(|(_, r)| r.len()).sum();
            ui.horizontal(|ui| {
                note(ui, &format!("{} extra {} of {} {} can go.", copies, if copies == 1 { "copy" } else { "copies" }, plan.len(), if plan.len() == 1 { "font" } else { "fonts" }));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if button(ui, "Clean Up All Duplicates", Btn::Primary) {
                        app.dialog = Dialog::CleanUpDuplicates { plan, trash, bytes };
                    }
                });
            });
            duplicates(app, ui, &report.duplicates, now);
        }
        if !report.conflicts.is_empty() {
            conflicts(app, ui, &report.conflicts, now);
        }
        if !report.missing.is_empty() {
            missing(app, ui, &report.missing, now);
        }
        ui.add_space(24.0);
    });
}
