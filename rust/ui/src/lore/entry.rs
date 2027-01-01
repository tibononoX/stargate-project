//! An entry of the encyclopedia, read: what it is, all that is told of it; at the right what it is tied to, drawn round it, and where it is told, every episode
//! of its shows a small square, those that speak of it lit.
use std::collections::HashSet;

use egui::{Align2, Color32, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};

use super::all::{Lore, Part};
use super::{Goes, Side, drawn};
use crate::look::{self, CYAN, LIME, LINE, SECOND, TEXT, UNIT, WHITE};

/// How wide what is at the right is, units.
const ASIDE: f32 = 25.0;

/// `world`: the map's own number for it, if it is a world of the address book. Gives where one goes from it.
pub fn shown(ui: &mut Ui, l: &Lore, i: usize, world: Option<u32>, slide: f32) -> Option<Goes> {
    let e = &l.entries[i];
    let mut to = None;
    ui.multiply_opacity(slide.max(0.2));
    look::list(ui, ScrollArea::vertical().id_salt(("entry", i)).auto_shrink([false, false]), |ui| {
        ui.label(RichText::new(&e.name).font(look::titled(1.7)).color(WHITE));
        ui.horizontal(|ui| {
            // (As high as the button, so that all stand on one line.)
            ui.set_min_height(1.9 * UNIT);
            let kind = if e.marks.is_empty() { e.kind.clone() } else { e.marks.join(", ") };
            if !kind.is_empty() {
                ui.label(RichText::new(kind).font(look::read(1.05)).color(LIME));
            }
            if !e.also.is_empty() {
                ui.label(RichText::new(format!("also {}", e.also.join(", "))).font(look::read(1.05)).color(SECOND));
            }
            if let Some(seed) = world
                && look::button(ui, "On the star map", true, false).clicked()
            {
                to = Some(Goes::Map(seed));
            }
        });
        if !e.same.is_empty() {
            to = to.or(drawn::others(ui, l, "See also", &e.same).map(Goes::Entry));
        }
        ui.add_space(0.8 * UNIT);
        let all = ui.available_rect_before_wrap();
        let aside = all.right() - ASIDE * UNIT;
        let tale = ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_max(all.min, pos2(aside - 2.0 * UNIT, all.bottom()))), |ui| tale(ui, l, i)).inner;
        let right = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(pos2(aside, all.top()), pos2(all.right() - 0.6 * UNIT, all.bottom()))));
        let (high, beside) = beside(right, l, i);
        // (The place of both is as high as the higher.)
        let under = ui.cursor().top();
        ui.allocate_space(vec2(1.0, (high - under).max(0.0) + UNIT));
        to = to.or(beside).or(tale.map(Goes::Entry));
    });
    to
}

/// All that is told of it, the first thing larger.
fn tale(ui: &mut Ui, l: &Lore, i: usize) -> Option<usize> {
    let e = &l.entries[i];
    let mut to = None;
    ui.spacing_mut().item_spacing.y = 0.3 * UNIT;
    for (k, f) in e.facts.iter().enumerate() {
        if k == 0 {
            to = drawn::said(ui, l, f, 1.2, WHITE);
            ui.add_space(0.7 * UNIT);
        } else {
            to = to.or(fact(ui, l, f));
        }
    }
    for (name, facts) in &e.more {
        ui.add_space(0.8 * UNIT);
        look::heading(ui, name);
        ui.add_space(0.2 * UNIT);
        for f in facts {
            to = to.or(fact(ui, l, f));
        }
    }
    // (All it is tied to but the eight named round it at the right.)
    if e.near.len() > EIGHT {
        ui.add_space(0.8 * UNIT);
        look::heading(ui, "And with");
        ui.add_space(0.2 * UNIT);
        to = to.or(drawn::names(ui, l, e.near[EIGHT..].iter().copied()));
    }
    to
}
/// One of several, after a small square.
fn fact(ui: &mut Ui, l: &Lore, f: &super::all::Fact) -> Option<usize> {
    let left = ui.cursor().min;
    let room = Rect::from_min_max(pos2(left.x + 1.2 * UNIT, left.y), ui.max_rect().max);
    let side = 0.4 * UNIT;
    ui.painter().rect_filled(Rect::from_min_size(pos2(left.x, left.y + 0.5 * UNIT), Vec2::splat(side)), 0.0, LINE);
    let to = ui.scope_builder(UiBuilder::new().max_rect(room), |ui| drawn::said(ui, l, f, 1.05, TEXT)).inner;
    let y = ui.cursor().top();
    ui.painter().line_segment([pos2(left.x, y), pos2(ui.max_rect().right(), y)], Stroke::new(1.0, look::faded(LINE, 0.15)));
    ui.add_space(0.35 * UNIT);
    to
}

