//! The bar along the bottom: what is chosen, and what can be done with it, always at the same place: the frames kept with the tags picked,
//! saved, their times copied; the pictures given a note, the last change to their tags undone; all let go. In its middle, how far the
//! frames being kept or saved are, else what was done last.
use egui::{Align2, Color32, Key, Rect, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use crate::app::{FrameTiles, Seen};
use crate::gallery::shortened;
use crate::head::{grouped, plural};
use crate::icons::{Icon, icon};
use crate::{outside, tags};

/// A line of it, its height; all on one from this width, points.
const LINE: f32 = 2.6 * UNIT;
const ONE_LINE: f32 = 72.0 * UNIT;
/// The note's field and the icons beside it; the middle.
const RIGHT: f32 = 23.0 * UNIT;
const MIDDLE: f32 = 22.0 * UNIT;

pub fn height(width: f32) -> f32 {
    if width >= ONE_LINE { LINE + 0.6 * UNIT } else { 2.0 * LINE + 0.6 * UNIT }
}

pub fn bar(ui: &mut Ui, r: Rect, app: &mut FrameTiles) {
    ui.painter().line_segment([r.left_top(), r.right_top()], Stroke::new(2.0, look::LINE));
    let r = Rect::from_min_max(pos2(r.left(), r.top() + 0.6 * UNIT), r.max);
    if r.width() >= ONE_LINE {
        let right = Rect::from_min_max(pos2(r.right() - RIGHT, r.top()), r.max);
        let middle = Rect::from_min_max(pos2(right.left() - MIDDLE - UNIT, r.top()), pos2(right.left() - UNIT, r.bottom()));
        chosen(ui, Rect::from_min_max(r.min, pos2(middle.left() - UNIT, r.bottom())), app);
        status(ui, middle, app);
        ui.scope_builder(egui::UiBuilder::new().max_rect(right), |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                icons(ui, app);
                ui.add_space(0.4 * UNIT);
                note(ui, app);
            });
        });
        return;
    }
    let up = Rect::from_min_size(r.min, vec2(r.width(), LINE));
    let acts = 7.0 * UNIT;
    chosen(ui, Rect::from_min_max(up.min, pos2(up.right() - acts, up.bottom())), app);
    ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(up.right() - acts, up.top()), up.max)), |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| icons(ui, app));
    });
    let down = Rect::from_min_max(pos2(r.left(), up.bottom()), r.max);
    let cut = down.left() + 0.4 * down.width();
    ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_max(down.min, pos2(cut, down.bottom()))), |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| note(ui, app));
    });
    status(ui, Rect::from_min_max(pos2(cut + 0.6 * UNIT, down.top()), down.max), app);
}

/// How many are chosen; in a video, the button that keeps them and the tags they are kept with.
fn chosen(ui: &mut Ui, r: Rect, app: &mut FrameTiles) {
    let (n, what) = match app.seen {
        Seen::Video => (app.chosen.len(), "frame"),
        Seen::Resources => (app.gallery.as_ref().map_or(0, |g| g.chosen.len()), "picture"),
    };
    let words = if r.width() >= 30.0 * UNIT { format!("{} chosen", plural(n as u64, what)) } else { format!("{} chosen", grouped(n as u64)) };
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    p.text(r.left_center(), Align2::LEFT_CENTER, words, look::strong(1.15), if n > 0 { look::GREEN } else { look::SECOND });
    if app.seen == Seen::Resources {
        return;
    }
    // (The button at one place whatever the figure beside it.)
    let x = r.left() + if r.width() >= 30.0 * UNIT { 11.5 * UNIT } else { 7.0 * UNIT };
    let mut end = x;
    ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(x, r.top()), r.max)), |ui| {
        ui.horizontal_centered(|ui| {
            ui.add_enabled_ui(n > 0, |ui| {
                // (A frame seen large has its own: the one of those chosen is then the quieter.)
                let seen = look::button(ui, "Keep", app.view.is_some(), false);
                end = seen.rect.right();
                if seen.on_hover_text("Keep the frames chosen in the resources, with the tags picked").clicked() {
                    app.tag_frames(app.chosen.iter().copied().collect());
                }
            });
        });
    });
    let (words, c) = tags::with(app);
    let left = end + 0.7 * UNIT;
    if r.right() - left > 5.0 * UNIT {
        let g = p.layout_job(shortened(words, look::read(1.0), if n > 0 { c } else { look::SECOND }, r.right() - left));
        p.galley(pos2(left, r.center().y - g.size().y / 2.0), g, c);
    }
}

