//! One frame large, over the tiles: stepped a frame or a second at a time, or to the tile before or after; chosen, saved, its time copied.
//! The frames round it are decoded at the view's size as it opens (a few behind, more ahead, as many as its share of the tool's budget
//! holds), so a step is shown at once. Under it the whole video as a line, to go anywhere in it. Its keys read only while the tool has them.
use std::collections::{BTreeSet, HashMap, HashSet};

use egui::{Align2, Color32, Key, Rect, TextureHandle, TextureOptions, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use crate::decode::{Picture, Run};
use crate::grid::Marks;
use crate::icons::{Icon, icon};
use crate::probe::Video;
use crate::spacing::{Tiles, time_written};

/// The frames decoded round the one shown, at most: so many before it, so many after.
const BEHIND: u64 = 6;
const AHEAD: u64 = 18;
/// The line of the whole video, its height.
const LINE: f32 = 1.5 * UNIT;
/// The bar under the picture holds its words and its buttons on one line from this width, points.
const ONE_LINE: f32 = 58.0 * UNIT;

pub enum Asked {
    /// Back to the tiles, from this frame.
    Close(u64),
    Choose(u64),
    Save(u64),
    Copy(u64),
    /// Kept in the show's resources, with the tags picked.
    Tag(u64),
}

pub struct View {
    pub frame: u64,
    /// The pictures' size, pixels: the view's, as big as the video at most.
    size: [u32; 2],
    pictures: HashMap<u64, TextureHandle>,
    missing: HashSet<u64>,
    /// The pixels its pictures may take on the card.
    pub budget: u64,
}

impl View {
    pub fn new(frame: u64, budget: u64) -> View {
        View { frame, size: [0, 0], pictures: HashMap::new(), missing: HashSet::new(), budget }
    }

    /// The frames kept round the one shown: so many before, so many after (the share of the budget allowing).
    pub fn reach(&self) -> (u64, u64) {
        let each = u64::from(self.size[0]) * u64::from(self.size[1]);
        let n = (self.budget / each.max(1)).max(1);
        let behind = BEHIND.min((n - 1) / 4);
        (behind, AHEAD.min(n - 1 - behind))
    }

    /// How many pictures are on the card.
    pub fn count(&self) -> usize {
        self.pictures.len()
    }

    /// Their size, pixels.
    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    pub fn clear(&mut self) {
        self.pictures.clear();
        self.missing.clear();
    }

    pub fn take(&mut self, ctx: &egui::Context, p: Picture) {
        if p.size != self.size {
            return;
        }
        let image = egui::ColorImage::from_rgba_unmultiplied([p.size[0] as usize, p.size[1] as usize], &p.rgba);
        self.pictures.insert(p.frame, ctx.load_texture(format!("view {}", p.frame), image, TextureOptions::LINEAR));
    }

    pub fn missed(&mut self, frames: &[u64]) {
        self.missing.extend(frames);
    }

    /// The frames round the one shown that aren't decoded yet; those far from it let go.
    pub fn wanted(&mut self, video: &Video) -> Option<Run> {
        let (behind, ahead) = self.reach();
        let (from, to) = (self.frame.saturating_sub(behind), (self.frame + ahead).min(video.frames().saturating_sub(1)));
        self.pictures.retain(|f, _| (from..=self.frame + ahead).contains(f));
        if self.size[0] == 0 {
            return None;
        }
        // (The one shown first: from it on, then those behind it.)
        let ahead: Vec<u64> = (self.frame..=to).filter(|f| !self.pictures.contains_key(f) && !self.missing.contains(f)).collect();
        let behind: Vec<u64> = (from..self.frame).filter(|f| !self.pictures.contains_key(f) && !self.missing.contains(f)).collect();
        let frames = if ahead.first() == Some(&self.frame) || behind.is_empty() { ahead } else { behind };
        (!frames.is_empty()).then(|| Run { frames: contiguous(&frames), size: self.size, view: true })
    }

    /// The picture closest to the frame shown, and whether it is that frame's.
    fn nearest(&self) -> Option<(egui::TextureId, bool)> {
        if let Some(t) = self.pictures.get(&self.frame) {
            return Some((t.id(), true));
        }
        self.pictures.iter().min_by_key(|(f, _)| f.abs_diff(self.frame)).map(|(_, t)| (t.id(), false))
    }
}

/// The first frames of a list that follow each other (a run read in one pass).
fn contiguous(frames: &[u64]) -> Vec<u64> {
    let mut out: Vec<u64> = Vec::new();
    for &f in frames {
        if out.last().is_some_and(|l| f != l + 1) {
            break;
        }
        out.push(f);
    }
    out
}

/// The view in `r`; what it asks. `keyed`: its keys are read (the tool has them, and nothing is typed).
pub fn view(ui: &mut Ui, r: Rect, view: &mut View, video: &Video, tiles: &Tiles, marks: &Marks<'_>, keyed: bool) -> Option<Asked> {
    let mut asked = if keyed { keys(ui, view, video, tiles) } else { None };
    let one_line = r.width() >= ONE_LINE;
    let bar_h = LINE + if one_line { 3.0 * UNIT } else { bar_lines(r.width()) * 2.1 * UNIT + 0.8 * UNIT };
    let room = Rect::from_min_max(r.min, pos2(r.right(), (r.bottom() - bar_h).max(r.top() + UNIT)));
    let ppp = ui.ctx().pixels_per_point();
    let ratio = video.size[0] as f32 / video.size[1].max(1) as f32;
    let fit = if room.width() / room.height() > ratio { vec2(room.height() * ratio, room.height()) } else { vec2(room.width(), room.width() / ratio) };
    let want_w = (((fit.x * ppp) / 64.0).ceil() * 64.0).min(video.size[0] as f32).max(64.0) as u32;
    let size = [want_w, ((want_w as f32 / ratio / 2.0).round() * 2.0).max(2.0) as u32];
    if size != view.size {
        view.size = size;
        view.clear();
    }
    let p = ui.painter();
    p.rect_filled(r, 0.0, look::GROUND);
    let shown = Rect::from_center_size(room.center(), fit);
    p.rect_filled(shown, 0.0, Color32::BLACK);
    match view.nearest() {
        Some((t, own)) => {
            p.image(t, shown, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), if own { Color32::WHITE } else { Color32::from_gray(110) });
        }
        None if view.missing.contains(&view.frame) => {
            p.text(shown.center(), Align2::CENTER_CENTER, "No picture at this frame", look::read(1.0), look::SECOND);
        }
        None => {}
    }
    if ui.interact(shown, ui.scope_id().with("view picture"), egui::Sense::click()).clicked() {
        asked = Some(Asked::Close(view.frame));
    }
    line(ui, Rect::from_min_size(pos2(r.left(), room.bottom()), vec2(r.width(), LINE)), view, video, marks);
    let bar = Rect::from_min_max(pos2(r.left(), room.bottom() + LINE), pos2(r.right(), room.bottom() + bar_h));
    ui.scope_builder(UiBuilder::new().max_rect(bar.shrink2(vec2(UNIT, 0.4 * UNIT))), |ui| {
        ui.spacing_mut().item_spacing = vec2(1.2 * UNIT, 0.3 * UNIT);
        if one_line {
            ui.horizontal_centered(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 0.4 * UNIT;
                    asked = buttons(ui, view, video, marks.chosen, true).or(asked.take());
                    ui.add_space(UNIT);
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 1.2 * UNIT;
                        said(ui, view, video, tiles, marks);
                    });
                });
            });
        } else {
            ui.horizontal_wrapped(|ui| said(ui, view, video, tiles, marks));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 0.4 * UNIT;
                asked = buttons(ui, view, video, marks.chosen, false).or(asked.take());
            });
        }
    });
    asked
}

