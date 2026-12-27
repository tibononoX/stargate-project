//! The header, and the row over the tiles. The header: the video's frames or the resources, the video by its name, any other of its folder
//! picked from there (each with how many of its frames are kept) or gone to by the arrows, its figures; what is seldom touched behind the
//! settings' icon (the two folders). The row: which frames become tiles or which pictures are shown, how many, their size; under it a thin
//! line while tiles are still being made. Each "?" says its part's words of the help page (`page::HELP`).
use std::path::{Path, PathBuf};

use egui::{Rect, Stroke, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use crate::app::{Choice, FrameTiles, Seen, TILE};
use crate::gallery::Whence;
use crate::icons::{Icon, icon};
use crate::outside;
use crate::page::HELP;
use crate::spacing::{Rate, THRESHOLD, time_written};

/// The rates one may pick in place of the video's: films' and episodes' (NTSC's 1000/1001 ones), PAL's.
const RATES: [(u32, u32); 8] = [(24000, 1001), (24, 1), (25, 1), (30000, 1001), (30, 1), (50, 1), (60000, 1001), (60, 1)];
/// The figures of the video are said in the header from this width, points.
const FIGURES: f32 = 84.0 * UNIT;

/// The header on one line, in `r`.
pub fn head(ui: &mut Ui, r: Rect, app: &mut FrameTiles) {
    ui.painter().line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(2.0, look::LINE));
    let figures = r.width() >= FIGURES;
    ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 0.3 * UNIT;
            modes(ui, app);
            ui.add_space(UNIT);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                rare(ui, app);
                if app.seen == Seen::Resources {
                    return;
                }
                if figures {
                    ui.add_space(0.6 * UNIT);
                    rate(ui, app);
                    ui.add_space(0.4 * UNIT);
                    said(ui, about(app));
                }
                ui.add_space(UNIT);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| video(ui, app));
            });
        });
    });
}

/// The header in as many lines as its width asks.
pub fn head_column(ui: &mut Ui, app: &mut FrameTiles) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.3 * UNIT;
        modes(ui, app);
        rare(ui, app);
    });
    if app.seen == Seen::Video {
        ui.horizontal(|ui| video(ui, app));
        ui.horizontal_wrapped(|ui| {
            said(ui, about(app));
            rate(ui, app);
        });
    }
}

fn modes(ui: &mut Ui, app: &mut FrameTiles) {
    for (s, words) in [(Seen::Video, "Video"), (Seen::Resources, "Resources")] {
        if look::button(ui, words, true, app.seen == s).clicked() && app.seen != s {
            app.see(s);
        }
    }
}

/// What is asked now and then: a video or a picture brought in, the folders, what the tool is.
fn rare(ui: &mut Ui, app: &mut FrameTiles) {
    look::help(ui, HELP.about);
    folders(ui, app);
    if app.seen == Seen::Video {
        if icon(ui, Icon::Folder, "Open a video (or drop it on the window)", true).clicked() {
            outside::pick_video(&app.sent);
        }
        return;
    }
    if icon(ui, Icon::Folder, "Open the resources' folder", app.shelf.ready()).clicked() {
        app.show_folder();
    }
    if icon(ui, Icon::Reread, "Read the folder again", app.shelf.ready()).clicked() {
        app.reread();
    }
    let with = app.pasted_with();
    let name = if with.is_empty() { "Paste a picture (Ctrl + V), with no tag".into() } else { format!("Paste a picture (Ctrl + V), tagged {}", with.join(", ")) };
    if icon(ui, Icon::Paste, &name, app.shelf.ready()).clicked() {
        app.paste();
    }
}

/// The two folders, behind their icon: where frames are saved, where the resources are.
fn folders(ui: &mut Ui, app: &mut FrameTiles) {
    let seen = icon(ui, Icon::Settings, "Folders", true);
    egui::Popup::menu(&seen).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_width(24.0 * UNIT);
        ui.spacing_mut().item_spacing = vec2(0.4 * UNIT, 0.4 * UNIT);
        headed(ui, "Frames saved in", "Saving");
        place(ui, app.folder.clone().or_else(|| app.video.as_ref().map(outside::first_folder)));
        ui.horizontal(|ui| {
            if look::button(ui, "Another folder", true, false).clicked() {
                outside::pick_folder(&app.sent);
            }
            if app.folder.is_some() && look::button(ui, "Beside the video", true, false).clicked() {
                app.folder = None;
            }
        });
        ui.add_space(0.4 * UNIT);
        headed(ui, "Resources kept in", "Folder");
        place(ui, app.shelf.ready().then(|| app.shelf.files.root.clone()));
        if look::button(ui, "Move them elsewhere", true, false).clicked() {
            outside::pick_resources(&app.sent);
        }
    });
}