/// What is at the right. Gives how far down it goes too.
fn beside(mut ui: Ui, l: &Lore, i: usize) -> (f32, Option<Goes>) {
    let ui = &mut ui;
    let e = &l.entries[i];
    let mut to = None;
    if !e.near.is_empty() {
        ui.horizontal(|ui| {
            let of = if e.marks.is_empty() { "Tied to" } else { "Who and what is in it" };
            let wide = ui.available_width() - 2.6 * UNIT;
            ui.allocate_ui(vec2(wide, 1.9 * UNIT), |ui| look::heading(ui, &format!("{of} {}", e.near.len())));
            if e.spot.is_some() && drawn::tool(ui, l, "net", "On the net map", false).clicked() {
                to = Some(Goes::To(Side::Net, Some(i)));
            }
        });
        let pressed = if e.near.len() > 2 { web(ui, l, i) } else { drawn::names(ui, l, e.near.iter().copied()) };
        to = to.or(pressed.map(Goes::Entry));
        ui.add_space(UNIT);
    }
    to = to.or(told(ui, l, i).map(Goes::Entry));
    (ui.min_rect().bottom(), to)
}

/// The closest, drawn with their names nearest it.
const EIGHT: usize = 8;
/// Where they stand round it, a square of three by three.
const SPOTS: [[f32; 2]; EIGHT] = [[1.0, 0.0], [1.0, 2.0], [0.0, 1.0], [2.0, 1.0], [0.0, 0.0], [2.0, 2.0], [2.0, 0.0], [0.0, 2.0]];
/// The others, in frames round the eight, as many frames as they need: each one's place, and how far the last frame reaches.
fn frames(n: usize) -> (Vec<Vec2>, Vec2) {
    const APART: f32 = 25.0;
    let (mut all, mut half, mut reach) = (Vec::with_capacity(n), vec2(165.0, 135.0), vec2(151.0, 121.0));
    while all.len() < n {
        let round = 4.0 * (half.x + half.y);
        let here = (n - all.len()).min((round / APART) as usize);
        for k in 0..here {
            // (Begun in the middle of its top, so that a few are spread as evenly as many.)
            let mut d = (k as f32 + 0.5) * round / here as f32;
            let sides = [
                (half.x, vec2(0.0, -half.y), vec2(1.0, 0.0)),
                (2.0 * half.y, vec2(half.x, -half.y), vec2(0.0, 1.0)),
                (2.0 * half.x, half, vec2(-1.0, 0.0)),
                (2.0 * half.y, vec2(-half.x, half.y), vec2(0.0, -1.0)),
            ];
            let mut at = None;
            for (long, from, way) in sides {
                if d < long {
                    at = Some(from + way * d);
                    break;
                }
                d -= long;
            }
            all.push(at.unwrap_or(-half + vec2(d, 0.0)));
        }
        reach = half;
        half += Vec2::splat(27.0);
    }
    (all, reach + Vec2::splat(14.0))
}
/// What it is tied to, round it: the eight closest with their names, then every other one, smaller, its name said as it is pointed at.
fn web(ui: &mut Ui, l: &Lore, i: usize) -> Option<usize> {
    let near = &l.entries[i].near;
    let (here, rest) = near.split_at(near.len().min(EIGHT));
    let mut rest = rest.to_vec();
    // (Those of one volume side by side, so that their drawings make groups.)
    rest.sort_by_key(|o| l.entries[*o].volume);
    let (places, half) = frames(rest.len());
    let by = ui.available_width() / (2.0 * half.x);
    let (r, _) = ui.allocate_exact_size(half * 2.0 * by, Sense::hover());
    let middle = r.center() + vec2(0.0, -6.0 * by);
    let close = |k: usize| middle + vec2(SPOTS[k][0] - 1.0, SPOTS[k][1] - 1.0) * vec2(106.0, 92.0) * by;
    let far = |k: usize| r.center() + places[k] * by;
    for k in 0..rest.len() {
        ui.painter().line_segment([middle, far(k)], Stroke::new(1.0, look::faded(LINE, 0.25)));
    }
    for k in 0..here.len() {
        ui.painter().line_segment([middle, close(k)], Stroke::new(1.7, LINE));
    }
    let mut to = None;
    let mut node = |ui: &Ui, o: usize, at: Pos2, round: f32, named: bool| {
        let response = ui.interact(Rect::from_center_size(at, Vec2::splat(2.0 * round)), ui.scope_id().with(("tied", i, o)), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &l.entries[o].name));
        let lit = response.hovered() || response.has_focus();
        disc(ui, l, o, (at, round), lit);
        if named {
            let name = drawn::cut(ui.painter(), &l.entries[o].name, look::read(0.85), if lit { WHITE } else { TEXT }, 92.0 * by);
            crate::pointed::edged(ui.painter(), at + vec2(-name.size().x / 2.0, round + 0.1 * UNIT), name);
        }
        if drawn::peek(response, l, o).clicked() {
            to = Some(o);
        }
    };
    for (k, o) in rest.iter().enumerate() {
        node(ui, *o, far(k), 10.5 * by, false);
    }
    for (k, o) in here.iter().enumerate() {
        node(ui, *o, close(k), 18.0 * by, true);
    }
    ui.painter().circle(middle, 24.0 * by, look::DEEP, Stroke::new(2.0, CYAN));
    drawn::icon(ui.painter(), l, drawn::icon_of(l, i), middle, 29.0 * by, Stroke::new(1.6, CYAN));
    to
}
fn disc(ui: &Ui, l: &Lore, o: usize, (at, round): (Pos2, f32), lit: bool) {
    ui.painter().circle(at, round, if lit { look::DEEP } else { look::GLASS[0] }, Stroke::new(1.3, if lit { WHITE } else { LINE }));
    drawn::icon(ui.painter(), l, drawn::icon_of(l, o), at, round * 1.22, Stroke::new(1.2, if lit { WHITE } else { CYAN }));
}

