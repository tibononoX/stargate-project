//! The tiles in rows, only those in view drawn; their pictures kept on the card up to their share of the tool's budget, the least lately
//! seen let go first; what is in view asked of the decoder first, then the rows after it, then the one before, no more than the share holds.
use std::collections::{BTreeSet, HashMap, HashSet};

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use crate::bar;
use crate::decode::{MOST, NEAR, Picture, Run, WORKERS};
use crate::probe::Video;
use crate::select::Held;
use crate::spacing::{Tiles, runs, spread, time_written};

/// Between tiles, and the line under each, points.
const GAP: f32 = 10.0;
const LABEL: f32 = 24.0;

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
/// clicking should open the frame instead of single click"); what it does to the frames chosen: `select`.
pub enum Clicked {
    /// A tile to see large, by its index (a double click).
    Open(u64),
    /// A click anywhere on a tile, by its index, and the keys held.
    Choose(u64, Held),
}

/// What the grid asks: what was clicked, the frames to decode (the most wanted first), the tiles' size in pixels, the first tile in view.
pub struct Asked {
    pub clicked: Option<Clicked>,
    pub runs: Vec<Run>,
    pub size: [u32; 2],
    pub first: u64,
}

/// The grid in `r`. `focus`: a tile to scroll to now, and the one to mark.
#[allow(clippy::too_many_arguments)]
pub fn grid(ui: &mut Ui, r: Rect, tiles: &Tiles, kept: &mut Kept, video: &Video, tile: f32, chosen: &BTreeSet<u64>, focus: (Option<u64>, Option<u64>)) -> Asked {
    let ratio = video.size[0] as f32 / video.size[1].max(1) as f32;
    let tile = tile.min(r.width() - 2.0 * GAP).max(UNIT);
    let tile_h = (tile / ratio).round();
    let row_h = tile_h + LABEL + GAP;
    // (Laid beside the scroll bar, always there.)
    let room = r.width() - 4.0 - bar::WIDTH - bar::MARGIN;
    let cols = (((room - GAP) / (tile + GAP)).floor() as u64).max(1);
    let rows = tiles.count().div_ceil(cols);
    let left = ((room - cols as f32 * (tile + GAP) + GAP) / 2.0).max(0.0);
    let ppp = ui.ctx().pixels_per_point();
    let width = (((tile * ppp) / 16.0).ceil() * 16.0).min(video.size[0] as f32) as u32;
    let size = [width, ((width as f32 / ratio / 2.0).round() * 2.0).max(2.0) as u32];
    let mut clicked = None;
    let mut wanted: (Vec<u64>, Vec<u64>, Vec<u64>) = Default::default();
    let mut first_in_view = 0;
    // (Where each tile chosen lies in the whole list, its middle: marked on the bar, the list snapped to it as the bar is dragged over.)
    let place = |i: u64| GAP + (i / cols) as f32 * row_h + tile_h / 2.0;
    let index = |f: u64| tiles.from(f + 1).saturating_sub(1);
    let whole = rows as f32 * row_h + GAP;
    let places: Vec<f32> = chosen.iter().map(|f| place(index(*f))).collect();
    let bar_id = egui::Id::NULL.with("frames-tiles-bar");
    ui.scope_builder(UiBuilder::new().max_rect(r.shrink(2.0)), |ui| {
        bar::styled(ui);
        let mut area = egui::ScrollArea::vertical().id_salt("tiles").auto_shrink(false);
        let snap = bar::snapped(ui, bar_id, whole, &places);
        if let Some(i) = focus.0 {
            area = area.vertical_scroll_offset(((i / cols) as f32 * row_h - (r.height() - row_h) / 2.0).max(0.0));
        } else if let Some((offset, _)) = snap {
            area = area.vertical_scroll_offset(offset);
        }
        let out = area.show_viewport(ui, |ui, seen| {
            ui.set_min_height(rows as f32 * row_h + GAP);
            let top = ui.min_rect().top() + GAP;
            let x0 = ui.min_rect().left() + left;
            let first = ((seen.top() - GAP) / row_h).floor().max(0.0) as u64;
            let last = (((seen.bottom() - GAP) / row_h).floor().max(0.0) as u64).min(rows.saturating_sub(1));
            first_in_view = first * cols;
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
        // (The tiles chosen marked on the bar, and the one last opened; the one snapped to, lit.)
        let on = bar::rect(out.inner_rect, ui.max_rect());
        bar::remember(ui, bar_id, on, out.inner_rect.height());
        let at = places.iter().map(|p| (*p, look::GREEN)).chain(focus.1.map(|i| (place(i), look::AMBER)));
        bar::marks(ui, on, whole, at);
        if let Some((_, p)) = snap {
            bar::lit(ui, on, whole, p);
        }
    });
    // (No more frames wanted than the budget holds, those in view first: those decoded would let go of those in view, decoded again.)
    let mut room = usize::try_from(kept.budget / (u64::from(size[0]) * u64::from(size[1])).max(1)).unwrap_or(usize::MAX).max(1);
    let mut todo = |f: &Vec<u64>| {
        let n = f.len().min(room);
        room -= n;
        f[..n].iter().copied().filter(|f| !kept.kept(*f, size[0])).collect::<Vec<_>>()
    };
    // (Those in view spread over the processes, made at once; then the rows after, the one before.)
    let [view, after, before] = [todo(&wanted.0), todo(&wanted.1), todo(&wanted.2)];
    let runs = spread(&view, NEAR, WORKERS, MOST).into_iter().chain(runs(&after, NEAR, MOST)).chain(runs(&before, NEAR, MOST));
    let first = if tiles.count() > 0 { tiles.frame_of(first_in_view.min(tiles.count() - 1)) } else { 0 };
    Asked { clicked, runs: runs.map(|frames| Run { frames, size, view: false }).collect(), size, first }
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
            p.text(r.center(), Align2::CENTER_CENTER, "No picture", look::read(0.95), look::SECOND);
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
    p.text(pos2(r.left(), y), Align2::LEFT_CENTER, time_written(video.rate.time_of(frame), ':'), look::read(0.95), look::LIME);
    p.text(pos2(r.right(), y), Align2::RIGHT_CENTER, frame.to_string(), look::read(0.85), look::SECOND);
    if response.double_clicked() {
        return Some(Clicked::Open(i));
    }
    response.clicked().then(|| Clicked::Choose(i, Held::at_click(ui)))
}
