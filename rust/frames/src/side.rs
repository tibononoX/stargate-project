//! The header (the video's name, Open), the settings down the left (the spacing, the shots, the tiles, the frames chosen and flagged) and the figures
//! along the bottom, as the gate room's computer has them (docs/UI_STYLE.md: headings after a lime square, rows parted by faint lines,
//! tiles of figures in a strip, in rows where the width is short). Each "?" says its part's words of the help page (`page::HELP`).
use egui::{Align2, Color32, Rect, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use crate::app::{Choice, FrameTiles, Seen, TILE};
use crate::outside;
use crate::page::HELP;
use crate::spacing::{Rate, THRESHOLD, time_written};

/// A figure of the strip, its least width, points.
const FIGURE: f32 = 7.0 * UNIT;

/// The rates one may pick in place of the video's: films' and episodes' (NTSC's 1000/1001 ones), PAL's.
const RATES: [(u32, u32); 8] = [(24000, 1001), (24, 1), (25, 1), (30000, 1001), (30, 1), (50, 1), (60000, 1001), (60, 1)];

pub fn head(ui: &mut Ui, r: Rect, app: &mut FrameTiles) {
    let p = ui.painter();
    p.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(2.0, look::LINE));
    // (The tool's name is the window's, or the tab's: here the video's, after a lime square.)
    p.rect_filled(Rect::from_center_size(pos2(r.left() + 0.25 * UNIT, r.center().y), vec2(0.5 * UNIT, 0.5 * UNIT)), 0.0, look::LIME);
    let right = Rect::from_min_max(pos2(r.right() - 26.0 * UNIT, r.top()), r.max);
    let named = Rect::from_min_max(pos2(r.left() + 1.1 * UNIT, r.top()), pos2(right.left() - UNIT, r.bottom()));
    p.with_clip_rect(named.intersect(ui.clip_rect())).text(pos2(named.left(), r.center().y), Align2::LEFT_CENTER, name(app), look::read(1.1), look::WHITE);
    ui.scope_builder(egui::UiBuilder::new().max_rect(right), |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            look::help(ui, HELP.about);
            head_buttons(ui, app, true);
        });
    });
}

/// The header in a column: the video's name, its buttons under it.
pub fn head_column(ui: &mut Ui, app: &mut FrameTiles) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(0.5 * UNIT, 0.5 * UNIT), egui::Sense::hover());
        ui.painter().rect_filled(r, 0.0, look::LIME);
        ui.add(egui::Label::new(egui::RichText::new(name(app)).font(look::read(1.1)).color(look::WHITE)).truncate());
    });
    ui.horizontal_wrapped(|ui| {
        head_buttons(ui, app, false);
        look::help(ui, HELP.about);
    });
}

fn name(app: &FrameTiles) -> String {
    app.video.as_ref().map(|v| v.name()).or_else(|| app.opening.as_ref().map(|o| o.display().to_string())).unwrap_or_else(|| "No video yet".into())
}

/// The video's frames or the resources; a video opened. From the right (`from_right`), or from the left.
fn head_buttons(ui: &mut Ui, app: &mut FrameTiles, from_right: bool) {
    let open = |ui: &mut Ui, app: &FrameTiles| {
        if look::button(ui, "Open a video", false, false).clicked() {
            outside::pick_video(&app.sent);
        }
        ui.add_space(UNIT);
    };
    if from_right {
        open(ui, app);
    }
    let mut seen = [(Seen::Video, "Video"), (Seen::Resources, "Resources")];
    if from_right {
        seen.reverse();
    }
    for (s, words) in seen {
        if look::button(ui, words, true, app.seen == s).clicked() && app.seen != s {
            app.see(s);
        }
    }
    if !from_right {
        ui.add_space(UNIT);
        open(ui, app);
    }
}

/// The settings, scrolled if they outgrow the window.
pub fn settings(ui: &mut Ui, app: &mut FrameTiles) {
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.set_width(ui.available_width() - 0.6 * UNIT);
        all(ui, app);
    });
}

