//! The header (the video's name, Open), the settings down the left (the spacing, the shots, the tiles, the frames chosen and flagged) and the figures
//! along the bottom, as the gate room's computer has them (docs/UI_STYLE.md: headings after a lime square, rows parted by faint lines,
//! tiles of figures in a strip, in rows where the width is short). Each "?" says its part's words of the help page (`page::HELP`).
use egui::{Align2, Color32, Rect, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use crate::app::{Choice, FrameTiles, Job, Seen, TILE};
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

/// Every setting, one under the other, in parts (the owner, 2026-12-22: "improve the UX, make the UI more readable", "Resources tab
/// should be more intuitive too"): the video's (its spacing, its tiles, the frames chosen, the tags to keep them with) or the resources'
/// (which pictures are shown, the tags, the pictures chosen); then the resources' folder. What was done last, under it all.
pub fn all(ui: &mut Ui, app: &mut FrameTiles) {
    ui.spacing_mut().item_spacing = vec2(0.5 * UNIT, 0.5 * UNIT);
    if app.seen == Seen::Resources {
        pictures(ui, app);
        ui.add_space(0.8 * UNIT);
        tags(ui, app);
        ui.add_space(0.8 * UNIT);
        chosen_pictures(ui, app);
    } else {
        video(ui, app);
        ui.add_space(0.8 * UNIT);
        tags(ui, app);
    }
    ui.add_space(0.8 * UNIT);
    folder(ui, app);
    if !app.note.is_empty() {
        ui.add_space(0.4 * UNIT);
        ui.label(egui::RichText::new(&app.note).font(look::read(1.0)).color(look::LIME));
    }
}

fn video(ui: &mut Ui, app: &mut FrameTiles) {
    headed(ui, "Spacing");
    let before = app.choice;
    let spacings = [(Choice::EveryFrame, "every frame"), (Choice::EveryFrames, "every N frames"), (Choice::EverySeconds, "every N seconds"), (Choice::Shots, "each shot")];
    pick(ui, "A tile for", "spacing", &mut app.choice, &spacings);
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
    ui.add_space(0.8 * UNIT);
    headed(ui, "Tiles");
    row(ui, "Size", |ui| ui.add(egui::Slider::new(&mut app.tile, TILE.0..=TILE.1).step_by(10.0)));
    rate(ui, app);
    ui.add_space(0.8 * UNIT);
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
    count(ui, n, "frame");
    ui.add_enabled_ui(n > 0, |ui| {
        ui.horizontal_wrapped(|ui| {
            if look::button(ui, "Save", false, false).clicked() {
                app.save(app.chosen.iter().copied().collect());
            }
            if look::button(ui, "Copy times", true, false).clicked() {
                let frames: Vec<u64> = app.chosen.iter().copied().collect();
                app.copy(&frames);
            }
            if look::button(ui, "Deselect all", true, false).clicked() {
                app.chosen.clear();
            }
        });
    });
    progress(ui, app, Job::SAVING);
    let to = app.folder.clone().or_else(|| app.video.as_ref().map(outside::first_folder));
    if let Some(f) = to {
        place(ui, "Saved in", &f);
    }
    ui.horizontal_wrapped(|ui| {
        if look::button(ui, "Another folder", true, false).clicked() {
            outside::pick_folder(&app.sent);
        }
        if app.folder.is_some() && look::button(ui, "Beside the video", true, false).clicked() {
            app.folder = None;
        }
    });
}

/// How many are chosen, in big letters.
fn count(ui: &mut Ui, n: usize, what: &str) {
    ui.label(egui::RichText::new(format!("{n} {what}{}", if n == 1 { "" } else { "s" })).font(look::strong(1.1)).color(if n > 0 { look::GREEN } else { look::SECOND }));
}

/// A folder: what it is for, its name, its whole path when pointed at.
fn place(ui: &mut Ui, what: &str, folder: &std::path::Path) {
    let name = folder.file_name().map_or_else(|| folder.display().to_string(), |n| n.to_string_lossy().into_owned());
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(what).font(look::read(1.0)).color(look::SECOND));
        ui.label(egui::RichText::new(name).font(look::read(1.0)).color(look::TEXT)).on_hover_text(folder.display().to_string());
    });
}

