//! What every page of the encyclopedia is made with: the volumes' drawings, a row of a list, a fact with its links and its episodes' marks, and the card that
//! says what a link leads to while it is pointed at.
use egui::{Align, Align2, Color32, FontId, Link, Painter, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};

use super::all::{Fact, Lore, Part, words};
use crate::look::{self, CYAN, LIME, LINE, SECOND, TEXT, UNIT, WHITE};

/// The name of a volume's drawing: the shows' episodes have one for all.
pub fn key(volume: &str) -> &str {
    if volume.starts_with("episodes") { "episodes" } else { volume }
}
/// A drawing, so large, its middle there.
pub fn icon(p: &Painter, l: &Lore, key: &str, at: Pos2, size: f32, stroke: Stroke) {
    let by = size / 24.0;
    for line in l.drawings.get(key).into_iter().flatten() {
        p.add(Shape::line(line.iter().map(|q| at + (q.to_vec2() - vec2(12.0, 12.0)) * by).collect(), stroke));
    }
}
pub fn icon_of(l: &Lore, i: usize) -> &str {
    l.volumes.get(l.entries[i].volume).map_or("", |v| key(&v.key))
}
/// Words on one line, cut where they are wider than that.
pub fn cut(p: &Painter, text: &str, font: FontId, colour: Color32, wide: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font, colour);
    job.wrap = egui::text::TextWrapping::truncate_at_width(wide.max(1.0));
    p.layout_job(job)
}

/// A row that can be pressed: its drawing, its name, at its right what is said beside it.
pub struct Row<'a> {
    pub icon: Option<&'a str>,
    pub name: &'a str,
    pub beside: &'a str,
    /// The one that is shown.
    pub on: bool,
    /// Under it: a line with the word searched for.
    pub under: Option<[String; 3]>,
}
pub const ROW: f32 = 2.0 * UNIT;
impl Row<'_> {
    pub fn show(self, ui: &mut Ui, l: &Lore) -> Response {
        let high = if self.under.is_some() { ROW + 1.35 * UNIT } else { ROW };
        let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), high), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, self.name));
        if !ui.is_rect_visible(r) {
            return response;
        }
        let p = ui.painter();
        let lit = response.hovered() || response.has_focus();
        if self.on || lit {
            p.rect_filled(r, 0.0, look::faded(LINE, if self.on { 0.3 } else { 0.12 }));
        }
        if self.on {
            p.rect_filled(Rect::from_min_size(r.min, vec2(0.2 * UNIT, r.height())), 0.0, CYAN);
        }
        let (mut x, y) = (r.left() + 0.6 * UNIT, r.top() + ROW / 2.0);
        if let Some(key) = self.icon {
            icon(p, l, key, pos2(x + 0.5 * UNIT, y), 1.05 * UNIT, Stroke::new(1.2, if self.on || lit { CYAN } else { SECOND }));
            x += 1.6 * UNIT;
        }
        let right = r.right() - 0.5 * UNIT;
        let name = cut(p, self.name, look::read(1.0), if self.on || lit { WHITE } else { TEXT }, right - x);
        // (Its name first: what is beside it has the room that is left.)
        let room = right - x - name.size().x - UNIT;
        p.galley(pos2(x, y - name.size().y / 2.0), name, TEXT);
        if !self.beside.is_empty() && room > 2.0 * UNIT {
            let beside = cut(p, self.beside, look::read(0.85), SECOND, room);
            p.galley(pos2(right - beside.size().x, y - beside.size().y / 2.0), beside, SECOND);
        }
        if let Some([before, word, after]) = &self.under {
            let mut job = egui::text::LayoutJob::default();
            for (text, colour) in [(before, SECOND), (word, LIME), (after, SECOND)] {
                job.append(text, 0.0, egui::TextFormat::simple(look::read(0.85), colour));
            }
            job.wrap = egui::text::TextWrapping::truncate_at_width(right - x);
            p.galley(pos2(x, r.top() + ROW - 0.15 * UNIT), p.layout_job(job), SECOND);
        }
        p.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, look::faded(LINE, 0.12)));
        response
    }
}

