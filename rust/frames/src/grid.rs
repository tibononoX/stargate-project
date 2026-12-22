//! The tiles in rows, only those in view drawn; their pictures kept on the card up to their share of the tool's budget, the least lately
//! seen let go first; what is in view asked of the decoder first, then the rows after it, then the one before, no more than the share holds.
use std::collections::{BTreeSet, HashMap, HashSet};

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use crate::decode::{MOST, NEAR, Picture, Run};
use crate::probe::Video;
use crate::spacing::{Tiles, runs, time_written};

/// Between tiles, and the line under each, points.
const GAP: f32 = 10.0;
const LABEL: f32 = 20.0;

struct Kept1 {
    texture: TextureHandle,
    width: u32,
    pixels: u64,
    used: u64,
}

/// The tiles' pictures, by frame.
pub struct Kept {
    pictures: HashMap<u64, Kept1>,
    missing: HashSet<u64>,
    pixels: u64,
    clock: u64,
    /// The pixels they may take on the card.
    budget: u64,
}

impl Default for Kept {
    fn default() -> Kept {
        Kept { pictures: HashMap::new(), missing: HashSet::new(), pixels: 0, clock: 0, budget: crate::app::BUDGET / 2 }
    }
}

impl Kept {
    /// Held under a budget of pixels: the least lately seen let go.
    pub fn limit(&mut self, budget: u64) {
        self.budget = budget;
        self.fit(None);
    }

    /// The pixels on the card.
    pub fn pixels(&self) -> u64 {
        self.pixels
    }

    fn fit(&mut self, keep: Option<u64>) {
        while self.pixels > self.budget {
            let Some((&oldest, _)) = self.pictures.iter().filter(|(f, _)| Some(**f) != keep).min_by_key(|(_, k)| k.used) else { break };
            if let Some(k) = self.pictures.remove(&oldest) {
                self.pixels -= k.pixels;
            }
        }
    }

    pub fn clear(&mut self) {
        self.pictures.clear();
        self.missing.clear();
        self.pixels = 0;
    }

    pub fn insert(&mut self, ctx: &egui::Context, p: Picture) {
        let [w, h] = p.size;
        let image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &p.rgba);
        let texture = ctx.load_texture(format!("frame {}", p.frame), image, TextureOptions::LINEAR);
        self.clock += 1;
        let pixels = u64::from(w) * u64::from(h);
        if let Some(old) = self.pictures.insert(p.frame, Kept1 { texture, width: w, pixels, used: self.clock }) {
            self.pixels -= old.pixels;
        }
        self.pixels += pixels;
        self.fit(Some(p.frame));
    }

    pub fn missed(&mut self, frames: &[u64]) {
        self.missing.extend(frames);
    }

    /// Kept for its picture, and whether it is as wide as `width`, near enough.
    pub fn kept(&self, frame: u64, width: u32) -> bool {
        self.missing.contains(&frame) || self.pictures.get(&frame).is_some_and(|k| k.width * 4 >= width * 3)
    }

    fn seen(&mut self, frame: u64) -> Option<egui::TextureId> {
        self.clock += 1;
        let k = self.pictures.get_mut(&frame)?;
        k.used = self.clock;
        Some(k.texture.id())
    }

    pub fn count(&self) -> usize {
        self.pictures.len()
    }
}

/// What a click on a tile asked (the owner, 2026-12-22: "selecting a frame can be done by clicking anywhere on its tile [...], and double
/// clicking should open the frame instead of single click").
pub enum Clicked {
    /// A tile to see large, by its index (a double click: its first click chose it).
    Open(u64),
    /// A frame chosen, or let go if it was, by its tile's index and its frame (a click anywhere on it, Ctrl held or not).
    Choose(u64, u64),
    /// The tiles from the one last clicked to this one chosen (Shift+click).
    Range(u64),
}

