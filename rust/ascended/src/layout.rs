//! The layout, fixed in A1 and A2 (docs/ascended-editor-plan/02-the-program.md §7): the View, its views' tabs over it once there are two (the
//! world's, the Tree viewer's), and a column at its right holding the Windows menu by group, the tab chosen, and the Helpbook under it; the
//! status strip along the bottom. Docked from A3 (egui_tiles).
use egui::{Align2, Rect, Stroke, pos2, vec2};
use ui::look;

use crate::tab::{Group, Host};
use crate::tabs::{Open, Which};

/// The column's width and the strip's height, units.
const COLUMN: f32 = 24.0;
const STRIP: f32 = 2.2;
/// The views' tabs' height over the view, units.
const VIEWS: f32 = 2.6;

pub struct Layout {
    /// The tab chosen in the column.
    pub front: Which,
    open: Vec<Open>,
    /// What each tab kept, read from the state file, given to it as it opens.
    kept: serde_json::Map<String, serde_json::Value>,
}

impl Layout {
    pub fn new(front: Which, kept: serde_json::Map<String, serde_json::Value>) -> Layout {
        Layout { front, open: Vec::new(), kept }
    }

    /// The tab `which`, opened if it is not.
    fn opened(&mut self, which: Which, host: &mut Host<'_>) -> usize {
        if let Some(i) = self.open.iter().position(|o| o.which() == which) {
            return i;
        }
        let o = which.open(host, self.kept.get(which.name()));
        self.open.push(o);
        self.open.len() - 1
    }

    /// The whole window laid out over `ui`.
    pub fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        let all = ui.max_rect();
        let u = look::UNIT;
        let column = (COLUMN * u).min(all.width() * 0.45);
        let strip = Rect::from_min_max(pos2(all.left(), all.bottom() - STRIP * u), all.max);
        let side = Rect::from_min_max(pos2(all.right() - column, all.top()), pos2(all.right(), strip.top()));
        let mut seen = Rect::from_min_max(all.min, pos2(side.left(), strip.top()));
        host.front = self.front;
        if host.views.choices().count() > 1 {
            let bar = Rect::from_min_max(seen.min, pos2(seen.right(), seen.top() + VIEWS * u));
            child(ui, bar.shrink2(vec2(0.6 * u, 0.3 * u)), "views", |ui| views_tabs(ui, host));
            seen.min.y = bar.bottom();
        }
        let v = self.opened(Which::View, host);
        child(ui, seen, "view", |ui| self.open[v].ui(ui, host));
        ui.painter().rect_filled(side, 0.0, look::GLASS[0]);
        ui.painter().line_segment([side.left_top(), side.left_bottom()], Stroke::new(1.0, look::LINE));
        let inner = side.shrink2(vec2(0.8 * u, 0.8 * u));
        // (A tab 2.9 units and its spacing; a group's heading.)
        let groups = Group::ALL.iter().filter(|g| self.listed().any(|w| w.group() == **g)).count();
        let menu = Rect::from_min_size(inner.min, vec2(inner.width(), 3.3 * u * self.listed().count() as f32 + 1.4 * u * groups as f32));
        child(ui, menu, "windows", |ui| self.menu(ui, host));
        let body_h = (inner.bottom() - menu.bottom()) * 0.55;
        let body = Rect::from_min_max(pos2(inner.left(), menu.bottom() + 0.6 * u), pos2(inner.right(), menu.bottom() + body_h));
        let front = self.opened(self.front, host);
        child(ui, body, "front", |ui| egui::ScrollArea::vertical().id_salt("front").show(ui, |ui| self.open[front].ui(ui, host)).inner);
        let book = Rect::from_min_max(pos2(inner.left(), body.bottom() + 0.6 * u), inner.max);
        ui.painter().line_segment([pos2(inner.left(), book.top() - 0.3 * u), pos2(inner.right(), book.top() - 0.3 * u)], Stroke::new(1.0, look::FRAME));
        let h = self.opened(Which::Helpbook, host);
        child(ui, book, "helpbook", |ui| self.open[h].ui(ui, host));
        crate::strip::ui(ui, strip, host.views.seen());
    }

    /// The tabs the Windows menu lists: all but the View and the Helpbook, which are always shown.
    fn listed(&self) -> impl Iterator<Item = Which> {
        Which::ALL.iter().copied().filter(|w| !matches!(w, Which::View | Which::Helpbook))
    }

    /// The Windows menu, by group; a group with no tab yet is not listed.
    fn menu(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        for g in Group::ALL {
            let tabs: Vec<Which> = self.listed().filter(|w| w.group() == g).collect();
            if tabs.is_empty() {
                continue;
            }
            ui.label(egui::RichText::new(g.name().to_uppercase()).font(look::titled(0.62)).color(look::HEADING));
            for w in tabs {
                let unsaved = self.open.iter().find(|o| o.which() == w).map_or(0, Open::unsaved);
                let words = if unsaved > 0 { format!("{} ({unsaved})", w.name()) } else { w.name().to_string() };
                let r = look::tab(ui, &words, self.front == w);
                if r.hovered() {
                    look::tell(ui, w.name(), w.help().about);
                }
                if r.clicked() {
                    self.front = w;
                    // (The Tree viewer's own view comes with it.)
                    if w == Which::Trees {
                        host.views.want_trees();
                    }
                }
            }
        }
    }

    /// What each open tab keeps, with what was kept of those not opened this time, for the state file.
    pub fn kept(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut all = self.kept.clone();
        for o in &self.open {
            if let Some(k) = o.kept() {
                all.insert(o.which().name().to_string(), k);
            }
        }
        all
    }

    /// A file dropped on the editor: offered to the tab in front, then to the others open.
    pub fn dropped(&mut self, file: &std::path::Path) -> bool {
        let front = self.front;
        self.open.sort_by_key(|o| o.which() != front);
        self.open.iter_mut().any(|o| o.dropped(file))
    }

    /// The card was lost: every tab made again from what it keeps.
    pub fn again(&mut self) {
        self.kept = self.kept();
        self.open.clear();
    }
}

/// The views' tabs, side by side: the one shown lit.
fn views_tabs(ui: &mut egui::Ui, host: &mut Host<'_>) {
    ui.horizontal(|ui| {
        for s in host.views.choices().collect::<Vec<_>>() {
            if look::button(ui, s.name(), true, host.views.shown == s).clicked() {
                host.views.shown = s;
            }
        }
    });
}

/// A child `ui` over `r`, clipped to it.
fn child<R>(ui: &mut egui::Ui, r: Rect, id: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r).id_salt(id));
    c.set_clip_rect(r.intersect(ui.clip_rect()));
    add(&mut c)
}

/// Text laid at `at` in a rectangle's left middle.
pub fn left_text(p: &egui::Painter, r: Rect, text: &str, font: egui::FontId, colour: egui::Color32) {
    p.text(pos2(r.left(), r.center().y), Align2::LEFT_CENTER, text, font, colour);
}
