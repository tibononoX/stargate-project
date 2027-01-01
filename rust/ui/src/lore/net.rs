//! The net map: every entry another one's words lead to, and every such link, drawn at once. Point at one and its own links light up; press it and the rest goes
//! dark; press a people or a subject and it stands alone. Its colour tells whose it is, its drawing what it is. Near, it shows more names; far, those most is
//! tied to alone. Where each stands was worked out beforehand (`lore/page/lay.js`).
use std::collections::HashSet;

use egui::{CursorIcon, Id, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};

use super::all::{Lore, Spot, words};
use super::{Goes, Side, drawn};
use crate::look::{self, CYAN, LIME, LINE, SECOND, TEXT, UNIT, WHITE};

/// What one looks at: its middle, and how many points a unit of the map is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    at: Pos2,
    by: f32,
}
/// Who stands alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Only {
    Race(usize),
    Volume(usize),
}
#[derive(Default)]
pub struct Kept {
    view: Option<View>,
    /// On its way there: from where, to where, since when, s.
    goes: Option<(View, View, f64)>,
    only: Option<Only>,
    /// The entry chosen when it was last drawn.
    chosen: Option<usize>,
    /// The place it was last drawn in.
    place: Vec2,
}
/// How long it takes to another view, s.
const GOES: f64 = 0.26;
/// How wide the card of the one chosen is, units.
const CARD: f32 = 21.0;

/// The view that holds these, in a place of this size, with so much room at its edges.
fn holds(of: impl Iterator<Item = Spot>, size: Vec2, edge: f32, most: f32) -> View {
    let all = of.fold(Rect::NOTHING, |r, s| r.union(Rect::from_center_size(s.at, Vec2::splat(2.0 * s.round))));
    if !all.is_positive() {
        return View { at: Pos2::ZERO, by: 1.0 };
    }
    let by = ((size.x - 2.0 * edge) / all.width()).min((size.y - 2.0 * edge) / all.height());
    View { at: all.center(), by: by.clamp(0.02, most) }
}
impl View {
    fn on(&self, sea: Rect, p: Pos2) -> Pos2 {
        sea.center() + (p - self.at) * self.by
    }
    /// So many times nearer, what is under `p` staying there.
    fn zoomed(&self, sea: Rect, by: f32, p: Pos2, least: f32) -> View {
        let to = (self.by * by).clamp(least, 5.0);
        View { at: self.at + (p - sea.center()) * (1.0 / self.by - 1.0 / to), by: to }
    }
    fn between(&self, to: &View, t: f32) -> View {
        let t = t * (2.0 - t);
        View { at: self.at.lerp(to.at, t), by: self.by * (to.by / self.by).powf(t) }
    }
}
impl Only {
    fn has(self, l: &Lore, i: usize) -> bool {
        match self {
            Only::Race(r) => l.entries[i].spot.is_some_and(|s| s.race == r),
            Only::Volume(v) => l.entries[i].volume == v,
        }
    }
}