/// What an entry is, said while it is pointed at: its name, its kind, its first sentence.
pub fn peek(response: Response, l: &Lore, i: usize) -> Response {
    response.on_hover_ui(|ui| {
        ui.set_max_width(24.0 * UNIT);
        let e = &l.entries[i];
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(1.3 * UNIT, 1.3 * UNIT), Sense::hover());
            icon(ui.painter(), l, icon_of(l, i), r.center(), 1.2 * UNIT, Stroke::new(1.3, CYAN));
            ui.label(RichText::new(&e.name).font(look::strong(1.05)).color(WHITE));
        });
        let kind = if e.marks.is_empty() { e.kind.clone() } else { e.marks.join(", ") };
        if !kind.is_empty() {
            ui.label(RichText::new(kind).font(look::read(0.9)).color(LIME));
        }
        if let Some(f) = e.facts.first() {
            ui.label(RichText::new(words(f)).font(look::read(0.95)).color(TEXT));
        }
    })
}
/// Words that lead to an entry; true as they are pressed.
pub fn link(ui: &mut Ui, l: &Lore, i: usize, words: &str, font: FontId) -> bool {
    let r = ui.add(Link::new(RichText::new(words).font(font).color(CYAN)));
    peek(r, l, i).clicked()
}
/// An episode's mark, in a small frame: pressed, its entry.
fn mark(ui: &mut Ui, l: &Lore, mark: &str, to: Option<usize>) -> bool {
    let g = ui.painter().layout_no_wrap(mark.into(), look::read(0.8), SECOND);
    let (r, response) = ui.allocate_exact_size(vec2(g.size().x + 0.7 * UNIT, 1.15 * UNIT), if to.is_some() { Sense::click() } else { Sense::hover() });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, mark));
    let lit = to.is_some() && (response.hovered() || response.has_focus());
    let c = if lit { CYAN } else { SECOND };
    ui.painter().rect_stroke(r.shrink(0.5), 0.0, Stroke::new(1.0, if lit { CYAN } else { look::faded(LINE, 0.4) }), StrokeKind::Inside);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, mark, look::read(0.8), c);
    to.is_some_and(|i| peek(response, l, i).clicked())
}
/// A fact, wrapped, its links among its words. Gives the entry one pressed.
pub fn said(ui: &mut Ui, l: &Lore, f: &Fact, size: f32, colour: Color32) -> Option<usize> {
    let mut to = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.3 * UNIT);
        ui.spacing_mut().interact_size.y = 1.25 * size * UNIT;
        for p in f {
            match p {
                Part::Words(w) => {
                    ui.label(RichText::new(w).font(look::read(size)).color(colour));
                }
                Part::Link(i, w) => {
                    if link(ui, l, *i, w, look::read(size)) {
                        to = Some(*i);
                    }
                }
                Part::From(all) => {
                    for (m, i) in all {
                        ui.add_space(0.35 * UNIT);
                        if mark(ui, l, m, *i) {
                            to = *i;
                        }
                    }
                    ui.add_space(0.2 * UNIT);
                }
            }
        }
    });
    to
}
/// Names side by side, each leading to its entry, as many lines as they need.
pub fn names(ui: &mut Ui, l: &Lore, all: impl Iterator<Item = usize>) -> Option<usize> {
    let mut to = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(1.1 * UNIT, 0.3 * UNIT);
        for i in all {
            // (A name is never cut in two.)
            let wide = ui.painter().layout_no_wrap(l.entries[i].name.clone(), look::read(0.95), CYAN).size().x;
            if wide > ui.available_size_before_wrap().x {
                ui.end_row();
            }
            if link(ui, l, i, &l.entries[i].name, look::read(0.95)) {
                to = Some(i);
            }
        }
    });
    to
}
/// Others of much the same name, side by side after a word or two: each with its volume's drawing and what it is, which tell them apart.
pub fn others(ui: &mut Ui, l: &Lore, said: &str, all: &[usize]) -> Option<usize> {
    let mut to = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.4 * UNIT, 0.3 * UNIT);
        ui.label(RichText::new(said).font(look::read(0.95)).color(SECOND));
        for &i in all {
            let e = &l.entries[i];
            let kind = if e.marks.is_empty() { e.kind.clone() } else { e.marks.join(", ") };
            // (One is never cut in two.)
            let wide = |t: &str, size: f32| ui.painter().layout_no_wrap(t.into(), look::read(size), CYAN).size().x;
            if wide(&e.name, 0.95) + wide(&kind, 0.85) + 3.0 * UNIT > ui.available_size_before_wrap().x {
                ui.end_row();
            }
            let (r, _) = ui.allocate_exact_size(vec2(1.1 * UNIT, 1.1 * UNIT), Sense::hover());
            icon(ui.painter(), l, icon_of(l, i), r.center(), 1.0 * UNIT, Stroke::new(1.2, SECOND));
            if link(ui, l, i, &e.name, look::read(0.95)) {
                to = Some(i);
            }
            ui.label(RichText::new(kind).font(look::read(0.85)).color(SECOND));
            ui.add_space(0.8 * UNIT);
        }
    });
    to
}
/// A drawing in a frame, pressed: its name is said while it is pointed at.
pub fn tool(ui: &mut Ui, l: &Lore, key: &str, name: &str, on: bool) -> Response {
    let (r, response) = ui.allocate_exact_size(vec2(1.9 * UNIT, 1.9 * UNIT), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let lit = on || response.hovered() || response.has_focus();
    if on {
        ui.painter().rect_filled(r, 0.0, look::CHOSEN);
    }
    icon(ui.painter(), l, key, r.center(), 1.3 * UNIT, Stroke::new(1.4, if lit { CYAN } else { SECOND }));
    response.on_hover_text(name)
}
/// Scrolled to its top where it is asked.
pub fn to_top(ui: &Ui, r: Rect) {
    ui.scroll_to_rect(r, Some(Align::TOP));
}
