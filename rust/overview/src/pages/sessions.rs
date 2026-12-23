//! Every session: those at work and those stopped with steps left, each with all it has ahead; and the quiet ones, with what they last reported.
//! A card stays where it is for as long as the page is shown, whatever its session does (the owner, 2026-12-23: "I often am reading one card just for
//! it to move away from my view"): they are laid out anew, those at work first, each time the page is opened.
use egui::{Align2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use crate::parts::{Shape, columns, heading, laid, none, row, say, scrolled, step, steps, tip, under};
use crate::read::record::At;
use crate::view::{Card, Doing, View};

/// Side by side.
const ACROSS: usize = 3;

/// The cards as they were laid out: how wide, and each one's place.
#[derive(Clone, Debug, Default)]
pub struct Laid {
    wide: f32,
    pub cards: Vec<Kept>,
}
#[derive(Clone, Debug)]
pub struct Kept {
    /// As it is now; as it last was, quiet, once its session is among the cards no more.
    pub card: Card,
    pub side: usize,
    /// The highest it has been: with fewer steps left it keeps its room.
    pub high: f32,
}
impl Laid {
    /// The cards of now in the places they have. A new one has none yet: they are given back, to go under the shortest column.
    fn take<'a>(&mut self, v: &'a View) -> impl Iterator<Item = &'a Card> + use<'a> {
        for k in &mut self.cards {
            match v.cards.iter().find(|c| c.id == k.card.id) {
                Some(c) => k.card = c.clone(),
                None => {
                    let end = v.quiet.iter().find(|q| q.who == k.card.title).map_or(String::new(), |q| format!(" {}", q.end));
                    k.card = Card {
                        doing: Doing::Quiet,
                        tag: format!("Stopped{end}"),
                        done: 0,
                        of: 0,
                        now: Vec::new(),
                        ahead: Vec::new(),
                        turn: String::new(),
                        ..k.card.clone()
                    };
                }
            }
        }
        let has: Vec<String> = self.cards.iter().map(|k| k.card.id.clone()).collect();
        v.cards.iter().filter(move |c| !has.contains(&c.id))
    }
}

pub fn draw(ui: &mut Ui, r: Rect, v: &View, laid: &mut Laid) {
    let [left, right] = columns(r, [80.0, 28.0], 3.4);
    let rest = heading(ui, left, "What each does, and has ahead");
    let rest = Rect::from_min_max(rest.min + vec2(0.0, 0.5 * UNIT), rest.max);
    let new = laid.take(v);
    if v.cards.is_empty() && laid.cards.is_empty() {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rest), |ui| none(ui, "No session at work."));
    }
    scrolled(ui, rest, "sessions", |ui| {
        let (all, gap) = (ui.available_rect_before_wrap(), 1.3 * UNIT);
        let wide = (all.width() - 0.8 * UNIT - gap * (ACROSS - 1) as f32) / ACROSS as f32;
        let mut down = [all.top(); ACROSS];
        // (Other widths, other heights: those of before say nothing.)
        if laid.wide != wide {
            laid.wide = wide;
            laid.cards.iter_mut().for_each(|k| k.high = 0.0);
        }
        let mut put = |ui: &mut Ui, k: &mut Kept| {
            let at = Rect::from_min_size(pos2(all.left() + k.side as f32 * (wide + gap), down[k.side]), vec2(wide, 0.0));
            k.high = ui.scope_builder(egui::UiBuilder::new().max_rect(at).id_salt(&k.card.id), |ui| card(ui, &k.card, wide, k.high)).inner;
            down[k.side] += k.high + gap;
            down
        };
        let mut now = [all.top(); ACROSS];
        for k in &mut laid.cards {
            now = put(ui, k);
        }
        for c in new {
            let side = (0..ACROSS).min_by(|a, b| now[*a].total_cmp(&now[*b])).unwrap_or(0);
            let mut k = Kept { card: c.clone(), side, high: 0.0 };
            now = put(ui, &mut k);
            laid.cards.push(k);
        }
        ui.allocate_rect(Rect::from_min_max(all.min, pos2(all.right(), down.into_iter().fold(all.top(), f32::max))), Sense::hover());
    });
    let half = if v.log.is_empty() { right.height() } else { right.height() * 0.5 };
    let (quiet, wrote) = under(right, half / UNIT);
    let place = heading(ui, quiet, "Quiet");
    scrolled(ui, place, "quiet", |ui| {
        for q in &v.quiet {
            row(ui, q, Shape { when: 0.0, end: 6.4, rows: 1, pad: 0.0 }, false);
        }
    });
    if v.log.is_empty() {
        return;
    }
    let place = heading(ui, Rect::from_min_max(wrote.min + vec2(0.0, 1.2 * UNIT), wrote.max), "What they wrote");
    scrolled(ui, place, "log", |ui| {
        for l in &v.log {
            row(ui, l, Shape { when: 4.8, end: 0.0, rows: 2, pad: 0.0 }, false);
        }
    });
}

/// A card, `least` high at least; how high it is.
fn card(ui: &mut Ui, c: &Card, wide: f32, least: f32) -> f32 {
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
        steps(p, Rect::from_min_size(pos2(top.x + pad, y), vec2(room, 0.45 * UNIT)), c.done, c.of);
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
    let bottom = (inside.response.rect.bottom().max(y) + 0.8 * UNIT).max(top.y + least);
    let r = Rect::from_min_max(top, pos2(top.x + wide, bottom));
    let fill = look::faded(look::GLASS[1], if c.doing == Doing::Quiet { 0.35 } else { 0.75 });
    ui.painter().set(behind, egui::epaint::RectShape::new(r, 0.0, fill, edge, StrokeKind::Inside));
    if !c.report.is_empty() {
        ui.interact(r, ui.scope_id().with("report"), Sense::hover()).on_hover_ui(|ui| tip(ui, &c.report));
    }
    r.height()
}