/// Every setting, one under the other.
pub fn all(ui: &mut Ui, app: &mut FrameTiles) {
    ui.spacing_mut().item_spacing = vec2(0.5 * UNIT, 0.45 * UNIT);
    if app.seen == Seen::Resources {
        pictures(ui, app);
    } else {
        video(ui, app);
    }
    ui.add_space(0.6 * UNIT);
    tags(ui, app);
    if !app.note.is_empty() {
        ui.label(egui::RichText::new(&app.note).font(look::read(0.9)).color(look::LIME));
    }
}

fn video(ui: &mut Ui, app: &mut FrameTiles) {
    headed(ui, "Spacing");
    let before = app.choice;
    egui::Grid::new("spacing").num_columns(2).spacing(vec2(0.4 * UNIT, 0.4 * UNIT)).show(ui, |ui| {
        for (i, (c, label)) in
            [(Choice::EveryFrame, "Every frame"), (Choice::EveryFrames, "Every N frames"), (Choice::EverySeconds, "Every N seconds"), (Choice::Shots, "Each shot")]
                .into_iter()
                .enumerate()
        {
            if look::button(ui, label, true, app.choice == c).clicked() {
                app.choice = c;
            }
            if i % 2 == 1 {
                ui.end_row();
            }
        }
    });
    match app.choice {
        Choice::EveryFrames => row(ui, "N frames", |ui| ui.add(egui::DragValue::new(&mut app.every_frames).range(2..=10_000).speed(0.2))),
        Choice::EverySeconds => row(ui, "N seconds", |ui| ui.add(egui::DragValue::new(&mut app.every_seconds).range(0.1..=600.0).speed(0.05).max_decimals(2))),
        _ => {}
    }
    if app.choice == Choice::Shots && before != Choice::Shots && app.scanned.is_none() && app.video.is_some() {
        app.start_scan();
    }
    if app.choice == Choice::Shots {
        shots(ui, app);
    }
    ui.add_space(0.6 * UNIT);
    headed(ui, "Tiles");
    row(ui, "Size", |ui| ui.add(egui::Slider::new(&mut app.tile, TILE.0..=TILE.1).step_by(10.0)));
    rate(ui, app);
    ui.add_space(0.6 * UNIT);
    chosen(ui, app);
}

fn shots(ui: &mut Ui, app: &mut FrameTiles) {
    ui.add_space(0.6 * UNIT);
    headed(ui, "Shots");
    row(ui, "Threshold", |ui| ui.add(egui::Slider::new(&mut app.threshold, THRESHOLD.0..=THRESHOLD.1).step_by(0.01)));
    if let Some(s) = app.scanned {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 0.75 * UNIT), egui::Sense::hover());
        segments(ui, r, s, if s < 1.0 { look::AMBER } else { look::GREEN });
    }
    ui.horizontal(|ui| {
        if app.scanning() {
            if look::button(ui, "Stop the scan", false, false).clicked() {
                app.stop_scan();
            }
        } else if look::button(ui, if app.scanned.is_some() { "Scan again" } else { "Scan" }, false, false).clicked() {
            app.start_scan();
        }
    });
}

fn rate(ui: &mut Ui, app: &mut FrameTiles) {
    let Some(own) = app.video.as_ref().map(|v| v.rate) else { return };
    let before = app.rate_picked;
    row(ui, "Frame rate", |ui| {
        egui::ComboBox::from_id_salt("rate").selected_text(app.rate_picked.unwrap_or(own).written()).show_ui(ui, |ui| {
            ui.selectable_value(&mut app.rate_picked, None, format!("{} (the video's)", own.written()));
            for (num, den) in RATES {
                ui.selectable_value(&mut app.rate_picked, Some(Rate { num, den }), Rate { num, den }.written());
            }
        })
    });
    if app.rate_picked != before {
        app.restart();
    }
}

