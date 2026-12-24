//! The notices over every page, under the pages' names: bright, beating as one comes, then still until it is put away. The page goes on under them.
use egui::{Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::{Asked, Shown, ticket};
use crate::parts::{laid, say, tip};
use crate::view::alerts::{Alert, came};

/// How high one is and how far apart, units; how many stand at once; how long it beats, s, and how often a picture is made for it.
const HIGH: f32 = 3.9;
const APART: f32 = 0.5;
const MOST: usize = 2;
const BEATS: f64 = 9.0;
const PICTURE: u64 = 40;

/// Draws them at the top of `r`; what is left of it for the page.
pub fn draw(ui: &mut Ui, r: Rect, all: &[Alert], shown: &mut Shown) -> Rect {
    let now = ui.input(|i| i.time);
    if came(&shown.rang.0, all) {
        shown.rang.1 = now;
    }
    if shown.rang.0 != all {
        shown.rang.0 = all.to_vec();
    }
    let since = now - shown.rang.1;
    // (From full to three quarters and back, once and a half a second: no flash.)
    let lit = if since < BEATS { 0.86 + 0.14 * (since * std::f64::consts::TAU / 1.5).cos() } else { 1.0 };
    let mut top = r.top();
    for (k, a) in all.iter().take(MOST).enumerate() {
        let more = if k + 1 == MOST { all.len().saturating_sub(MOST) } else { 0 };
        one(ui, Rect::from_min_size(pos2(r.left(), top), vec2(r.width(), HIGH * UNIT)), a, more, lit as f32, shown);
        top += (HIGH + APART) * UNIT;
    }
    if since < BEATS && all.iter().any(|a| !a.late) {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(PICTURE));
    }
    Rect::from_min_max(pos2(r.left(), if all.is_empty() { top } else { top + 0.4 * UNIT }), r.max)
}

fn one(ui: &mut Ui, r: Rect, a: &Alert, more: usize, lit: f32, shown: &mut Shown) {
    let p = ui.painter();
    let (ground, ink, faint) = if a.late { (look::faded(look::AMBER, 0.14), look::TEXT, look::SECOND) } else { (look::faded(look::AMBER, lit), look::ON_CYAN, look::ON_CYAN) };
    p.rect_filled(r, 0.0, look::DEEP);
    p.rect_filled(r, 0.0, ground);
    bell(ui, pos2(r.left() + 2.2 * UNIT, r.center().y), ink);
    let cross = Rect::from_center_size(pos2(r.right() - 1.8 * UNIT, r.center().y), vec2(2.4, 2.4) * UNIT);
    let shut = ui.interact(cross, ui.scope_id().with((&a.id, "shut")), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if shut.hovered() {
        ui.painter().rect_filled(cross, 0.0, look::faded(look::DEEP, 0.25));
    }
    ticket::cross(ui.painter(), cross.center(), ink);
    if shut.on_hover_text("Seen: take it away").clicked() {
        shown.asked.push(Asked::Settle(a.id.clone()));
    }
    let mut right = cross.left() - 0.8 * UNIT;
    if !a.open.is_empty() {
        let words = laid(ui.painter(), "Open", look::strong(1.1), look::WHITE, 8.0 * UNIT, 1);
        let place = Rect::from_min_max(pos2(right - words.size().x - 2.4 * UNIT, r.center().y - 1.1 * UNIT), pos2(right, r.center().y + 1.1 * UNIT));
        let seen = ui.interact(place, ui.scope_id().with((&a.id, "open")), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        ui.painter().rect_filled(place, 0.0, if seen.hovered() { look::LINE } else { look::DEEP });
        say(ui.painter(), place.center() - words.size() / 2.0, words);
        if seen.on_hover_ui(|ui| tip(ui, &a.open)).clicked() {
            shown.asked.push(Asked::Page(a.open.clone()));
        }
        right = place.left() - 1.2 * UNIT;
    }
    let p = ui.painter();
    let left = r.left() + 4.4 * UNIT;
    let under = if more > 0 { format!("{}. {more} more behind it", a.under) } else { a.under.clone() };
    let under = laid(p, &under, look::read(1.0), faint, (right - left) * 0.5, 1);
    let title = laid(p, &a.title, look::strong(1.35), ink, right - left - under.size().x - 1.5 * UNIT, 1);
    let first = pos2(left, if a.text.is_empty() { r.center().y - title.size().y / 2.0 } else { r.top() + 0.35 * UNIT });
    p.text(pos2(right, first.y + title.size().y / 2.0), Align2::RIGHT_CENTER, under.text(), look::read(1.0), faint);
    let low = first.y + say(p, first, title);
    if !a.text.is_empty() {
        say(p, pos2(left, low), laid(p, &a.text, look::read(1.08), ink, right - left, 1));
    }
}

/// A bell, bare, as the other icons.
fn bell(ui: &Ui, c: Pos2, ink: Color32) {
    let p = ui.painter();
    let at = |x: f32, y: f32| c + vec2(x, y) * UNIT;
    let side = |s: f32| [at(0.18 * s, -0.85), at(0.55 * s, -0.6), at(0.65 * s, -0.1), at(0.7 * s, 0.3), at(0.95 * s, 0.6)];
    let mut line: Vec<Pos2> = side(-1.0).into_iter().rev().collect();
    line.extend(side(1.0));
    p.add(Shape::closed_line(line, Stroke::new(1.8, ink)));
    p.circle_filled(at(0.0, 0.88), 0.2 * UNIT, ink);
    p.circle_filled(at(0.0, -1.0), 0.14 * UNIT, ink);
}
