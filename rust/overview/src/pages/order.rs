//! The sessions in the owner's order (2026-12-30: "Build all three", of ways to make half the plan last), dragged as the turns in line are: who goes on when the plan has not enough for all.
use egui::{Align2, Color32, CursorIcon, Rect, Response, Sense, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::{Asked, Shown, line};
use crate::parts::{laid, say, tip};
use crate::view::View;
use crate::view::order::{Place, Stands};
use crate::view::sessions::One;

/// The room of the numbers before the rows, units.
pub(super) const ROOM: f32 = 2.6;

/// The places, each with its session; those without one left out.
pub(super) fn places(v: &View) -> Vec<(&Place, &One)> {
    let all = v.week.as_ref().map_or(&[][..], |w| &w.order);
    all.iter().filter_map(|p| Some((p, v.sessions.iter().find(|s| s.id == p.id)?))).collect()
}
/// Whether the order counts now: the plan has not enough for all.
pub(super) fn counts(v: &View) -> bool {
    v.week.as_ref().and_then(|w| w.pace.as_ref()).is_some_and(|p| p.waits.is_some())
}
/// How many of those with something to do go on, and how many wait, in words.
pub(super) fn words(v: &View) -> String {
    let all = places(v);
    let of = |waits: bool| all.iter().filter(|(p, _)| p.live && (p.stands == Stands::Waits) == waits).count();
    let (on, wait) = (of(false), of(true));
    let s = |n: usize| if n == 1 { "s" } else { "" };
    if counts(v) { format!("At work: {on} go{} on, {wait} wait{}", if on == 1 { "es" } else { "" }, s(wait)) } else { "The plan has room for all now".into() }
}

/// Its number, beside its row `r`; what it means, pointed at: lit, where it has something to do. The two that always go on have none.
pub(super) fn number(ui: &mut Ui, r: Rect, n: usize, at: &Place, count: bool) {
    let place = Rect::from_min_size(r.min, vec2(ROOM * UNIT, r.height()));
    let (words, colour, says): (String, Color32, &str) = match at.stands {
        Stands::Always => ("\u{2013}".into(), look::SECOND, "Always goes on: the others' work passes through it."),
        _ if !count => (n.to_string(), look::TEXT, "Its place in your order. The plan has room for all now."),
        Stands::Goes if at.live => (n.to_string(), look::GREEN, "Goes on."),
        Stands::Waits if at.live => (n.to_string(), look::AMBER, "Ends what it has in hand, then waits until the plan has room for it. What you ask of it is done."),
        _ => (n.to_string(), look::SECOND, "At rest: it takes nothing of the plan."),
    };
    ui.painter().text(place.center(), Align2::CENTER_CENTER, words, look::strong(1.1), colour);
    ui.interact(place, ui.scope_id().with(("nth", r.min.y as i32)), Sense::hover()).on_hover_ui(|ui| tip(ui, says));
}
/// The row that was drawn, held as well as clicked: a hold of its own laid over it would take its clicks.
pub(super) fn hold(row: &Response) -> Response {
    let held = row.interact(Sense::click_and_drag());
    if held.dragged() { held.on_hover_and_drag_cursor(CursorIcon::Grabbing) } else { held }
}
/// One held by the mouse: a line says where it would go, and it goes there once let go. `rows`, all of them, the two that have no place first.
pub(super) fn carried(ui: &Ui, all: &[(&Place, &One)], rows: &[Rect], from: usize, seen: &Response, shown: &mut Shown) {
    let Some(at) = seen.interact_pointer_pos().or(ui.ctx().pointer_latest_pos()) else { return };
    let first = all.iter().take_while(|a| a.0.stands == Stands::Always).count();
    let to = rows.iter().enumerate().filter(|(k, r)| *k != from && r.center().y < at.y).count().max(first);
    if seen.drag_stopped() {
        if to != from {
            shown.asked.push(Asked::Rank(moved(&all[first..].iter().map(|a| a.0.id.clone()).collect::<Vec<_>>(), from - first, to - first)));
        }
        return;
    }
    let (p, r) = line::lifted(ui, rows, (from, to), at.y, 2.4);
    let words = laid(&p, &all[from].1.title, look::strong(1.0), look::WHITE, r.width() - 2.0 * UNIT, 1);
    say(&p, pos2(r.left() + UNIT, r.center().y - words.size().y / 2.0), words);
}
fn moved(all: &[String], from: usize, to: usize) -> Vec<String> {
    let mut all = all.to_vec();
    let me = all.remove(from);
    all.insert(to, me);
    all
}

#[cfg(test)]
mod tests {
    #[test]
    fn one_let_go_elsewhere_moves_the_others_by_one() {
        let of = |from, to| super::moved(&["a", "b", "c", "d"].map(String::from), from, to).concat();
        assert_eq!([of(0, 2), of(3, 0), of(1, 1)], ["bcad", "dabc", "abcd"]);
    }
}
