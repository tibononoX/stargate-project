//! The tile lists' scroll bar, in the gate room computer's colours, and marks along it where the tiles chosen are (the owner, 2026-12-22:
//! "show a little hint on the scrollbar (restyle it for the theme as well) showing where the currently selected frames are on the scroll
//! line (kind like vscode does you know?)"): a solid bar always there, its handle lit when pointed at or held; a green tick for each tile
//! chosen, an amber one for the tile last opened, at their places in the whole list, drawn over the handle. Dragged till the pointer is
//! on a mark, the list shows that tile in the middle of the view, and stays there once let go (`snapped`). Only the tool's own lists:
//! `ui::look` stays the game's.
use egui::{Color32, Id, Rect, Ui, pos2, vec2};
use ui::look::{self, UNIT};

/// The bar's width, and the space between it and the tiles, points.
pub const WIDTH: f32 = 0.75 * UNIT;
pub const MARGIN: f32 = 0.25 * UNIT;
/// How near a mark the pointer must be, the bar dragged, for the list to show its tile, points.
pub const SNAP: f32 = 0.4 * UNIT;

/// The bar as it was the frame before: where it lay, how tall the view was; the list's offset snapped to a mark, and for how many frames
/// more it holds once the bar is let go (egui's own drag may still move it the frame it ends).
#[derive(Clone, Copy)]
struct Was {
    bar: Rect,
    view: f32,
    snapped: Option<(f32, f32)>,
    left: u8,
}

impl Default for Was {
    fn default() -> Was {
        Was { bar: Rect::NOTHING, view: 0.0, snapped: None, left: 0 }
    }
}

/// The bar styled in `ui` (and what is laid in it): solid, the theme's colours.
pub fn styled(ui: &mut Ui) {
    let s = ui.style_mut();
    s.spacing.scroll =
        egui::style::ScrollStyle { bar_width: WIDTH, bar_inner_margin: MARGIN, bar_outer_margin: 0.0, handle_min_length: 2.0 * UNIT, ..egui::style::ScrollStyle::solid() };
    let v = &mut s.visuals;
    v.extreme_bg_color = Color32::from_rgb(0x05, 0x16, 0x22);
    v.widgets.inactive.bg_fill = look::faded(look::LINE, 0.55);
    v.widgets.hovered.bg_fill = look::faded(look::CYAN, 0.8);
    v.widgets.active.bg_fill = look::CYAN;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
        w.corner_radius = egui::CornerRadius::ZERO;
    }
}

/// The list snapped to a mark (the owner, 2026-12-22: "when I click on the scrollbar to scroll the list, if I precisely scroll it until
/// my mouse is on top of one othe highlighted frames, it shows in the list exactly"): while the bar `id` is dragged and the pointer is on a
/// mark, the nearest of the places `at` (points from the list's top, as `marks` takes them) in a list `whole` tall: the offset that shows it
/// in the middle of the view, and that place. Once let go there, the same two frames more; else none.
pub fn snapped(ui: &Ui, id: Id, whole: f32, at: &[f32]) -> Option<(f32, f32)> {
    let mut was: Was = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let (down, from, pointer) = ui.input(|i| (i.pointer.primary_down(), i.pointer.press_origin(), i.pointer.interact_pos()));
    let now = if down && from.is_some_and(|p| was.bar.contains(p)) && whole > 0.0 {
        let on = |p: &f32| pointer.map_or(f32::INFINITY, |y| (was.bar.top() + p / whole * was.bar.height() - y.y).abs());
        let place = at.iter().copied().filter(|p| on(p) <= SNAP).min_by(|a, b| on(a).total_cmp(&on(b)));
        was.snapped = place.map(|p| ((p - was.view / 2.0).clamp(0.0, (whole - was.view).max(0.0)), p));
        was.left = 2;
        was.snapped
    } else if was.left > 0 {
        was.left -= 1;
        was.snapped
    } else {
        None
    };
    ui.data_mut(|d| d.insert_temp(id, was));
    now
}

/// The bar `id` as laid out this frame, and the view's height: what `snapped` reads the next.
pub fn remember(ui: &Ui, id: Id, bar: Rect, view: f32) {
    let was: Was = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    ui.data_mut(|d| d.insert_temp(id, Was { bar, view, ..was }));
}

/// The tiles fade at the ends of their place where there is more past them (docs/UI_STYLE.md): the list as scrolled, `whole` tall.
pub fn fading(ui: &Ui, clip: Rect, state: &egui::scroll_area::State, whole: f32) {
    let down = state.clamped_offset().y;
    look::goes_on(ui, clip, [down, whole - clip.height() - down]);
}

/// The mark the list is snapped to, lit: white, wider than the others.
pub fn lit(ui: &Ui, bar: Rect, whole: f32, place: f32) {
    if whole > 0.0 {
        let y = bar.top() + (place / whole).clamp(0.0, 1.0) * bar.height();
        ui.painter().with_clip_rect(bar.expand(3.0)).rect_filled(Rect::from_center_size(pos2(bar.center().x, y), vec2(bar.width() + 6.0, 4.0)), 0.0, look::WHITE);
    }
}

/// Where the bar lies: right of what the scroll area showed (`inner`), within what it was given (`outer`).
pub fn rect(inner: Rect, outer: Rect) -> Rect {
    Rect::from_min_max(pos2(inner.right() + MARGIN, inner.top()), pos2(outer.right().min(inner.right() + MARGIN + WIDTH), inner.bottom()))
}

/// The marks on `bar`: each a place in the list (its middle, points from the list's top) and its colour, over a list `whole` tall.
pub fn marks(ui: &Ui, bar: Rect, whole: f32, at: impl Iterator<Item = (f32, Color32)>) {
    let p = ui.painter().with_clip_rect(bar.expand(1.0));
    let ppp = ui.ctx().pixels_per_point();
    let tall = (2.0 / ppp).max(2.0);
    for (y, c) in places(bar.y_range(), whole, ppp, at) {
        p.rect_filled(Rect::from_center_size(pos2(bar.center().x, y), vec2(bar.width() + 2.0, tall)), 0.0, c);
    }
}

/// Where frames are kept already: narrow ticks along the bar's left side, under the others.
pub fn kept(ui: &Ui, bar: Rect, whole: f32, at: impl Iterator<Item = f32>) {
    let p = ui.painter().with_clip_rect(bar);
    let ppp = ui.ctx().pixels_per_point();
    for (y, c) in places(bar.y_range(), whole, ppp, at.map(|y| (y, look::LIME))) {
        p.rect_filled(Rect::from_min_size(pos2(bar.left(), y - 1.0), vec2(0.28 * bar.width(), 2.0)), 0.0, c);
    }
}

/// Where the marks fall on a bar spanning `bar` (points), over a list `whole` tall, each on a whole pixel (`ppp` of them a point), top
/// down: a place's share of the list, the same share of the bar; those on one pixel drawn once, the amber one first (the tile opened).
pub fn places(bar: egui::Rangef, whole: f32, ppp: f32, at: impl Iterator<Item = (f32, Color32)>) -> Vec<(f32, Color32)> {
    if whole <= 0.0 || bar.span() <= 0.0 {
        return Vec::new();
    }
    let mut on: Vec<(i64, Color32)> = at.map(|(y, c)| (((bar.min + (y / whole).clamp(0.0, 1.0) * bar.span()) * ppp).round() as i64, c)).collect();
    on.sort_by_key(|(y, c)| (*y, *c != look::AMBER));
    on.dedup_by_key(|(y, _)| *y);
    on.into_iter().map(|(y, c)| (y as f32 / ppp, c)).collect()
}