fn chosen(ui: &mut Ui, app: &mut FrameTiles) {
    headed(ui, "Chosen");
    let n = app.chosen.len();
    row(ui, &format!("{n} frame{}", if n == 1 { "" } else { "s" }), |ui| ui.label(""));
    ui.horizontal_wrapped(|ui| {
        if look::button(ui, "Save", false, false).clicked() && n > 0 {
            app.save(app.chosen.iter().copied().collect());
        }
        if look::button(ui, "Copy times", true, false).clicked() && n > 0 {
            let frames: Vec<u64> = app.chosen.iter().copied().collect();
            app.copy(&frames);
        }
        if look::button(ui, "Folder", true, false).clicked() {
            outside::pick_folder(&app.sent);
        }
        if app.folder.is_some() && look::button(ui, "Beside the video", true, false).clicked() {
            app.folder = None;
        }
        if look::button(ui, "Clear", true, false).clicked() {
            app.chosen.clear();
        }
    });
    let to = app.folder.clone().or_else(|| app.video.as_ref().map(outside::first_folder));
    if let Some(f) = to {
        ui.label(egui::RichText::new(format!("To {}", f.display())).font(look::read(0.8)).color(look::SECOND));
    }
}

/// The tags: picked to tag with (and to show the resources that have them), added, given to the chosen, a picture pasted.
fn tags(ui: &mut Ui, app: &mut FrameTiles) {
    headed(ui, "Tags");
    if let Some(p) = &app.shelf.problem {
        ui.label(egui::RichText::new(p).font(look::read(0.85)).color(look::AMBER));
    }
    let tags = app.shelf.tags.clone();
    ui.horizontal_wrapped(|ui| {
        for t in &tags {
            let on = app.shelf.picked.contains(&t.name);
            let words = if t.count > 0 { format!("{} {}", t.name, t.count) } else { t.name.clone() };
            let seen = if t.asked && t.count == 0 && !on {
                let b = egui::Button::new(egui::RichText::new(words).font(look::read(0.9)).color(look::AMBER)).stroke(Stroke::new(1.0, look::AMBER)).fill(look::GROUND);
                ui.add(b)
            } else {
                look::button(ui, &words, true, on)
            };
            let seen = if t.about.is_empty() { seen } else { seen.on_hover_text(&t.about) };
            if seen.clicked() && !app.shelf.picked.remove(&t.name) {
                app.shelf.picked.insert(t.name.clone());
            }
        }
    });
    ui.horizontal(|ui| {
        let typed = ui.add(egui::TextEdit::singleline(&mut app.shelf.new_tag).hint_text("New tag").desired_width(ui.available_width() - 4.4 * UNIT).font(look::read(1.0)));
        let entered = typed.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if look::button(ui, "Add", true, false).clicked() || entered {
            app.add_tag();
        }
    });
    if !app.shelf.new_tag.trim().is_empty() {
        ui.add(egui::TextEdit::singleline(&mut app.shelf.about).hint_text("What it is for (if anything)").desired_width(f32::INFINITY).font(look::read(0.9)));
    }
    ui.add(egui::TextEdit::singleline(&mut app.shelf.note).hint_text("Note: what to look at, if anything").desired_width(f32::INFINITY).font(look::read(0.9)));
    let picked = if app.shelf.picked.is_empty() { "no tag".to_string() } else { app.shelf.picked().join(", ") };
    ui.label(egui::RichText::new(format!("Picked: {picked}")).font(look::read(0.85)).color(look::SECOND));
    ui.horizontal_wrapped(|ui| {
        if app.seen == Seen::Video {
            let n = app.chosen.len();
            if look::button(ui, &format!("Tag {n} chosen"), false, false).clicked() {
                if n == 0 {
                    app.note = "Choose frames first: Ctrl+click, Shift+click".into();
                } else {
                    app.tag_frames(app.chosen.iter().copied().collect());
                }
            }
        } else {
            let n = app.gallery.as_ref().map_or(0, |g| g.chosen.len());
            if look::button(ui, &format!("Tag {n} chosen"), false, false).clicked() {
                app.tag_pictures(false);
            }
            if look::button(ui, "Take the tags", true, false).clicked() {
                app.tag_pictures(true);
            }
        }
        if look::button(ui, "Paste a picture", true, false).clicked() {
            app.paste();
        }
        if look::button(ui, "Open the folder", true, false).clicked() {
            app.show_folder();
        }
        if look::button(ui, "Choose the folder", true, false).clicked() {
            outside::pick_resources(&app.sent);
        }
    });
    let root = if app.shelf.ready() { app.shelf.files.root.display().to_string() } else { "…".into() };
    ui.label(egui::RichText::new(format!("In {root}")).font(look::read(0.8)).color(look::SECOND));
}

