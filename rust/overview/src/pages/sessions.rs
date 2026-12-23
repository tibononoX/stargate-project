//! Every session: those at work and those stopped with steps left, each with all it has ahead; and the quiet ones, with what they last reported.
use egui::{Align2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use crate::parts::{Shape, bar, columns, heading, laid, lit, none, row, say, scrolled, step, tip, under};
use crate::read::record::At;
use crate::view::{Card, Doing, View};

/// Side by side.
const ACROSS: usize = 3;

pub fn draw(ui: &mut Ui, r: Rect, v: &View) {
    let [left, right] = columns(r, [80.0, 28.0], 3.4);
    let rest = heading(ui, left, "What each does, and has ahead");
    let rest = Rect::from_min_max(rest.min + vec2(0.0, 0.5 * UNIT), rest.max);
    if v.cards.is_empty() {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rest), |ui| none(ui, "No session at work."));
    }
    scrolled(ui, rest, "sessions", |ui| {
        // (Each card in the shortest column: no gaps.)
        let (all, gap) = (ui.available_rect_before_wrap(), 1.3 * UNIT);
        let wide = (all.width() - 0.8 * UNIT - gap * (ACROSS - 1) as f32) / ACROSS as f32;
        let mut down = [all.top(); ACROSS];
        for (k, c) in v.cards.iter().enumerate() {
            let side = (0..ACROSS).min_by(|a, b| down[*a].total_cmp(&down[*b])).unwrap_or(0);
            let at = Rect::from_min_size(pos2(all.left() + side as f32 * (wide + gap), down[side]), vec2(wide, 0.0));
            down[side] += ui.scope_builder(egui::UiBuilder::new().max_rect(at).id_salt(k), |ui| card(ui, c, wide)).inner + gap;
        }
        ui.allocate_rect(Rect::from_min_max(all.min, pos2(all.right(), down.into_iter().fold(all.top(), f32::max))), Sense::hover());
    });
    let half = if v.log.is_empty() { right.height() } else { right.height() * 0.5 };
    let (quiet, wrote) = under(right, half / UNIT);
    let place = heading(ui, quiet, "Quiet");
    scrolled(ui, place, "quiet", |ui| {
        for q in &v.quiet {
            row(ui, q, Shape { when: 0.0, end: 6.4, rows: 1 }, false);
        }
    });
    if v.log.is_empty() {
        return;
    }
    let place = heading(ui, Rect::from_min_max(wrote.min + vec2(0.0, 1.2 * UNIT), wrote.max), "What they wrote");
    scrolled(ui, place, "log", |ui| {
        for l in &v.log {
            row(ui, l, Shape { when: 4.8, end: 0.0, rows: 2 }, false);
        }
    });
}

fn card(ui: &mut Ui, c: &Card, wide: f32) -> f32 {
    let behind = ui.painter().add(egui::Shape::Noop);
    let top = ui.max_rect().min;
    let (pad, room) = (1.1 * UNIT, wide - 2.2 * UNIT);
    let (edge, colour) = match c.doing {
        Doing::Turn | Doing::Line => (Stroke::new(if c.doing == Doing::Turn { 2.0 } else { 1.0 }, look::AMBER), look::AMBER),
        Doing::Work => (Stroke::new(1.0, look::LINE), look::CYAN),
        Doing::Quiet => (Stroke::new(1.0, look::faded(look::LINE, 0.35)), look::SECOND),
    };
    let p = ui.painter();
    let mut y = top.y + 0.9 * UNIT;
    p.text(pos2(top.x + pad, y), Align2::LEFT_TOP, &c.tag, look::strong(0.95), colour);
    if c.of > 0 {
        p.text(pos2(top.x + wide - pad, y), Align2::RIGHT_TOP, format!("{} of {}", c.done, c.of), look::strong(0.95), look::WHITE);
    }
    y += 1.6 * UNIT;
    y += say(p, pos2(top.x + pad, y), laid(p, &c.title, look::strong(1.15), look::WHITE, room, 2)) + 0.6 * UNIT;
    if c.of > 0 {
        bar(p, Rect::from_min_size(pos2(top.x + pad, y), vec2(room, 0.45 * UNIT)), lit(c.done as f32 / c.of as f32), look::GREEN);
        y += 1.2 * UNIT;
    }
    let list = Rect::from_min_size(pos2(top.x + pad, y), vec2(room, 0.0));
    let inside = ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
        ui.spacing_mut().item_spacing.y = 0.2 * UNIT;
        for s in &c.now {
            step(ui, room, s, At::Now, 2, 1.02);
        }
        for s in &c.ahead {
            step(ui, room, s, At::Ahead, 2, 0.98);
        }
    });
    let bottom = inside.response.rect.bottom().max(y) + 0.8 * UNIT;
    let r = Rect::from_min_max(top, pos2(top.x + wide, bottom));
    let fill = look::faded(look::GLASS[1], if c.doing == Doing::Quiet { 0.35 } else { 0.75 });
    ui.painter().set(behind, egui::epaint::RectShape::new(r, 0.0, fill, edge, StrokeKind::Inside));
    if !c.report.is_empty() {
        ui.interact(r, ui.scope_id().with("report"), Sense::hover()).on_hover_ui(|ui| tip(ui, &c.report));
    }
    r.height()
}
