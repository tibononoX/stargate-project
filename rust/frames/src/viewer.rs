//! One frame large, over the tiles: stepped a frame or a second at a time, or to the tile before or after; chosen, saved, its time copied.
//! The frames round it are decoded at the view's size as it opens (a few behind, more ahead), so a step is shown at once.
use std::collections::{BTreeSet, HashMap, HashSet};

use egui::{Align2, Color32, Key, Rect, TextureHandle, TextureOptions, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use crate::decode::{Picture, Run};
use crate::probe::Video;
use crate::spacing::{Tiles, time_written};

/// The frames decoded round the one shown: so many before it, so many after.
const BEHIND: u64 = 6;
const AHEAD: u64 = 18;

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
}

impl View {
    pub fn new(frame: u64) -> View {
        View { frame, size: [0, 0], pictures: HashMap::new(), missing: HashSet::new() }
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
        let (from, to) = (self.frame.saturating_sub(BEHIND), (self.frame + AHEAD).min(video.frames().saturating_sub(1)));
        self.pictures.retain(|f, _| (from.saturating_sub(BEHIND)..=to + AHEAD).contains(f));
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

/// The view in `r`; what it asks.
/// `tags`: those the frame shown is tagged with by F.
pub fn view(ui: &mut Ui, r: Rect, view: &mut View, video: &Video, tiles: &Tiles, chosen: &BTreeSet<u64>, tags: &[String]) -> Option<Asked> {
    let mut asked = keys(ui, view, video, tiles);
    let bar_h = 3.2 * UNIT;
    let hints_h = 1.8 * UNIT;
    let room = Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - bar_h - hints_h));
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
    let bar = Rect::from_min_max(pos2(r.left(), room.bottom()), pos2(r.right(), room.bottom() + bar_h));
    p.line_segment([bar.left_top(), bar.right_top()], egui::Stroke::new(2.0, look::LINE));
    let tile = tiles.from(view.frame + 1).saturating_sub(1);
    let on_tile = tiles.count() > 0 && tiles.frame_of(tile) == view.frame;
    ui.scope_builder(UiBuilder::new().max_rect(bar.shrink2(vec2(UNIT, 0.6 * UNIT))), |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 1.2 * UNIT;
            ui.label(egui::RichText::new(time_written(video.rate.time_of(view.frame), ':')).font(look::titled(1.4)).color(look::WHITE));
            ui.label(egui::RichText::new(format!("frame {}", view.frame)).font(look::read(1.1)));
            let of = if on_tile { format!("tile {} of {}", tile + 1, tiles.count()) } else { format!("after tile {} of {}", tile + 1, tiles.count()) };
            ui.label(egui::RichText::new(of).font(look::read(1.0)).color(look::SECOND));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 0.5 * UNIT;
                if look::button(ui, "Close", true, false).clicked() {
                    asked = Some(Asked::Close(view.frame));
                }
                if look::button(ui, "Copy time", true, false).clicked() {
                    asked = Some(Asked::Copy(view.frame));
                }
                if look::button(ui, "Save", true, false).clicked() {
                    asked = Some(Asked::Save(view.frame));
                }
                if look::button(ui, "Tag", true, false).clicked() {
                    asked = Some(Asked::Tag(view.frame));
                }
                let is = chosen.contains(&view.frame);
                if look::button(ui, if is { "Chosen" } else { "Choose" }, false, is).clicked() {
                    asked = Some(Asked::Choose(view.frame));
                }
                if look::button(ui, ">", true, false).clicked() {
                    view.frame = (view.frame + 1).min(video.frames().saturating_sub(1));
                }
                if look::button(ui, "<", true, false).clicked() {
                    view.frame = view.frame.saturating_sub(1);
                }
            });
        });
    });
    hints(ui, pos2(r.right() - UNIT, r.bottom() - hints_h / 2.0), tags);
    asked
}

fn keys(ui: &Ui, view: &mut View, video: &Video, tiles: &Tiles) -> Option<Asked> {
    let last = video.frames().saturating_sub(1);
    let second = video.rate.per_second().round().max(1.0) as u64;
    // (Keys typed in a tag or a note are the text's.)
    if ui.ctx().text_edit_focused() {
        return None;
    }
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

/// The keys, in the view's bottom right corner (docs/LOOK_RULES.md).
fn hints(ui: &Ui, right: egui::Pos2, tags: &[String]) {
    let p = ui.painter();
    let mut x = right.x;
    let tag = if tags.is_empty() { "keep, no tag".to_string() } else { format!("tag {}", tags.join(", ")) };
    let mut keys = vec![("Esc", "the tiles"), ("C", "copy the time"), ("S", "save"), ("F", tag.as_str())];
    keys.extend([("K", "choose"), ("Up, Down", "the tile before, after"), ("Shift", "a second"), ("Left, Right", "a frame")]);
    for (key, does) in keys {
        x = look::hint(p, pos2(x, right.y), key, does, 0.85) - 1.2 * UNIT;
    }
}