/// `chosen`: the entry it is opened on; `still`: nothing is to move by itself. Gives where one goes.
pub fn shown(ui: &mut Ui, l: &Lore, k: &mut Kept, (chosen, still): (Option<usize>, bool)) -> Option<Goes> {
    let now = ui.input(|i| i.time);
    let mut to = None;
    let mut asks = None;
    ui.horizontal(|ui| {
        look::heading_in(ui, "Net map");
        let n = l.entries.iter().filter(|e| e.spot.is_some()).count();
        ui.label(RichText::new(format!("{n} entries, {} links", l.links.len())).font(look::read(0.95)).color(SECOND));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for (key, name, by) in [("whole", "The whole map", 0.0), ("farther", "Farther", 1.0 / 1.5), ("nearer", "Nearer", 1.5)] {
                if drawn::tool(ui, l, key, name, false).clicked() {
                    asks = Some(by);
                }
            }
        });
    });
    let picked = picks(ui, l, k.only);
    ui.add_space(0.3 * UNIT);
    let sea = ui.available_rect_before_wrap();
    let least = holds(l.entries.iter().filter_map(|e| e.spot), sea.size(), 34.0, 2.6).by * 0.7;
    let whole = holds(l.entries.iter().filter_map(|e| e.spot), sea.size(), 34.0, 2.6);
    let mut goes_to = None;
    if let Some(pick) = picked {
        k.only = (k.only != Some(pick)).then_some(pick);
        let own = |o: Only| holds((0..l.entries.len()).filter(|i| o.has(l, *i)).filter_map(|i| l.entries[i].spot), sea.size(), 60.0, 2.0);
        goes_to = Some(k.only.map_or(whole, own));
        if chosen.is_some() {
            to = Some(Goes::To(Side::Net, None));
        }
    }
    let opens = k.view.is_none() || k.place != sea.size();
    if opens || k.chosen != chosen {
        goes_to = match chosen {
            Some(i) => Some(around(l, i, sea.size())),
            None if opens => Some(whole),
            None => goes_to,
        };
        (k.chosen, k.place) = (chosen, sea.size());
    }
    let mut view = k.view.unwrap_or(whole);
    if let Some((from, next, since)) = k.goes {
        let t = ((now - since) / GOES) as f32;
        view = from.between(&next, t.clamp(0.0, 1.0));
        if t >= 1.0 {
            k.goes = None;
        }
    }
    match asks {
        Some(0.0) => goes_to = Some(whole),
        Some(by) => goes_to = Some(view.zoomed(sea, by, sea.center(), least)),
        None => {}
    }
    if let Some(next) = goes_to {
        if still || opens {
            (view, k.goes) = (next, None);
        } else {
            k.goes = Some((view, next, now));
        }
    }
    let went = the_sea(ui, l, k, (sea, &mut view, least), chosen);
    k.view = Some(view);
    to.or(went)
}
/// One and those it is tied to, beside its card.
fn around(l: &Lore, i: usize, size: Vec2) -> View {
    let room = vec2(size.x - CARD * UNIT, size.y);
    let own = std::iter::once(i).chain(l.entries[i].near.iter().copied()).filter_map(|o| l.entries[o].spot);
    let mut view = holds(own, room, 60.0, 1.8);
    view.at.x += CARD * UNIT / 2.0 / view.by;
    view
}
/// The peoples by their colours, then the subjects by their drawings: pressed, one stands alone.
fn picks(ui: &mut Ui, l: &Lore, now: Option<Only>) -> Option<Only> {
    let on_map = |is: &dyn Fn(usize) -> bool| (0..l.entries.len()).filter(|i| l.entries[*i].spot.is_some() && is(*i)).count();
    let mut to = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.2 * UNIT, 0.0);
        for (r, (name, colour)) in l.races.iter().enumerate() {
            let (only, n) = (Only::Race(r), on_map(&|i| Only::Race(r).has(l, i)));
            if n == 0 {
                continue;
            }
            let g = ui.painter().layout_no_wrap(name.clone(), look::read(0.95), TEXT);
            let (place, response) = ui.allocate_exact_size(vec2(g.size().x + 1.9 * UNIT, 1.7 * UNIT), Sense::click());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
            let lit = now == Some(only) || response.hovered() || response.has_focus();
            if now == Some(only) {
                ui.painter().rect_filled(place, 0.0, look::CHOSEN);
            }
            ui.painter().circle_filled(pos2(place.left() + 0.75 * UNIT, place.center().y), 0.35 * UNIT, *colour);
            ui.painter().text(pos2(place.left() + 1.4 * UNIT, place.center().y), egui::Align2::LEFT_CENTER, name, look::read(0.95), if lit { WHITE } else { TEXT });
            if response.on_hover_text(format!("{name}: {n}")).clicked() {
                to = Some(only);
            }
        }
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.2 * UNIT;
        for (v, volume) in l.volumes.iter().enumerate() {
            let (only, n) = (Only::Volume(v), on_map(&|i| l.entries[i].volume == v));
            if n > 0 && drawn::tool(ui, l, drawn::key(&volume.key), &format!("{}: {n}", volume.name), now == Some(only)).clicked() {
                to = Some(only);
            }
        }
    });
    to
}