/// A folder's path, its end seen where it is long.
fn place(ui: &mut Ui, folder: Option<PathBuf>) {
    let words = folder.map_or_else(|| "–".into(), |f| f.display().to_string());
    // (Not spread over its lines, as a menu's words are.)
    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| ui.add(egui::Label::new(egui::RichText::new(words).font(look::read(1.0)).color(look::TEXT)).wrap()));
}

/// The video by its name, those of its folder in a list, and the one before and after it.
fn video(ui: &mut Ui, app: &mut FrameTiles) {
    let now = app.video.as_ref().map(|v| v.path.clone()).or_else(|| app.opening.clone());
    let at = now.as_ref().and_then(|n| app.beside.iter().position(|b| b == n));
    let before = at.and_then(|i| i.checked_sub(1)).and_then(|i| app.beside.get(i)).cloned();
    let after = at.and_then(|i| app.beside.get(i + 1)).cloned();
    let mut to = None;
    if icon(ui, Icon::Before, "The video before", before.is_some()).clicked() {
        to = before;
    }
    let w = (ui.available_width() - 2.4 * UNIT).clamp(6.0 * UNIT, 44.0 * UNIT);
    let name = now.as_deref().map_or_else(|| "No video yet".to_string(), stem);
    ui.allocate_ui_with_layout(vec2(w, 1.8 * UNIT), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        let list =
            egui::ComboBox::from_id_salt("episode").width(w).height(30.0 * UNIT).truncate().selected_text(egui::RichText::new(name).font(look::strong(1.05)).color(look::WHITE));
        look::dropped(ui, list, |ui| {
            ui.set_min_width(w.max(18.0 * UNIT));
            // (Opened at the one seen.)
            let new = ui.ctx().cumulative_pass_nr();
            let last: u64 = ui.data_mut(|d| std::mem::replace(d.get_temp_mut_or_default(egui::Id::NULL.with("frames episodes")), new));
            for b in &app.beside {
                let kept = app.shelf.frames_of(b).map_or(0, |f| f.len());
                let kept = if kept > 0 { egui::RichText::new(format!("{} kept", grouped(kept as u64))).font(look::read(0.9)).color(look::LIME) } else { egui::RichText::new("") };
                let seen = ui.add(egui::Button::selectable(now.as_ref() == Some(b), egui::RichText::new(stem(b)).font(look::read(1.0))).right_text(kept));
                if new > last + 1 && now.as_ref() == Some(b) {
                    seen.scroll_to_me(Some(egui::Align::Center));
                }
                if seen.clicked() {
                    to = Some(b.clone());
                }
            }
            if app.beside.is_empty() {
                ui.label(egui::RichText::new("Open a video: those beside it are listed here").font(look::read(1.0)).color(look::SECOND));
            }
        });
    });
    if icon(ui, Icon::After, "The next video", after.is_some()).clicked() {
        to = after;
    }
    if let Some(v) = to.filter(|v| now.as_ref() != Some(v)) {
        app.open(v);
    }
}

fn stem(p: &Path) -> String {
    p.file_stem().map_or_else(|| p.display().to_string(), |s| s.to_string_lossy().into_owned())
}

/// The video's length, its size, its codec.
fn about(app: &FrameTiles) -> String {
    app.read()
        .map_or_else(String::new, |v| format!("{}   {} × {}   {}", time_written(v.duration, ':').split('.').next().unwrap_or(""), v.size[0], v.size[1], v.codec.to_uppercase()))
}