/// The tags: picked (to keep frames or tag pictures with, and to show the resources that have them), added; the note kept with them.
fn tags(ui: &mut Ui, app: &mut FrameTiles) {
    headed(ui, "Tags");
    if let Some(p) = &app.shelf.problem {
        ui.label(egui::RichText::new(p).font(look::read(0.95)).color(look::AMBER));
    }
    let tags = app.shelf.tags.clone();
    ui.horizontal_wrapped(|ui| {
        for t in &tags {
            let on = app.shelf.picked.contains(&t.name);
            let words = if t.count > 0 { format!("{} ({})", t.name, t.count) } else { t.name.clone() };
            let seen = if t.asked && t.count == 0 && !on {
                let b = egui::Button::new(egui::RichText::new(words).font(look::read(1.0)).color(look::AMBER)).stroke(Stroke::new(1.0, look::AMBER)).fill(look::GROUND);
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
    let picked = if app.shelf.picked.is_empty() { "none".to_string() } else { app.shelf.picked().join(", ") };
    ui.label(egui::RichText::new(format!("Picked: {picked}")).font(look::read(1.0)).color(if app.shelf.picked.is_empty() { look::SECOND } else { look::LIME }));
    ui.horizontal(|ui| {
        let typed = ui.add(egui::TextEdit::singleline(&mut app.shelf.new_tag).hint_text("New tag").desired_width(ui.available_width() - 4.4 * UNIT).font(look::read(1.0)));
        let entered = typed.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if look::button(ui, "Add", true, false).clicked() || entered {
            app.add_tag();
        }
    });
    if !app.shelf.new_tag.trim().is_empty() {
        ui.add(egui::TextEdit::singleline(&mut app.shelf.about).hint_text("What it is for (if anything)").desired_width(f32::INFINITY).font(look::read(1.0)));
    }
    ui.add(egui::TextEdit::singleline(&mut app.shelf.note).hint_text("Note kept with them, if any").desired_width(f32::INFINITY).font(look::read(1.0)));
    if app.seen == Seen::Video {
        let n = app.chosen.len();
        ui.add_enabled_ui(n > 0, |ui| {
            if look::button(ui, &format!("Keep {n} in the resources"), false, false).clicked() {
                app.tag_frames(app.chosen.iter().copied().collect());
            }
        });
    }
    progress(ui, app, Job::KEEPING);
}

/// How far the frames being kept or saved (`what`) are, a job a line: its words, then a bar cut in segments, amber (the owner,
/// 2026-12-22: "add a progress bar to it as well").
fn progress(ui: &mut Ui, app: &FrameTiles, what: &str) {
    for j in app.jobs.values().filter(|j| j.what == what) {
        let s = if j.total == 1 { "" } else { "s" };
        ui.label(egui::RichText::new(format!("{what} {} of {} frame{s}", j.done, j.total)).font(look::read(1.0)).color(look::AMBER));
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 0.75 * UNIT), egui::Sense::hover());
        segments(ui, r, j.done as f32 / j.total.max(1) as f32, look::AMBER);
    }
}

/// The resources' pictures chosen: given the tags picked, or rid of them.
fn chosen_pictures(ui: &mut Ui, app: &mut FrameTiles) {
    headed_as(ui, "Chosen", "Chosen pictures");
    let n = app.gallery.as_ref().map_or(0, |g| g.chosen.len());
    let picked = !app.shelf.picked.is_empty();
    count(ui, n, "picture");
    ui.add_enabled_ui(n > 0 && picked, |ui| {
        ui.horizontal_wrapped(|ui| {
            if look::button(ui, "Add the picked tags", false, false).clicked() {
                app.tag_pictures(false);
            }
            if look::button(ui, "Remove the picked tags", true, false).clicked() {
                app.tag_pictures(true);
            }
        });
    });
    ui.add_enabled_ui(n > 0, |ui| {
        if look::button(ui, "Deselect all", true, false).clicked()
            && let Some(g) = &mut app.gallery
        {
            g.chosen.clear();
        }
    });
}

/// The resources' folder: where it is, a picture pasted in, opened, another chosen, read again.
fn folder(ui: &mut Ui, app: &mut FrameTiles) {
    headed(ui, "Folder");
    if app.shelf.ready() {
        let root = app.shelf.files.root.clone();
        place(ui, "Resources in", &root);
    } else {
        ui.label(egui::RichText::new("Reading the resources…").font(look::read(1.0)).color(look::SECOND));
    }
    ui.horizontal_wrapped(|ui| {
        if look::button(ui, "Paste a picture", false, false).clicked() {
            app.paste();
        }
        if look::button(ui, "Open it", true, false).clicked() {
            app.show_folder();
        }
        if look::button(ui, "Choose another", true, false).clicked() {
            outside::pick_resources(&app.sent);
        }
        if look::button(ui, "Read it again", true, false).clicked() {
            app.reread();
        }
    });
}

/// Which pictures are shown, and their size.
fn pictures(ui: &mut Ui, app: &mut FrameTiles) {
    headed(ui, "Pictures");
    let Some(g) = &mut app.gallery else { return };
    let mut shown = (g.only_picked, g.bare);
    pick(ui, "Shown", "shown", &mut shown, &[((false, false), "all"), ((true, false), "with the tags picked"), ((false, true), "with no tag")]);
    (g.only_picked, g.bare) = shown;
    row(ui, "Size", |ui| ui.add(egui::Slider::new(&mut app.tile, TILE.0..=TILE.1).step_by(10.0)));
}

/// A part's heading, its "?" saying its words of the help page.
fn headed(ui: &mut Ui, part: &str) {
    headed_as(ui, part, part);
}

/// A heading, its "?" saying the words of another part of the help page.
fn headed_as(ui: &mut Ui, heading: &str, part: &str) {
    ui.horizontal(|ui| {
        let w = ui.available_width() - 1.6 * UNIT;
        ui.allocate_ui(vec2(w, 1.4 * UNIT), |ui| look::heading(ui, heading));
        look::help(ui, HELP.part(part));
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

/// A setting's row whose value is one of a few, picked from a dropdown (the owner, 2026-12-22: "Always prefer dropdown menu").
fn pick<T: PartialEq + Copy>(ui: &mut Ui, name: &str, id: &str, value: &mut T, among: &[(T, &str)]) {
    let now = among.iter().find(|(v, _)| v == value).map_or("", |(_, w)| w);
    row(ui, name, |ui| {
        egui::ComboBox::from_id_salt(id).selected_text(now).show_ui(ui, |ui| {
            for (v, words) in among {
                ui.selectable_value(value, *v, *words);
            }
        })
    });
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
        let lit = (*name == "Tiles" && app.scanning())
            || (*name == "Made" && app.tiles().is_some() && {
                let (m, n) = app.made();
                (m as u64) < n
            });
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
        // (The tiles made so far, in the background too: lit while some are left.)
        (
            "Made",
            if tiles.is_some() {
                let (m, n) = app.made();
                format!("{m} / {n}")
            } else {
                dash()
            },
        ),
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
