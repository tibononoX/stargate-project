//! One frame large, over the tiles: stepped a frame or a second at a time, or to the tile before or after; chosen, saved, its time copied.
//! The frames round it are decoded at the view's size as it opens (a few behind, more ahead, as many as its share of the tool's budget
//! holds), so a step is shown at once. Its keys read only while the tool has them; hinted from its help page's (`page::VIEW_KEYS`; the tiles' too, `tile_hints`).
use std::collections::{BTreeSet, HashMap, HashSet};

use egui::{Align2, Color32, Key, Painter, Rect, TextureHandle, TextureOptions, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use crate::decode::{Picture, Run};
use crate::page::{TILE_KEYS, VIEW_KEYS};
use crate::probe::Video;
use crate::spacing::{Tiles, time_written};

/// The frames decoded round the one shown, at most: so many before it, so many after.
const BEHIND: u64 = 6;
const AHEAD: u64 = 18;
/// The hints' size, and the rows they are laid in.
const HINT: f32 = 0.95;
const HINT_ROW: f32 = 2.0 * UNIT;
/// The bar under the picture holds its words and its buttons on one line from this width, points.
const ONE_LINE: f32 = 56.0 * UNIT;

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

/// The view in `r`; what it asks. `keyed`: its keys are read (the tool has them); `tags`: those the frame shown is tagged with by F.
#[allow(clippy::too_many_arguments)]
pub fn view(ui: &mut Ui, r: Rect, view: &mut View, video: &Video, tiles: &Tiles, chosen: &BTreeSet<u64>, tags: &[String], keyed: bool) -> Option<Asked> {
    let mut asked = if keyed { keys(ui, view, video, tiles) } else { None };
    let hints = hinted(tags);
    let rows = laid(ui.painter(), &hints, r.width() - 2.0 * UNIT);
    let one_line = r.width() >= ONE_LINE;
    let bar_h = if one_line { 3.2 * UNIT } else { bar_lines(r.width()) * 1.9 * UNIT + 1.2 * UNIT };
    let hints_h = rows.len() as f32 * HINT_ROW;
    let room = Rect::from_min_max(r.min, pos2(r.right(), (r.bottom() - bar_h - hints_h).max(r.top() + UNIT)));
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
    ui.scope_builder(UiBuilder::new().max_rect(bar.shrink2(vec2(UNIT, 0.6 * UNIT))), |ui| {
        ui.spacing_mut().item_spacing = vec2(1.2 * UNIT, 0.4 * UNIT);
        if one_line {
            ui.horizontal_centered(|ui| {
                said(ui, view, video, tiles);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 0.5 * UNIT;
                    if let Some(a) = buttons(ui, view, video, chosen, true) {
                        asked = Some(a);
                    }
                });
            });
        } else {
            ui.horizontal_wrapped(|ui| said(ui, view, video, tiles));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 0.5 * UNIT;
                if let Some(a) = buttons(ui, view, video, chosen, false) {
                    asked = Some(a);
                }
            });
        }
    });
    draw_hints(ui.painter(), r, &hints, &rows);
    asked
}

/// The hints laid in `rows`, from the bottom right corner of `r`.
fn draw_hints(p: &Painter, r: Rect, hints: &[(&str, &str, String)], rows: &[Vec<usize>]) {
    for (i, row) in rows.iter().enumerate() {
        let mut x = r.right() - UNIT;
        let y = r.bottom() - HINT_ROW / 2.0 - i as f32 * HINT_ROW;
        for &k in row {
            let (verb, key, does) = &hints[k];
            x = look::hinted(p, pos2(x, y), verb, key, does, HINT) - 1.2 * UNIT;
        }
    }
}