/// The resources' own settings: the tiles' size, the pictures with no tag, the folder listed again.
fn pictures(ui: &mut Ui, app: &mut FrameTiles) {
    headed(ui, "Pictures");
    row(ui, "Size", |ui| ui.add(egui::Slider::new(&mut app.tile, TILE.0..=TILE.1).step_by(10.0)));
    let mut again = false;
    let Some(g) = &mut app.gallery else { return };
    ui.horizontal_wrapped(|ui| {
        if look::button(ui, "Picked tags only", true, g.only_picked).clicked() {
            (g.only_picked, g.bare) = (!g.only_picked, false);
        }
        if look::button(ui, "No tag only", true, g.bare).clicked() {
            (g.bare, g.only_picked) = (!g.bare, false);
        }
        if look::button(ui, "Clear", true, false).clicked() {
            g.chosen.clear();
        }
        again = look::button(ui, "Read the folder again", true, false).clicked();
    });
    if again {
        app.reread();
    }
}

/// A part's heading, its "?" saying its words of the help page.
fn headed(ui: &mut Ui, part: &str) {
    ui.horizontal(|ui| {
        let w = ui.available_width() - 1.6 * UNIT;
        ui.allocate_ui(vec2(w, 1.4 * UNIT), |ui| look::heading(ui, part));
        look::help(ui, HELP.part(part).map_or("", |p| p.does));
    });
}

/// A setting's row: its name, what sets it at the right, a faint line under.
fn row<R>(ui: &mut Ui, name: &str, set: impl FnOnce(&mut Ui) -> R) {
    let r = ui
        .horizontal(|ui| {
            ui.label(egui::RichText::new(name).font(look::read(1.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| set(ui));
        })
        .response
        .rect;
    ui.painter().line_segment([r.left_bottom() + vec2(0.0, 2.0), r.right_bottom() + vec2(0.0, 2.0)], Stroke::new(1.0, look::faded(look::LINE, 0.25)));
}

/// A bar cut in segments, as a level meter.
fn segments(ui: &Ui, r: Rect, done: f32, c: Color32) {
    let p = ui.painter();
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.25)), StrokeKind::Inside);
    let (seg, gap) = (0.42 * UNIT, 0.16 * UNIT);
    let end = r.left() + r.width() * done.clamp(0.0, 1.0);
    let mut x = r.left() + 1.0;
    while x + seg <= end {
        p.rect_filled(Rect::from_min_max(pos2(x, r.top() + 1.0), pos2(x + seg, r.bottom() - 1.0)), 0.0, c);
        x += seg + gap;
    }
}

/// The figures' rows and how many in a row, for a width: as many rows as needed for each figure to be `FIGURE` wide at least.
pub fn strip_rows(width: f32, n: usize) -> (usize, usize) {
    let fit = (((width + 0.4 * UNIT) / (FIGURE + 0.4 * UNIT)).floor() as usize).clamp(1, n.max(1));
    let rows = n.max(1).div_ceil(fit);
    (rows, n.max(1).div_ceil(rows))
}

/// The strip's height for a width: 4.2 units a row of figures, and 3.5 a row more.
pub fn strip_height(width: f32, app: &FrameTiles) -> f32 {
    let (rows, _) = strip_rows(width, figures(app).len());
    0.7 * UNIT + 3.5 * UNIT * rows as f32 + 0.4 * UNIT * (rows - 1) as f32
}