/// The grid in `r`: what was clicked, and the frames to decode, the most wanted first. `focus`: a tile to scroll to now, and the one to mark.
#[allow(clippy::too_many_arguments)]
pub fn grid(
    ui: &mut Ui,
    r: Rect,
    tiles: &Tiles,
    kept: &mut Kept,
    video: &Video,
    tile: f32,
    chosen: &BTreeSet<u64>,
    focus: (Option<u64>, Option<u64>),
) -> (Option<Clicked>, Vec<Run>) {
    let ratio = video.size[0] as f32 / video.size[1].max(1) as f32;
    let tile = tile.min(r.width() - 2.0 * GAP).max(UNIT);
    let tile_h = (tile / ratio).round();
    let row_h = tile_h + LABEL + GAP;
    let cols = (((r.width() - GAP) / (tile + GAP)).floor() as u64).max(1);
    let rows = tiles.count().div_ceil(cols);
    let left = ((r.width() - cols as f32 * (tile + GAP) + GAP) / 2.0).max(0.0);
    let ppp = ui.ctx().pixels_per_point();
    let width = (((tile * ppp) / 16.0).ceil() * 16.0).min(video.size[0] as f32) as u32;
    let size = [width, ((width as f32 / ratio / 2.0).round() * 2.0).max(2.0) as u32];
    let mut clicked = None;
    let mut wanted: (Vec<u64>, Vec<u64>, Vec<u64>) = Default::default();
    ui.scope_builder(UiBuilder::new().max_rect(r.shrink(2.0)), |ui| {
        let mut area = egui::ScrollArea::vertical().id_salt("tiles").auto_shrink(false);
        if let Some(i) = focus.0 {
            area = area.vertical_scroll_offset(((i / cols) as f32 * row_h - (r.height() - row_h) / 2.0).max(0.0));
        }
        area.show_viewport(ui, |ui, seen| {
            ui.set_min_height(rows as f32 * row_h + GAP);
            let top = ui.min_rect().top() + GAP;
            let x0 = ui.min_rect().left() + left;
            let first = ((seen.top() - GAP) / row_h).floor().max(0.0) as u64;
            let last = (((seen.bottom() - GAP) / row_h).floor().max(0.0) as u64).min(rows.saturating_sub(1));
            for row in first..=last {
                for i in row * cols..((row + 1) * cols).min(tiles.count()) {
                    let at = pos2(x0 + (i % cols) as f32 * (tile + GAP), top + row as f32 * row_h);
                    let frame = tiles.frame_of(i);
                    if let Some(c) = one(ui, Rect::from_min_size(at, vec2(tile, tile_h)), i, frame, kept, video, chosen.contains(&frame), focus.1 == Some(i)) {
                        clicked = Some(c);
                    }
                }
            }
            let frames = |a: u64, b: u64| (a.min(tiles.count())..b.min(tiles.count())).map(|i| tiles.frame_of(i)).collect::<Vec<_>>();
            wanted = (frames(first * cols, (last + 1) * cols), frames((last + 1) * cols, (last + 4) * cols), frames(first.saturating_sub(1) * cols, first * cols));
        });
    });
    // (No more frames wanted than the budget holds, those in view first: those decoded would let go of those in view, decoded again.)
    let mut room = usize::try_from(kept.budget / (u64::from(size[0]) * u64::from(size[1])).max(1)).unwrap_or(usize::MAX).max(1);
    let mut todo = |f: &Vec<u64>| {
        let n = f.len().min(room);
        room -= n;
        f[..n].iter().copied().filter(|f| !kept.kept(*f, size[0])).collect::<Vec<_>>()
    };
    let wanted = [todo(&wanted.0), todo(&wanted.1), todo(&wanted.2)];
    let asked = wanted.iter().flat_map(|f| runs(f, NEAR, MOST)).map(|frames| Run { frames, size, view: false }).collect();
    (clicked, asked)
}

#[allow(clippy::too_many_arguments)]
fn one(ui: &mut Ui, r: Rect, i: u64, frame: u64, kept: &mut Kept, video: &Video, chosen: bool, focused: bool) -> Option<Clicked> {
    let response = ui.interact(r, ui.scope_id().with(("tile", i)), Sense::click());
    let p = ui.painter();
    p.rect_filled(r, 0.0, Color32::from_rgb(0x06, 0x18, 0x2a));
    match kept.seen(frame) {
        Some(t) => {
            p.image(t, r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        None if kept.missing.contains(&frame) => {
            p.text(r.center(), Align2::CENTER_CENTER, "No picture", look::read(0.8), look::SECOND);
        }
        None => {}
    }
    let (edge, wide) = if focused {
        (look::AMBER, 2.0)
    } else if chosen {
        (look::GREEN, 2.0)
    } else if response.hovered() {
        (look::CYAN, 1.0)
    } else {
        (look::faded(look::LINE, 0.25), 1.0)
    };
    p.rect_stroke(r, 0.0, Stroke::new(wide, edge), StrokeKind::Inside);
    let mark = Rect::from_min_size(pos2(r.right() - 1.4 * UNIT, r.top() + 0.3 * UNIT), vec2(1.1 * UNIT, 1.1 * UNIT));
    if chosen {
        p.rect_filled(mark, 0.0, look::GREEN);
    } else if response.hovered() {
        p.rect_filled(mark, 0.0, look::faded(look::GROUND, 0.6));
        p.rect_stroke(mark, 0.0, Stroke::new(2.0, look::LINE), StrokeKind::Inside);
    }
    let y = r.bottom() + LABEL / 2.0 + 1.0;
    p.text(pos2(r.left(), y), Align2::LEFT_CENTER, time_written(video.rate.time_of(frame), ':'), look::read(0.8), look::LIME);
    p.text(pos2(r.right(), y), Align2::RIGHT_CENTER, frame.to_string(), look::read(0.75), look::SECOND);
    if response.double_clicked() {
        return Some(Clicked::Open(i));
    }
    if !response.clicked() {
        return None;
    }
    // (The keys held at the click itself: egui keeps those at the frame's end, gone if let go within it.)
    let held = ui.input(|i| {
        i.events
            .iter()
            .rev()
            .find_map(|e| if let egui::Event::PointerButton { button: egui::PointerButton::Primary, modifiers, .. } = e { Some(*modifiers) } else { None })
            .unwrap_or(i.modifiers)
    });
    Some(if held.shift { Clicked::Range(i) } else { Clicked::Choose(i, frame) })
}