/// What else can be done with them, from the right.
fn icons(ui: &mut Ui, app: &mut FrameTiles) {
    ui.spacing_mut().item_spacing.x = 0.3 * UNIT;
    if app.seen == Seen::Resources {
        let n = app.gallery.as_ref().map_or(0, |g| g.chosen.len());
        if icon(ui, Icon::Clear, "Deselect all (Esc)", n > 0).clicked()
            && let Some(g) = &mut app.gallery
        {
            g.chosen.clear();
        }
        let (name, can) = app.changed.as_ref().map_or_else(|| ("Undo the last tags given or taken".into(), false), |(what, take)| (tags::undone(what, *take), true));
        if icon(ui, Icon::Undo, &name, can).clicked() {
            app.undo();
        }
        return;
    }
    let some = !app.chosen.is_empty();
    if icon(ui, Icon::Clear, "Deselect all (Esc)", some).clicked() {
        app.chosen.clear();
    }
    if icon(ui, Icon::Copy, "Copy their times", some).clicked() {
        app.copy(&app.chosen());
    }
    let to = app.folder.clone().or_else(|| app.video.as_ref().map(outside::first_folder)).map_or_else(String::new, |f| format!(" in {}", f.display()));
    if icon(ui, Icon::Save, &format!("Save them as PNG{to}"), some).clicked() {
        app.save(app.chosen());
    }
}

/// The note: kept with the frames kept, while it is there; given to the pictures chosen by Enter or its icon.
fn note(ui: &mut Ui, app: &mut FrameTiles) {
    let resources = app.seen == Seen::Resources;
    let to = if resources { app.subjects() } else { Vec::new() };
    let can = !resources || !to.is_empty();
    let mut give = resources && icon(ui, Icon::Done, "Give them this note", can && !app.shelf.note.trim().is_empty()).clicked();
    ui.add_enabled_ui(can, |ui| {
        let hint = if resources { "A note for them" } else { "A note kept with them" };
        let typed = ui.add(egui::TextEdit::singleline(&mut app.shelf.note).hint_text(hint).desired_width(ui.available_width()).font(look::read(1.0)).text_color(look::LIME));
        give |= resources && typed.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !app.shelf.note.trim().is_empty();
    });
    if give {
        app.give_note(to);
    }
}

/// The frames being kept or saved, a bar saying how far; else what was done last.
fn status(ui: &Ui, r: Rect, app: &FrameTiles) {
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let line = |words: String, y: f32, c: Color32| {
        let g = p.layout_job(shortened(words, look::read(1.0), c, r.width()));
        let cut = g.elided;
        p.galley(pos2(r.left(), y - g.size().y / 2.0), g, c);
        cut
    };
    if let Some(j) = app.jobs.values().next() {
        let (done, total) = app.working();
        line(format!("{} {} of {}", j.what, grouped(done as u64), plural(total as u64, "frame")), r.center().y - 0.45 * UNIT, look::AMBER);
        let y = r.center().y + 0.35 * UNIT;
        segments(ui, Rect::from_min_max(pos2(r.left(), y), pos2(r.right(), y + 0.6 * UNIT)), done as f32 / total.max(1) as f32);
    } else if !app.note.is_empty() && line(app.note.clone(), r.center().y, look::LIME) {
        ui.interact(r, ui.scope_id().with("said last"), egui::Sense::hover()).on_hover_text(&app.note);
    }
}

/// A bar cut in segments, as a level meter.
fn segments(ui: &Ui, r: Rect, done: f32) {
    let p = ui.painter();
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.25)), StrokeKind::Inside);
    let (seg, gap) = (0.42 * UNIT, 0.16 * UNIT);
    let end = r.left() + r.width() * done.clamp(0.0, 1.0);
    let mut x = r.left() + 1.0;
    while x + seg <= end {
        p.rect_filled(Rect::from_min_max(pos2(x, r.top() + 1.0), pos2(x + seg, r.bottom() - 1.0)), 0.0, look::AMBER);
        x += seg + gap;
    }
}