fn figures(app: &FrameTiles) -> Vec<(&'static str, String)> {
    if app.seen == Seen::Resources { resources_figures(app) } else { video_figures(app) }
}

/// The figures along the bottom: a tile each, its name over its figure; in rows where the width is short.
pub fn strip(ui: &mut Ui, r: Rect, app: &FrameTiles) {
    let p = ui.painter();
    p.line_segment([r.left_top(), r.right_top()], Stroke::new(3.0, look::LINE));
    let figures = figures(app);
    let (rows, per_row) = strip_rows(r.width(), figures.len());
    let inner = Rect::from_min_max(pos2(r.left(), r.top() + 0.7 * UNIT), r.max);
    let gap = 0.4 * UNIT;
    let w = (inner.width() - gap * (per_row - 1) as f32) / per_row as f32;
    let h = (inner.height() - gap * (rows - 1) as f32) / rows as f32;
    for (i, (name, value)) in figures.iter().enumerate() {
        let at = pos2(inner.left() + (i % per_row) as f32 * (w + gap), inner.top() + (i / per_row) as f32 * (h + gap));
        let t = Rect::from_min_size(at, vec2(w, h));
        let lit = *name == "Tiles" && app.scanning();
        let p = p.with_clip_rect(t.intersect(p.clip_rect()));
        p.rect_filled(t, 0.0, Color32::from_rgb(0x10, 0x4c, 0x64));
        p.rect_stroke(t, 0.0, Stroke::new(1.0, if lit { look::AMBER } else { look::LINE }), StrokeKind::Inside);
        p.text(t.left_top() + vec2(0.8 * UNIT, 0.35 * UNIT), Align2::LEFT_TOP, *name, look::read(0.9), Color32::from_rgb(0xb5, 0xe3, 0xf2));
        p.text(t.left_bottom() + vec2(0.8 * UNIT, -0.3 * UNIT), Align2::LEFT_BOTTOM, value, look::strong(1.15), look::WHITE);
    }
}

fn video_figures(app: &FrameTiles) -> Vec<(&'static str, String)> {
    let v = app.read();
    let tiles = app.tiles().map(|t| t.count());
    let dash = || "–".to_string();
    vec![
        ("Length", v.as_ref().map_or_else(dash, |v| time_written(v.duration, ':'))),
        ("Frames", v.as_ref().map_or_else(dash, |v| v.frames().to_string())),
        ("Rate", v.as_ref().map_or_else(dash, |v| format!("{} fps", v.rate.written()))),
        ("Size", v.as_ref().map_or_else(dash, |v| format!("{} × {}", v.size[0], v.size[1]))),
        ("Codec", v.as_ref().map_or_else(dash, |v| v.codec.to_uppercase())),
        ("Tiles", tiles.map_or_else(dash, |t| t.to_string())),
        ("Pictures kept", app.kept.count().to_string()),
        ("Chosen", app.chosen.len().to_string()),
    ]
}

fn resources_figures(app: &FrameTiles) -> Vec<(&'static str, String)> {
    let all = app.gallery.as_ref().map_or(0, |g| g.files.len());
    let shown = app.gallery.as_ref().map_or(0, |g| g.shown(&app.shelf).len());
    let bare = app.gallery.as_ref().map_or(0, |g| g.files.iter().filter(|f| app.shelf.tags_of(f).is_empty()).count());
    let asked = app.shelf.tags.iter().filter(|t| t.asked && t.count == 0).count();
    vec![
        ("Pictures", all.to_string()),
        ("Shown", shown.to_string()),
        ("No tag", bare.to_string()),
        ("Tags", app.shelf.tags.len().to_string()),
        ("Asked of you", asked.to_string()),
        ("Chosen", app.gallery.as_ref().map_or(0, |g| g.chosen.len()).to_string()),
    ]
}