/// The map itself, dragged and zoomed; then the card of the one chosen.
fn the_sea(ui: &mut Ui, l: &Lore, k: &mut Kept, (sea, view, least): (Rect, &mut View, f32), chosen: Option<usize>) -> Option<Goes> {
    let card = chosen.map(|_| Rect::from_min_size(pos2(sea.right() - CARD * UNIT, sea.top() + UNIT), vec2((CARD - 1.0) * UNIT, sea.height() - 2.0 * UNIT)));
    let mut to = None;
    ui.painter().rect_stroke(sea, 0.0, Stroke::new(1.0, look::faded(LINE, 0.4)), StrokeKind::Inside);
    ui.scope_builder(UiBuilder::new().max_rect(sea), |ui| {
        ui.set_clip_rect(sea.shrink(1.0).intersect(ui.clip_rect()));
        let back = ui.interact(sea, Id::NULL.with("net map"), Sense::click_and_drag());
        if back.dragged() && back.drag_delta() != Vec2::ZERO {
            view.at -= back.drag_delta() / view.by;
            k.goes = None;
        }
        let over = ui.ctx().pointer_latest_pos().filter(|p| sea.contains(*p) && !k.card(ui).is_some_and(|c| c.contains(*p)));
        let wheel = crate::map::wheel(ui);
        if let Some(p) = over.filter(|_| wheel != 0.0) {
            *view = view.zoomed(sea, 1.2f32.powf(wheel), p, least);
            k.goes = None;
        }
        if back.clicked() && chosen.is_some() {
            to = Some(Goes::To(Side::Net, None));
        }
        // (Each that is seen can be pointed at; the one chosen, pressed again, is read.)
        let mut lit = None;
        for (i, e) in l.entries.iter().enumerate() {
            let Some(s) = e.spot else { continue };
            let at = view.on(sea, s.at);
            let round = (s.round * view.by).max(1.6);
            if !sea.expand(round).contains(at) || (chosen.is_none() && k.only.is_some_and(|o| !o.has(l, i) && !e.near.iter().any(|n| o.has(l, *n)))) {
                continue;
            }
            let response = ui.interact(Rect::from_center_size(at, Vec2::splat(2.0 * round.max(4.0))), Id::NULL.with(("net", i)), Sense::click());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &e.name));
            if response.hovered() || response.has_focus() {
                lit = Some(i);
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if response.clicked() {
                to = Some(if chosen == Some(i) { Goes::Entry(i) } else { Goes::To(Side::Net, Some(i)) });
            }
        }
        paint(ui, l, (sea, *view), (lit, chosen, k.only));
    });
    if let (Some(i), Some(place)) = (chosen, card) {
        to = to.or(the_card(ui, l, i, place));
    }
    to
}
impl Kept {
    fn card(&self, ui: &Ui) -> Option<Rect> {
        self.chosen.and_then(|_| ui.data(|d| d.get_temp(Id::NULL.with("net card"))))
    }
}
/// Who the one chosen is, and the way to its page.
fn the_card(ui: &mut Ui, l: &Lore, i: usize, place: Rect) -> Option<Goes> {
    let e = &l.entries[i];
    let behind = ui.painter().add(Shape::Noop);
    let mut to = None;
    let held = ui.scope_builder(UiBuilder::new().max_rect(place.shrink(UNIT)), |ui| {
        ui.label(RichText::new(&e.name).font(look::titled(1.1)).color(WHITE));
        let n = e.near.len();
        let links = format!("{n} link{}", if n == 1 { "" } else { "s" });
        ui.label(RichText::new(if e.kind.is_empty() { links } else { format!("{} \u{b7} {links}", e.kind) }).font(look::read(0.95)).color(LIME));
        if let Some(f) = e.facts.first() {
            ui.label(RichText::new(words(f)).font(look::read(1.0)).color(TEXT));
        }
        ui.add_space(0.4 * UNIT);
        if look::button(ui, "Read it", false, false).clicked() {
            to = Some(Goes::Entry(i));
        }
    });
    let around = Rect::from_min_max(place.min, pos2(place.right(), held.response.rect.bottom() + UNIT));
    ui.painter().set(behind, Shape::Vec(look::framed(around, 1.0, 1.0)));
    // (What is under it is not the map's: a press there chooses nobody.)
    ui.interact(around, Id::NULL.with("net card behind"), Sense::hover());
    ui.data_mut(|d| d.insert_temp(Id::NULL.with("net card"), around));
    to
}