fn rate(ui: &mut Ui, app: &mut FrameTiles) {
    let Some(own) = app.video.as_ref().map(|v| v.rate) else { return };
    let before = app.rate_picked;
    let shown = egui::RichText::new(format!("{} fps", app.rate_picked.unwrap_or(own).written())).font(look::read(1.0));
    egui::ComboBox::from_id_salt("rate").selected_text(shown).show_ui(ui, |ui| {
        ui.selectable_value(&mut app.rate_picked, None, format!("{} (the video's)", own.written()));
        for (num, den) in RATES {
            ui.selectable_value(&mut app.rate_picked, Some(Rate { num, den }), Rate { num, den }.written());
        }
    });
    if app.rate_picked != before {
        app.restart();
    }
}

/// The row over the tiles on one line, in `r`: what picks them at its left, how many and their size at its right, how many are made under.
pub fn over(ui: &mut Ui, r: Rect, app: &mut FrameTiles) {
    ui.scope_builder(egui::UiBuilder::new().max_rect(r.shrink2(vec2(0.0, 0.2 * UNIT))), |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 0.5 * UNIT;
            picks(ui, app);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                sized(ui, app, true);
            });
        });
    });
    made(ui, Rect::from_min_max(pos2(r.left(), r.bottom() - 2.0), r.max), app);
}

/// The same in as many lines as its width asks.
pub fn over_column(ui: &mut Ui, app: &mut FrameTiles) {
    ui.horizontal_wrapped(|ui| picks(ui, app));
    ui.horizontal_wrapped(|ui| sized(ui, app, false));
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 2.0), egui::Sense::hover());
    made(ui, r, app);
}

fn picks(ui: &mut Ui, app: &mut FrameTiles) {
    if app.seen == Seen::Resources { shown(ui, app) } else { spaced(ui, app) }
}

/// Which frames become tiles.
fn spaced(ui: &mut Ui, app: &mut FrameTiles) {
    let before = app.choice;
    let spacings = [(Choice::EveryFrame, "every frame"), (Choice::EveryFrames, "every N frames"), (Choice::EverySeconds, "every N seconds"), (Choice::Shots, "each shot")];
    said(ui, "A tile for");
    let now = spacings.iter().find(|(c, _)| *c == app.choice).map_or("", |(_, w)| w);
    egui::ComboBox::from_id_salt("spacing").width(9.5 * UNIT).selected_text(now).show_ui(ui, |ui| {
        for (c, words) in spacings {
            ui.selectable_value(&mut app.choice, c, words);
        }
    });
    match app.choice {
        Choice::EveryFrames => {
            ui.add(egui::DragValue::new(&mut app.every_frames).range(2..=10_000).speed(0.2).prefix("N  "));
        }
        Choice::EverySeconds => {
            ui.add(egui::DragValue::new(&mut app.every_seconds).range(0.1..=600.0).speed(0.05).max_decimals(2).prefix("N  "));
        }
        Choice::Shots => shots(ui, app),
        Choice::EveryFrame => {}
    }
    if app.choice == Choice::Shots && before != Choice::Shots && app.scanned.is_none() && app.video.is_some() {
        app.start_scan();
    }
    look::help(ui, HELP.part(if app.choice == Choice::Shots { "Shots" } else { "Spacing" }));
}

/// The shots' threshold, and their scan: begun, stopped, how far it is.
fn shots(ui: &mut Ui, app: &mut FrameTiles) {
    said(ui, "Threshold");
    ui.add(egui::Slider::new(&mut app.threshold, THRESHOLD.0..=THRESHOLD.1).step_by(0.01));
    if app.scanning() {
        if icon(ui, Icon::Stop, "Stop the scan", true).clicked() {
            app.stop_scan();
        }
        let words = format!("scanned {:.0} %", app.scanned.unwrap_or(0.0) * 100.0);
        ui.label(egui::RichText::new(words).font(look::read(1.0)).color(look::AMBER));
    } else if icon(ui, Icon::Scan, if app.scanned.is_some() { "Scan again" } else { "Scan the video for its shots" }, app.video.is_some()).clicked() {
        app.start_scan();
    }
}

