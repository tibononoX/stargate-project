//! The header (the video's name, Open), the settings down the left (the spacing, the shots, the tiles, the frames chosen and flagged) and the figures
//! along the bottom, as the gate room's computer has them (docs/UI_STYLE.md: headings after a lime square, rows parted by faint lines,
//! tiles of figures in a strip).
use egui::{Align2, Color32, Rect, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use crate::app::{Choice, FrameTiles, Seen, TILE};
use crate::outside;
use crate::spacing::{Rate, THRESHOLD, time_written};

/// The rates one may pick in place of the video's: films' and episodes' (NTSC's 1000/1001 ones), PAL's.
const RATES: [(u32, u32); 8] = [(24000, 1001), (24, 1), (25, 1), (30000, 1001), (30, 1), (50, 1), (60000, 1001), (60, 1)];

pub fn head(ui: &mut Ui, r: Rect, app: &mut FrameTiles) {
    let p = ui.painter();
    p.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(2.0, look::LINE));
    // (The tool's name is the window's, or the tab's: here the video's, after a lime square.)
    p.rect_filled(Rect::from_center_size(pos2(r.left() + 0.25 * UNIT, r.center().y), vec2(0.5 * UNIT, 0.5 * UNIT)), 0.0, look::LIME);
    let name = app.video.as_ref().map(|v| v.name()).or_else(|| app.opening.as_ref().map(|o| o.display().to_string())).unwrap_or_else(|| "No video yet".into());
    p.text(pos2(r.left() + 1.1 * UNIT, r.center().y), Align2::LEFT_CENTER, name, look::read(1.1), look::WHITE);
    let right = Rect::from_min_max(pos2(r.right() - 26.0 * UNIT, r.top()), r.max);
    ui.scope_builder(egui::UiBuilder::new().max_rect(right), |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            look::help(
                ui,
                "A video's frames as tiles, to find a shot. ffmpeg reads it where it lies (any codec: H.264, HEVC, MPEG-2, AVI); nothing leaves \
                 this computer. Click a tile to see it large and step frame by frame; Ctrl+click, or its corner, chooses it. Drop a video on the \
                 window to open it.",
            );
            if look::button(ui, "Open a video", false, false).clicked() {
                outside::pick_video(&app.sent);
            }
            ui.add_space(UNIT);
            for (s, words) in [(Seen::Resources, "Resources"), (Seen::Video, "Video")] {
                if look::button(ui, words, true, app.seen == s).clicked() && app.seen != s {
                    app.see(s);
                }
            }
        });
    });
}

/// The settings, scrolled if they outgrow the window.
pub fn settings(ui: &mut Ui, app: &mut FrameTiles) {
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.set_width(ui.available_width() - 0.6 * UNIT);
        all(ui, app);
    });
}

fn all(ui: &mut Ui, app: &mut FrameTiles) {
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
    headed(ui, "Spacing", "Which frames become tiles. Each shot: the first frame after each cut, by ffmpeg's scene score of every frame.");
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
    headed(ui, "Tiles", "Their width on the screen. The frame rate: the video's own, as ffprobe reads it; pick another if frame numbers seem off.");
    row(ui, "Size", |ui| ui.add(egui::Slider::new(&mut app.tile, TILE.0..=TILE.1).step_by(10.0)));
    rate(ui, app);
    ui.add_space(0.6 * UNIT);
    chosen(ui, app);
}

fn shots(ui: &mut Ui, app: &mut FrameTiles) {
    ui.add_space(0.6 * UNIT);
    headed(ui, "Shots", "Threshold: how much a frame must change from the one before to be a cut (ffmpeg's scene score; lower finds more). Moved at once, no new scan.");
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
    headed(
        ui,
        "Chosen",
        "Ctrl+click a tile, or its corner, or K in the large view; Shift+click: every tile from the one last chosen. Saved as PNG at the video's full size, named by the video, the time and the frame, in a folder beside the video, or the one picked.",
    );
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
    headed(
        ui,
        "Tags",
        "Subjects (the DHD, the gate room, the jumper's cockpit, a light) for the work to come, kept in the show's resources beside the \
         repository, out of it (it is public). Pick tags, then tag what is chosen: the frames of the video (F in the large view, the frame \
         shown), or pictures of the resources; a picture pasted (a screen taken, Win+Shift+S, or picture files copied) gets them too. \
         Pictures put in the folder by hand are tagged from the resources. Amber: a tag a session asked for, no picture yet; its words on \
         hover say what to find.",
    );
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
    ui.label(egui::RichText::new(format!("In {}", app.shelf.files.root.display())).font(look::read(0.8)).color(look::SECOND));
}

/// The resources' own settings: the tiles' size, the pictures with no tag, the folder listed again.
fn pictures(ui: &mut Ui, app: &mut FrameTiles) {
    headed(
        ui,
        "Pictures",
        "Every picture in the show's resources, those put in by hand too; or those with every tag picked, or those with none. Click: chosen; double click: opened.",
    );
    row(ui, "Size", |ui| ui.add(egui::Slider::new(&mut app.tile, TILE.0..=TILE.1).step_by(10.0)));
    let Some(g) = &mut app.gallery else { return };
    ui.horizontal_wrapped(|ui| {
        if look::button(ui, "Picked tags only", true, g.only_picked).clicked() {
            (g.only_picked, g.bare) = (!g.only_picked, false);
        }
        if look::button(ui, "No tag only", true, g.bare).clicked() {
            (g.bare, g.only_picked) = (!g.bare, false);
        }
        if look::button(ui, "Read the folder again", true, false).clicked() {
            g.scan();
            app.shelf.read();
        }
        if look::button(ui, "Clear", true, false).clicked() {
            g.chosen.clear();
        }
    });
}

fn headed(ui: &mut Ui, text: &str, help: &str) {
    ui.horizontal(|ui| {
        let w = ui.available_width() - 1.6 * UNIT;
        ui.allocate_ui(vec2(w, 1.4 * UNIT), |ui| look::heading(ui, text));
        look::help(ui, help);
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

/// The figures along the bottom: a tile each, its name over its figure.
pub fn strip(ui: &mut Ui, r: Rect, app: &FrameTiles) {
    let p = ui.painter();
    p.line_segment([r.left_top(), r.right_top()], Stroke::new(3.0, look::LINE));
    let figures = if app.seen == Seen::Resources { resources_figures(app) } else { video_figures(app) };
    let inner = Rect::from_min_max(pos2(r.left(), r.top() + 0.7 * UNIT), r.max);
    let w = (inner.width() - 0.4 * UNIT * (figures.len() - 1) as f32) / figures.len() as f32;
    for (i, (name, value)) in figures.iter().enumerate() {
        let t = Rect::from_min_size(pos2(inner.left() + i as f32 * (w + 0.4 * UNIT), inner.top()), vec2(w, inner.height()));
        let lit = *name == "Tiles" && app.scanning();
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