const CELL: f32 = 0.82 * UNIT;
const NAMED: Color32 = look::CHOSEN;
/// Where it is told: an episode its own facts rest on, bright; one whose page names it, less so. Then those episodes by name.
fn told(ui: &mut Ui, l: &Lore, i: usize) -> Option<usize> {
    let e = &l.entries[i];
    let own: HashSet<&str> = e
        .told()
        .flatten()
        .flat_map(|p| if let Part::From(all) = p { all.iter().map(|m| m.0.as_str()).collect() } else { Vec::new() })
        .chain(e.marks.iter().map(String::as_str))
        .collect();
    let named: HashSet<&str> = e.by.iter().flat_map(|o| l.entries[*o].marks.iter().map(String::as_str)).collect();
    let lit = |m: &str| if own.contains(m) { Some(CYAN) } else { named.contains(m).then_some(NAMED) };
    let mut all: Vec<&str> = own.union(&named).copied().filter(|m| l.episodes.get(*m).is_some_and(|o| *o != i)).collect();
    if all.is_empty() {
        return None;
    }
    let mut to = None;
    look::heading(ui, "Where it is told");
    for (k, show) in l.shows.iter().enumerate() {
        // (The three films are SG-1's: the first before its first season, the two others after its last.)
        let filmed = |first: bool| if k == 0 { l.films(first).filter(|m| lit(m).is_some()).collect::<Vec<_>>() } else { Vec::new() };
        let (before, after) = (filmed(true), filmed(false));
        if before.is_empty() && after.is_empty() && !show.seasons.iter().any(|s| s.1.iter().any(|m| lit(m).is_some())) {
            continue;
        }
        ui.label(RichText::new(show.name).font(look::read(0.95)).color(SECOND));
        let mut season = |ui: &mut Ui, name: &str, marks: &[&str]| to = to.or(squares(ui, l, name, marks, &lit));
        if !before.is_empty() {
            season(ui, "Film", &before);
        }
        for (n, marks) in &show.seasons {
            season(ui, &n.to_string(), &marks.iter().map(String::as_str).collect::<Vec<_>>());
        }
        if !after.is_empty() {
            season(ui, "Film", &after);
        }
        ui.add_space(0.4 * UNIT);
    }
    ui.horizontal(|ui| {
        for (c, words) in [(CYAN, "a fact of this page"), (NAMED, "named there")] {
            let (r, _) = ui.allocate_exact_size(vec2(CELL, CELL), Sense::hover());
            ui.painter().rect_filled(r, 0.0, c);
            ui.label(RichText::new(words).font(look::read(0.85)).color(SECOND));
        }
    });
    ui.add_space(0.3 * UNIT);
    // (Show by show, in order.)
    let order = |m: &&str| {
        (["Film", "", "Ark", "Continuum", "Atl", "Uni"].iter().position(|p| *p == m.rsplit_once(' ').map_or(if m.contains('.') { "" } else { *m }, |p| p.0)), m.to_string())
    };
    all.sort_by_key(order);
    let mut once: Vec<usize> = Vec::new();
    all.iter().filter_map(|m| l.episodes.get(*m)).for_each(|o| {
        if !once.contains(o) {
            once.push(*o)
        }
    });
    to.or(drawn::names(ui, l, once.into_iter()))
}
/// A season's episodes, a small square each. Gives the entry of the one pressed.
fn squares(ui: &mut Ui, l: &Lore, name: &str, marks: &[&str], lit: &dyn Fn(&str) -> Option<Color32>) -> Option<usize> {
    const HEAD: f32 = 2.2 * UNIT;
    let step = CELL + 0.17 * UNIT;
    let (r, _) = ui.allocate_exact_size(vec2(HEAD + step * marks.len() as f32, CELL), Sense::hover());
    ui.painter().text(pos2(r.left() + HEAD - 0.5 * UNIT, r.center().y), Align2::RIGHT_CENTER, name, look::read(0.75), SECOND);
    let mut to = None;
    for (k, m) in marks.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(r.left() + HEAD + step * k as f32, r.top()), Vec2::splat(CELL));
        let (Some(c), Some(o)) = (lit(m), l.episodes.get(*m)) else {
            ui.painter().rect_filled(cell, 0.0, look::faded(LINE, 0.13));
            continue;
        };
        let response = ui.interact(cell, ui.scope_id().with(("told", *m)), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, format!("{m}, {}", l.entries[*o].name)));
        ui.painter().rect_filled(cell, 0.0, if response.hovered() || response.has_focus() { WHITE } else { c });
        if drawn::peek(response, l, *o).clicked() {
            to = Some(*o);
        }
    }
    to
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All it is tied to has its own place, however many they are, none over another.
    #[test]
    fn what_it_is_tied_to_stands_apart() {
        for n in [0, 1, 30, 200] {
            let (all, half) = frames(n);
            assert_eq!(all.len(), n);
            assert!(all.iter().all(|p| p.x.abs() <= half.x && p.y.abs() <= half.y), "{n}: {half:?}");
            assert!(all.iter().enumerate().all(|(i, a)| all[..i].iter().all(|b| (*a - *b).length() > 17.0)), "{n}");
        }
    }
}
