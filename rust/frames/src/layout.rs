//! How the tool is laid out, whatever holds it (docs/systems/frame-tiles.md, "The screen"): the header, the tags down the left, the tiles or
//! the picture seen large with their own row over them, the bar of what is chosen along the bottom, the keys in the bottom right corner;
//! under its least size, all in one column that scrolls.
use std::sync::Arc;

use egui::{Key, Rect, Sense, Ui, UiBuilder, pos2, vec2};
use ui::help::Key as Hint;
use ui::look::{self, UNIT};

use crate::app::{FrameTiles, Seen, shares};
use crate::grid::{self, Clicked, Marks};
use crate::page::{PICTURE_KEYS, TILE_KEYS, VIEW_KEYS};
use crate::viewer::{self, Asked, View};
use crate::{act, head, large, tags};

/// Its least size for the tags beside the tiles, points; under it, one column that scrolls.
pub const WIDE: f32 = 40.0 * UNIT;
pub const TALL: f32 = 28.0 * UNIT;
/// The hints' size, and their line's height.
const HINT: f32 = 0.9;
const HINTS: f32 = 1.7 * UNIT;

impl FrameTiles {
    /// The whole tool, inside the rect `ui` is given (no frame nor title of its own: the window's, or the editor's tab); its keys read
    /// only if `keyed` (the window or the tab in front is its own). Its settings kept as they change.
    pub fn ui(&mut self, ui: &mut Ui, keyed: bool) {
        self.taken(ui.ctx());
        self.limit();
        let inner = ui.max_rect();
        // (What was typed in as the last frame ended: Esc lets go of the field first, and is the field's.)
        let keyed = keyed && !self.typing;
        ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
            ui.set_clip_rect(inner.intersect(ui.clip_rect()));
            if inner.width() >= WIDE && inner.height() >= TALL {
                self.two_columns(ui, inner, keyed);
            } else {
                self.one_column(ui, inner, keyed);
            }
        });
        if keyed {
            self.common_keys(ui);
        }
        self.typing = ui.ctx().text_edit_focused();
        self.kept_now();
    }

    /// The keys that hold whatever is seen: T finds a tag; Ctrl + V pastes a picture in the resources.
    fn common_keys(&mut self, ui: &Ui) {
        if struck(ui, Key::T, false) {
            ui.memory_mut(|m| m.request_focus(tags::field()));
        }
        if self.seen == Seen::Resources && struck(ui, Key::V, true) {
            self.paste();
        }
    }

    /// The header, the tags down the left, the tiles at their right, what is chosen along the bottom.
    fn two_columns(&mut self, ui: &mut Ui, inner: Rect, keyed: bool) {
        let header = Rect::from_min_size(inner.min, vec2(inner.width(), 2.6 * UNIT));
        let hints = Rect::from_min_max(pos2(inner.left(), inner.bottom() - HINTS), inner.max);
        let bar = Rect::from_min_max(pos2(inner.left(), hints.top() - act::height(inner.width())), pos2(inner.right(), hints.top()));
        let wide = (0.25 * inner.width()).clamp(15.0 * UNIT, 24.0 * UNIT);
        let side = Rect::from_min_max(pos2(inner.left(), header.bottom() + 0.7 * UNIT), pos2(inner.left() + wide, bar.top() - 0.5 * UNIT));
        let main = Rect::from_min_max(pos2(side.right() + 1.2 * UNIT, header.bottom() + 0.4 * UNIT), pos2(inner.right(), side.bottom()));
        head::head(ui, header, self);
        ui.scope_builder(UiBuilder::new().max_rect(side), |ui| tags::panel(ui, self, true));
        act::bar(ui, bar, self);
        if self.is_large() {
            self.main(ui, main, keyed);
        } else {
            let over = Rect::from_min_size(main.min, vec2(main.width(), 2.5 * UNIT));
            head::over(ui, over, self);
            self.main(ui, Rect::from_min_max(pos2(main.left(), over.bottom()), main.max), keyed);
        }
        self.hints(ui, hints);
    }

    /// All one under the other, scrolled: the header, the tiles (the rest of the rect), what is chosen, the tags.
    fn one_column(&mut self, ui: &mut Ui, inner: Rect, keyed: bool) {
        egui::ScrollArea::vertical().id_salt("one column").auto_shrink(false).show(ui, |ui| {
            let w = ui.available_width();
            head::head_column(ui, self);
            if !self.is_large() {
                head::over_column(ui, self);
            }
            let used = ui.min_rect().height() + act::height(w) + HINTS;
            let (main, _) = ui.allocate_exact_size(vec2(w, (inner.height() - used - 1.2 * UNIT).max(14.0 * UNIT)), Sense::hover());
            self.main(ui, main, keyed);
            let (bar, _) = ui.allocate_exact_size(vec2(w, act::height(w)), Sense::hover());
            act::bar(ui, bar, self);
            let (hints, _) = ui.allocate_exact_size(vec2(w, HINTS), Sense::hover());
            self.hints(ui, hints);
            ui.add_space(0.4 * UNIT);
            tags::panel(ui, self, false);
        });
    }

    /// Whether a frame or a picture is seen large, over the tiles.
    fn is_large(&self) -> bool {
        match self.seen {
            Seen::Video => self.view.is_some(),
            Seen::Resources => self.large().is_some(),
        }
    }

    /// The keys of what is seen, on one line from the bottom right corner; behind a "?" there where they don't fit, or where the window holding the
    /// tool wants them so (`hints_behind`: the Ascended Editor, the owner, 2026-12-24).
    fn hints(&self, ui: &mut Ui, r: Rect) {
        let keys = match (self.seen, self.is_large()) {
            (Seen::Video, true) => VIEW_KEYS,
            (Seen::Resources, true) => PICTURE_KEYS,
            _ => TILE_KEYS,
        };
        let gap = 1.1 * UNIT;
        let wide: f32 = keys.iter().map(|k| look::hint_width(ui.painter(), k.verb.word(), k.key, k.does, HINT) + gap).sum();
        if self.behind || wide > r.width() {
            let at = pos2(r.right() - 0.7 * UNIT, r.center().y);
            let seen = ui.interact(Rect::from_center_size(at, vec2(1.4, 1.4) * UNIT), ui.scope_id().with("keys"), Sense::hover());
            look::asked(ui.painter(), at, seen.hovered());
            seen.on_hover_ui(|ui| listed(ui, keys));
            return;
        }
        let mut x = r.right();
        for k in keys.iter().rev() {
            x = look::hinted(ui.painter(), pos2(x, r.center().y), k.verb.word(), k.key, k.does, HINT) - gap;
        }
    }

    fn main(&mut self, ui: &mut Ui, r: Rect, keyed: bool) {
        ui.painter().rect_stroke(r, 0.0, egui::Stroke::new(1.0, look::faded(look::LINE, 0.25)), egui::StrokeKind::Inside);
        if self.seen == Seen::Resources { self.pictures(ui, r, keyed) } else { self.frames(ui, r, keyed) }
    }

    /// The resources' pictures, or the one seen large.
    fn pictures(&mut self, ui: &mut Ui, r: Rect, keyed: bool) {
        let Some(g) = &mut self.gallery else { return };
        let mut asked = None;
        if g.large.is_some() {
            asked = large::large(ui, r, g, &self.shelf, shares(self.budget).1, keyed);
        } else {
            if keyed && struck(ui, Key::Escape, false) {
                g.chosen.clear();
            }
            if keyed && all(ui) {
                g.choose_all();
            }
            g.ui(ui, r, self.tile, &self.shelf);
        }
        match asked {
            Some(large::Asked::Open(f)) => g.open(&f),
            Some(large::Asked::Video(of)) => self.go(of),
            None => {}
        }
    }

    /// The video's tiles, or the frame seen large.
    fn frames(&mut self, ui: &mut Ui, r: Rect, keyed: bool) {
        let (Some(v), Some(tiles)) = (self.read(), self.tiles()) else {
            let shown = ui.painter().layout(self.waiting(), look::read(1.1), look::SECOND, r.width() - 2.0 * UNIT);
            ui.painter().galley(r.center() - shown.size() / 2.0, shown, look::SECOND);
            return;
        };
        let mut runs = Vec::new();
        let mut marks = Marks { chosen: &self.chosen, focus: (None, self.focused), shelf: &self.shelf, frames: self.shelf.frames_of(&v.path) };
        if let Some(view) = &mut self.view {
            let asked = viewer::view(ui, r, view, &v, &tiles, &marks, keyed);
            runs.extend(view.wanted(&v));
            match asked {
                Some(Asked::Close(frame)) => {
                    self.focus = Some(tiles.from(frame + 1).saturating_sub(1));
                    self.focused = self.focus;
                    self.last_frame = Some(frame);
                    self.view = None;
                }
                Some(Asked::Choose(f)) => {
                    if !self.chosen.remove(&f) {
                        self.chosen.insert(f);
                    }
                    self.clicks.at(tiles.from(f + 1).saturating_sub(1));
                }
                Some(Asked::Save(f)) => self.save(vec![f]),
                Some(Asked::Tag(f)) => self.tag_frames(vec![f]),
                Some(Asked::Copy(f)) => self.copy(&[f]),
                None => {}
            }
            self.ask(&runs);
            return;
        }
        marks.focus.0 = self.focus.take();
        let asked = grid::grid(ui, r, &tiles, &mut self.kept, &v, self.tile, &marks);
        runs.extend(asked.runs);
        self.size = asked.size;
        // (What is asked first, then the background: else its processes take the tiles in view.)
        self.ask(&runs);
        if let Some(d) = &self.decoder {
            d.focus(asked.first);
            // (Every tile, made in the background: given again when they change, as the shots' scan goes or the size does.)
            let n = tiles.count();
            let key = (n, if n > 0 { tiles.frame_of(0) } else { 0 }, if n > 0 { tiles.frame_of(n - 1) } else { 0 }, asked.size);
            if self.planned != Some(key) {
                d.plan(Arc::new((0..n).map(|i| tiles.frame_of(i)).collect()), asked.size);
                self.planned = Some(key);
            }
        }
        if keyed && struck(ui, Key::Escape, false) {
            self.chosen.clear();
        }
        if keyed && all(ui) {
            self.chosen = (0..tiles.count()).map(|i| tiles.frame_of(i)).collect();
        }
        match asked.clicked {
            // (Its first click chose it, or let it go: undone.)
            Some(Clicked::Open(i)) => {
                self.clicks.opened(&mut self.chosen, i);
                self.view = Some(View::new(tiles.frame_of(i), shares(self.budget).1));
                self.last_frame = Some(tiles.frame_of(i));
            }
            Some(Clicked::Choose(i, held)) => self.clicks.click(&mut self.chosen, i, held, |k| (k < tiles.count()).then(|| tiles.frame_of(k))),
            None => {}
        }
    }
}

/// The keys one under the other, each with what it does.
fn listed(ui: &mut Ui, keys: &[Hint]) {
    for k in keys {
        let w = look::hint_width(ui.painter(), k.verb.word(), k.key, k.does, HINT);
        let (r, _) = ui.allocate_exact_size(vec2(w, HINTS), Sense::hover());
        look::hinted(ui.painter(), r.right_center(), k.verb.word(), k.key, k.does, HINT);
    }
}

/// A key pressed with Ctrl held, or with nothing held (as they were when it was pressed).
fn struck(ui: &Ui, wanted: Key, ctrl: bool) -> bool {
    ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { key, pressed: true, modifiers, .. } if *key == wanted && modifiers.ctrl == ctrl && !modifiers.alt)))
}

/// Ctrl + A: all that is shown chosen.
fn all(ui: &Ui) -> bool {
    struck(ui, Key::A, true)
}