/// The tiles' keys hinted in the bottom right of `r` (the owner, 2026-12-22: "Put the keys in the bottom-right hints"), as many rows as
/// its width asks; what is left above them.
pub fn tile_hints(ui: &Ui, r: Rect) -> Rect {
    let hints: Vec<_> = TILE_KEYS.iter().rev().map(|k| (k.verb.word(), k.key, k.does.to_string())).collect();
    let rows = laid(ui.painter(), &hints, r.width() - 2.0 * UNIT);
    let h = (rows.len() as f32 * HINT_ROW).min(r.height() / 2.0);
    let under = Rect::from_min_max(pos2(r.left(), r.bottom() - h), r.max);
    draw_hints(&ui.painter().with_clip_rect(under.intersect(ui.clip_rect())), under, &hints, &rows);
    Rect::from_min_max(r.min, pos2(r.right(), under.top()))
}

/// The lines the bar takes under `ONE_LINE`: its words', then its buttons'.
fn bar_lines(width: f32) -> f32 {
    let words = if width < 24.0 * UNIT { 2.0 } else { 1.0 };
    words + (32.0 * UNIT / (width - 2.0 * UNIT).max(UNIT)).ceil()
}

/// The frame's time, its number, its tile.
fn said(ui: &mut Ui, view: &View, video: &Video, tiles: &Tiles) {
    let tile = tiles.from(view.frame + 1).saturating_sub(1);
    let on_tile = tiles.count() > 0 && tiles.frame_of(tile) == view.frame;
    ui.label(egui::RichText::new(time_written(video.rate.time_of(view.frame), ':')).font(look::titled(1.4)).color(look::WHITE));
    ui.label(egui::RichText::new(format!("frame {}", view.frame)).font(look::read(1.1)));
    let of = if on_tile { format!("tile {} of {}", tile + 1, tiles.count()) } else { format!("after tile {} of {}", tile + 1, tiles.count()) };
    ui.label(egui::RichText::new(of).font(look::read(1.0)).color(look::SECOND));
}

/// The bar's buttons, from the right (`from_right`) or from the left; what was asked (a step is taken at once).
fn buttons(ui: &mut Ui, view: &mut View, video: &Video, chosen: &BTreeSet<u64>, from_right: bool) -> Option<Asked> {
    let is = chosen.contains(&view.frame);
    let mut order = ["<", ">", if is { "Chosen" } else { "Choose" }, "Tag", "Save", "Copy time", "Close"];
    if from_right {
        order.reverse();
    }
    let mut asked = None;
    for b in order {
        let lesser = !matches!(b, "Choose" | "Chosen");
        if !look::button(ui, b, lesser, b == "Chosen").clicked() {
            continue;
        }
        match b {
            "<" => view.frame = view.frame.saturating_sub(1),
            ">" => view.frame = (view.frame + 1).min(video.frames().saturating_sub(1)),
            "Tag" => asked = Some(Asked::Tag(view.frame)),
            "Save" => asked = Some(Asked::Save(view.frame)),
            "Copy time" => asked = Some(Asked::Copy(view.frame)),
            "Close" => asked = Some(Asked::Close(view.frame)),
            _ => asked = Some(Asked::Choose(view.frame)),
        }
    }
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

/// The keys hinted, from the help page's, right to left: (the verb, the key, what it does); F's words the tags it gives.
pub fn hinted(tags: &[String]) -> Vec<(&'static str, &'static str, String)> {
    VIEW_KEYS
        .iter()
        .rev()
        .map(|k| {
            let does = match k.key {
                "F" if tags.is_empty() => "keep, no tag".to_string(),
                "F" => format!("tag {}", tags.join(", ")),
                _ => k.does.to_string(),
            };
            (k.verb.word(), k.key, does)
        })
        .collect()
}

/// The hints laid in rows `width` wide at most, from the bottom right corner (docs/LOOK_RULES.md): the lowest row first.
fn laid(p: &Painter, hints: &[(&str, &str, String)], width: f32) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut used = 0.0;
    for (i, (verb, key, does)) in hints.iter().enumerate() {
        let w = look::hint_width(p, verb, key, does, HINT) + 1.2 * UNIT;
        if used + w > width && rows.last().is_some_and(|r| !r.is_empty()) {
            rows.push(Vec::new());
            used = 0.0;
        }
        if let Some(r) = rows.last_mut() {
            r.push(i);
        }
        used += w;
    }
    rows
}