/// Drawn: `lit` the one pointed at, `chosen` the one pressed, `only` who stands alone.
fn paint(ui: &Ui, l: &Lore, (sea, view): (Rect, View), (pointed, chosen, only): (Option<usize>, Option<usize>, Option<Only>)) {
    let p = ui.painter();
    let lit = pointed.or(chosen);
    let ring: Option<HashSet<usize>> = lit.map(|i| std::iter::once(i).chain(l.entries[i].near.iter().copied()).collect());
    let has = |i: usize| only.is_some_and(|o| o.has(l, i));
    let shown = |i: usize| ring.as_ref().map_or(only.is_none() || has(i), |r| r.contains(&i));
    let spot = |i: usize| l.entries[i].spot.map(|s| (view.on(sea, s.at), (s.round * view.by).max(1.6), s));
    // The links: from afar a long one is fainter than a short one, or they hide all that lies under them. The bright ones last.
    let mut bright = Vec::new();
    for &(a, b) in &l.links {
        let (Some((from, _, s)), Some((to, _, t))) = (spot(a), spot(b)) else { continue };
        if !sea.intersects(Rect::from_two_pos(from, to)) {
            continue;
        }
        let is = lit.map_or(has(a) || has(b), |i| a == i || b == i);
        if is {
            bright.push([from, to]);
        } else {
            let by = if ring.is_some() || only.is_some() {
                0.06
            } else if (s.at - t.at).length() > 260.0 {
                0.11
            } else {
                0.35
            };
            p.line_segment([from, to], Stroke::new(1.0, look::faded(LINE, by)));
        }
    }
    let by = if ring.is_some() { 0.69 } else { 0.31 };
    bright.into_iter().for_each(|ends| drop(p.line_segment(ends, Stroke::new(1.4, look::faded(CYAN, by)))));
    let mut taken: Vec<Rect> = Vec::new();
    for (i, e) in l.entries.iter().enumerate() {
        let Some((at, round, s)) = spot(i).filter(|s| sea.expand(s.1).contains(s.0)) else { continue };
        let seen = if shown(i) {
            1.0
        } else if ring.is_none() && e.near.iter().any(|n| has(*n)) {
            0.45
        } else {
            0.13
        };
        let colour = look::faded(l.races[s.race].1, seen);
        if round < 6.5 {
            p.circle_filled(at, round, colour);
        } else {
            p.circle(at, round, look::faded(look::GLASS[0], seen), Stroke::NONE);
            p.circle(at, round, look::faded(colour, 0.25), Stroke::new(2.0, colour));
            drawn::icon(p, l, drawn::icon_of(l, i), at, (round * 1.15).min(30.0), Stroke::new(1.3, look::faded(TEXT, seen)));
            if shown(i) {
                taken.push(Rect::from_center_size(at, Vec2::splat(1.6 * round)));
            }
        }
        if lit == Some(i) || chosen == Some(i) {
            p.circle_stroke(at, round + 4.0, Stroke::new(2.0, WHITE));
        }
    }
    names(ui, l, (sea, view), (lit, only), &shown, taken);
}
/// The names, each where nothing is already; those of the one that is lit first, else those most is tied to, from afar those of some weight alone.
fn names(ui: &Ui, l: &Lore, (sea, view): (Rect, View), (lit, only): (Option<usize>, Option<Only>), shown: &dyn Fn(usize) -> bool, mut taken: Vec<Rect>) {
    let first: Vec<usize> = match lit {
        Some(i) => std::iter::once(i).chain(l.entries[i].near.iter().copied()).collect(),
        None => {
            let mut all: Vec<usize> = (0..l.entries.len()).filter(|i| l.entries[*i].spot.is_some() && shown(*i)).collect();
            all.sort_by_key(|i| std::cmp::Reverse(l.entries[*i].near.len()));
            all
        }
    };
    for i in first {
        let Some(s) = l.entries[i].spot else { continue };
        let (at, round) = (view.on(sea, s.at), (s.round * view.by).max(1.6));
        if !sea.contains(at) || (lit.is_none() && only.is_none() && round < 5.2) {
            continue;
        }
        let high = if lit == Some(i) { 1.1 } else { (0.66 + s.round * 0.0175).clamp(0.8, 1.06) };
        let colour = if lit == Some(i) { WHITE } else { TEXT };
        let g = drawn::cut(ui.painter(), &l.entries[i].name, if lit == Some(i) { look::strong(high) } else { look::read(high) }, colour, 13.0 * UNIT);
        let (w, h) = (g.size().x, g.size().y);
        // (Under it; else over it, or beside it.)
        let places =
            [vec2(-w / 2.0, round), vec2(-w / 2.0, -round - h), vec2(round + 4.0, -h / 2.0), vec2(-round - w - 4.0, -h / 2.0)].map(|by| Rect::from_min_size(at + by, vec2(w, h)));
        let free = places.iter().find(|r| !taken.iter().any(|t| t.intersects(**r)));
        let Some(r) = free.or((lit == Some(i)).then_some(&places[0])).copied() else { continue };
        taken.push(r);
        crate::pointed::edged_in(ui.painter(), r.min, g, colour);
    }
}
/// (For the click's sound: whether a press there did anything.)
pub fn is_empty(id: Id) -> bool {
    id == Id::NULL.with("net map")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_under_the_pointer_stays_there_as_one_comes_nearer() {
        let sea = Rect::from_min_size(pos2(100.0, 50.0), vec2(800.0, 500.0));
        let view = View { at: pos2(30.0, -20.0), by: 0.5 };
        let p = pos2(700.0, 100.0);
        let place = |v: &View| v.at + (p - sea.center()) / v.by;
        let near = view.zoomed(sea, 2.0, p, 0.1);
        assert!((place(&view) - place(&near)).length() < 1e-3 && near.by == 1.0);
        assert_eq!(view.zoomed(sea, 0.01, p, 0.2).by, 0.2);
    }
    #[test]
    fn the_whole_map_is_held_and_none_stands_on_another() {
        let l = Lore::ours();
        let all: Vec<Spot> = l.entries.iter().filter_map(|e| e.spot).collect();
        let sea = Rect::from_min_size(Pos2::ZERO, vec2(1100.0, 640.0));
        let v = holds(all.iter().copied(), sea.size(), 34.0, 2.6);
        assert!(all.iter().all(|s| sea.contains(v.on(sea, s.at))));
        let over = all.iter().enumerate().flat_map(|(i, a)| all[..i].iter().map(move |b| (a.at - b.at).length() - a.round - b.round)).fold(f32::MAX, f32::min);
        assert!(over > 8.0, "{over}");
    }
}