/// Which pictures are shown: of one video, with no tag; with the tags picked at the left.
fn shown(ui: &mut Ui, app: &mut FrameTiles) {
    let Some(g) = &mut app.gallery else { return };
    g.sift(&app.shelf);
    let (elsewhere, bare) = g.counts();
    said(ui, "From");
    let now = match &g.filter.whence {
        Whence::All => "every video".to_string(),
        Whence::Elsewhere => "elsewhere".into(),
        Whence::Video(v) => v.clone(),
    };
    let mut to = g.filter.whence.clone();
    let w = ui.available_width().min(26.0 * UNIT).max(8.0 * UNIT);
    ui.allocate_ui_with_layout(vec2(w, 1.8 * UNIT), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        look::dropped(ui, egui::ComboBox::from_id_salt("whence").width(w).height(30.0 * UNIT).truncate().selected_text(now), |ui| {
            ui.set_min_width(w.max(20.0 * UNIT));
            let mut one = |ui: &mut Ui, whence: Whence, words: &str, n: usize| {
                let n = egui::RichText::new(grouped(n as u64)).font(look::read(0.9)).color(look::SECOND);
                if ui.add(egui::Button::selectable(to == whence, words).right_text(n)).clicked() {
                    to = whence;
                }
            };
            one(ui, Whence::All, "every video", g.files.len());
            if elsewhere > 0 {
                one(ui, Whence::Elsewhere, "elsewhere", elsewhere);
            }
            for (v, n) in g.videos() {
                one(ui, Whence::Video(v.clone()), v, *n);
            }
        });
    });
    g.filter.whence = to;
    if (bare > 0 || g.filter.bare) && look::button(ui, &format!("No tag ({})", grouped(bare as u64)), true, g.filter.bare).clicked() {
        g.filter.bare = !g.filter.bare;
        g.filter.tags.clear();
    }
    look::help(ui, HELP.part("Pictures"));
}

/// How many there are, and their size; the size at the right.
fn sized(ui: &mut Ui, app: &mut FrameTiles, from_right: bool) {
    let count = match (app.seen, &app.gallery) {
        (Seen::Video, _) => app.tiles().map_or_else(String::new, |t| plural(t.count(), "tile")),
        (Seen::Resources, Some(g)) if g.files_shown().len() < g.files.len() => format!("{} of {}", grouped(g.files_shown().len() as u64), plural(g.files.len() as u64, "picture")),
        (Seen::Resources, g) => g.as_ref().map_or_else(String::new, |g| plural(g.files.len() as u64, "picture")),
    };
    let size = |ui: &mut Ui, app: &mut FrameTiles| {
        ui.spacing_mut().slider_width = 8.0 * UNIT;
        ui.add(egui::Slider::new(&mut app.tile, TILE.0..=TILE.1).step_by(10.0).show_value(false)).on_hover_text("Their size");
    };
    if from_right {
        size(ui, app);
        ui.add_space(0.6 * UNIT);
        said(ui, count);
    } else {
        said(ui, count);
        size(ui, app);
    }
}

/// The tiles made so far, as a thin line that goes once all are.
fn made(ui: &Ui, r: Rect, app: &FrameTiles) {
    if app.seen != Seen::Video || app.tiles().is_none() {
        return;
    }
    let (m, n) = app.made();
    if (m as u64) < n {
        let end = r.left() + r.width() * (m as f32 / n as f32);
        ui.painter().rect_filled(r, 0.0, look::faded(look::LINE, 0.2));
        ui.painter().rect_filled(Rect::from_min_max(r.min, pos2(end, r.bottom())), 0.0, look::AMBER);
        ui.interact(r.expand2(vec2(0.0, 4.0)), ui.scope_id().with("made"), egui::Sense::hover()).on_hover_text(format!("Made {} of {}", grouped(m as u64), grouped(n)));
    }
}

fn said(ui: &mut Ui, words: impl Into<String>) {
    ui.label(egui::RichText::new(words.into()).font(look::read(1.0)).color(look::SECOND));
}

/// A part's heading, its "?" saying its words of the help page.
pub fn headed(ui: &mut Ui, heading: &str, part: &str) {
    ui.horizontal(|ui| {
        let w = ui.available_width() - 1.6 * UNIT;
        ui.allocate_ui(vec2(w, 1.4 * UNIT), |ui| look::heading(ui, heading));
        look::help(ui, HELP.part(part));
    });
}

/// A number, its thousands apart.
pub fn grouped(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// So many of them: `1 tile`, `1 270 tiles`.
pub fn plural(n: u64, what: &str) -> String {
    format!("{} {what}{}", grouped(n), if n == 1 { "" } else { "s" })
}