/// The whole video as a line under the picture: what is kept in it already, the frames chosen, where one is; a click or a drag goes there.
fn line(ui: &Ui, r: Rect, view: &mut View, video: &Video, marks: &Marks<'_>) {
    let last = video.frames().saturating_sub(1).max(1);
    let track = r.shrink2(vec2(UNIT, 0.35 * UNIT));
    let seen = ui.interact(r, ui.scope_id().with("view line"), egui::Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let at = |x: f32| ((f64::from((x - track.left()) / track.width()).clamp(0.0, 1.0)) * last as f64).round() as u64;
    if let Some(x) = seen.interact_pointer_pos().filter(|_| seen.clicked() || seen.dragged()) {
        view.frame = at(x.x);
    }
    let x = |f: u64| track.left() + (f as f64 / last as f64) as f32 * track.width();
    let p = ui.painter();
    p.rect_filled(Rect::from_center_size(track.center(), vec2(track.width(), 2.0)), 0.0, look::faded(look::LINE, 0.4));
    let tick = |f: u64, h: f32, w: f32, c| {
        p.rect_filled(Rect::from_center_size(pos2(x(f), track.center().y), vec2(w, h)), 0.0, c);
    };
    for f in marks.frames.into_iter().flatten().map(|(f, _)| *f) {
        tick(f, 0.4 * track.height(), 1.5, look::LIME);
    }
    for f in marks.chosen {
        tick(*f, 0.8 * track.height(), 2.0, look::GREEN);
    }
    tick(view.frame, track.height() + 4.0, 3.0, look::WHITE);
    if let Some(to) = seen.hover_pos() {
        let words = time_written(video.rate.time_of(at(to.x)), ':');
        seen.on_hover_text_at_pointer(words);
    }
}

/// The lines the bar takes under `ONE_LINE`: its words', then its buttons'.
fn bar_lines(width: f32) -> f32 {
    let words = if width < 34.0 * UNIT { 2.0 } else { 1.0 };
    words + (24.0 * UNIT / (width - 2.0 * UNIT).max(UNIT)).ceil()
}

/// The frame's time, its number, its tile; the tags it is kept with, if it is.
fn said(ui: &mut Ui, view: &View, video: &Video, tiles: &Tiles, marks: &Marks<'_>) {
    let tile = tiles.from(view.frame + 1).saturating_sub(1);
    let on_tile = tiles.count() > 0 && tiles.frame_of(tile) == view.frame;
    ui.label(egui::RichText::new(time_written(video.rate.time_of(view.frame), ':')).font(look::titled(1.2)).color(look::WHITE));
    ui.label(egui::RichText::new(format!("frame {}", view.frame)).font(look::read(1.0)));
    let of = if on_tile { format!("tile {} of {}", tile + 1, tiles.count()) } else { format!("after tile {} of {}", tile + 1, tiles.count()) };
    ui.label(egui::RichText::new(of).font(look::read(1.0)).color(look::SECOND));
    if let Some(t) = marks.tags(view.frame, view.frame + 1) {
        ui.add(egui::Label::new(egui::RichText::new(format!("Kept: {t}")).font(look::read(1.0)).color(look::LIME)).truncate());
    }
}

/// The bar's buttons, from the right (`from_right`) or from the left; what was asked (a step is taken at once).
fn buttons(ui: &mut Ui, view: &mut View, video: &Video, chosen: &BTreeSet<u64>, from_right: bool) -> Option<Asked> {
    let is = chosen.contains(&view.frame);
    let last = video.frames().saturating_sub(1);
    let mut order = [0, 1, 2, 3, 4, 5, 6];
    if from_right {
        order.reverse();
    }
    let mut asked = None;
    for b in order {
        match b {
            0 if icon(ui, Icon::Before, "A frame back", view.frame > 0).clicked() => view.frame = view.frame.saturating_sub(1),
            1 if icon(ui, Icon::After, "A frame on", view.frame < last).clicked() => view.frame = (view.frame + 1).min(last),
            2 if look::button(ui, if is { "Chosen" } else { "Choose" }, true, is).clicked() => asked = Some(Asked::Choose(view.frame)),
            3 if look::button(ui, "Keep this one", false, false).clicked() => asked = Some(Asked::Tag(view.frame)),
            4 if icon(ui, Icon::Save, "Save as PNG", true).clicked() => asked = Some(Asked::Save(view.frame)),
            5 if icon(ui, Icon::Copy, "Copy the time", true).clicked() => asked = Some(Asked::Copy(view.frame)),
            6 if icon(ui, Icon::Tiles, "Back to the tiles", true).clicked() => asked = Some(Asked::Close(view.frame)),
            _ => {}
        }
    }
    asked
}

fn keys(ui: &Ui, view: &mut View, video: &Video, tiles: &Tiles) -> Option<Asked> {
    let last = video.frames().saturating_sub(1);
    let second = video.rate.per_second().round().max(1.0) as u64;
    ui.input(|i| {
        for e in &i.events {
            let egui::Event::Key { key, pressed: true, modifiers, .. } = e else { continue };
            let step = if modifiers.shift { second } else { 1 };
            match key {
                Key::ArrowRight => view.frame = (view.frame + step).min(last),
                Key::ArrowLeft => view.frame = view.frame.saturating_sub(step),
                Key::ArrowDown | Key::PageDown => {
                    let next = tiles.from(view.frame + 1);
                    if next < tiles.count() {
                        view.frame = tiles.frame_of(next);
                    }
                }
                Key::ArrowUp | Key::PageUp => {
                    if let Some(before) = tiles.from(view.frame).checked_sub(1) {
                        view.frame = tiles.frame_of(before);
                    }
                }
                Key::Escape => return Some(Asked::Close(view.frame)),
                Key::K => return Some(Asked::Choose(view.frame)),
                Key::S => return Some(Asked::Save(view.frame)),
                Key::F => return Some(Asked::Tag(view.frame)),
                Key::C => return Some(Asked::Copy(view.frame)),
                _ => {}
            }
        }
        None
    })
}
