//! The timeline, drawn: a line for each people, which leaves another's where it came out of it, meets the others at what they lived together, and stops where
//! they ended. Time goes down. An event is as far from the next as its words need, never to scale: where much time goes by, the lines are broken and it is said.
use egui::epaint::{CubicBezierShape, TextShape};
use egui::{Align, Color32, Rect, RichText, ScrollArea, Sense, Shape, Stroke, Ui, UiBuilder, pos2, vec2};

use super::all::Lore;
use super::{Goes, drawn};
use crate::look::{self, CYAN, LIME, LINE, SECOND, TEXT, UNIT, WHITE};

/// What it keeps: the people alone on it, pressed; the age and the event it is to go to with the next frame; the age it is at.
#[derive(Default)]
pub struct Kept {
    only: Option<usize>,
    jump: Option<usize>,
    now: usize,
}

/// What goes by between two dated events, as far as the dates are sure: nothing where it is little.
fn goes_by(years: f64) -> Option<&'static str> {
    let all = [
        (1e7, "Tens of millions of years"),
        (1e6, "Millions of years"),
        (1e5, "Hundreds of thousands of years"),
        (1e4, "Tens of thousands of years"),
        (2e3, "Thousands of years"),
        (900.0, "A thousand years"),
        (300.0, "Centuries"),
    ];
    all.into_iter().find(|a| years >= a.0).map(|a| a.1)
}
/// The pieces of a line from `a` down to `b`: whole, or broken where much time goes by.
fn pieces(a: f32, b: f32, gaps: &[[f32; 2]]) -> Vec<(f32, f32, bool)> {
    let (mut all, mut y) = (Vec::new(), a);
    for &[from, to] in gaps.iter().filter(|g| g[1] > a && g[0] < b) {
        all.extend([(y, y.max(from), false), (y.max(from), b.min(to), true)]);
        y = b.min(to);
    }
    all.push((y, b, false));
    all.retain(|p| p.1 > p.0);
    all
}

/// How wide the dates are, and a people's own way, units; where a line meets its event, down from that event's top.
const WHEN: f32 = 10.0;
const WAY: f32 = 2.5;
const AT: f32 = 0.75 * UNIT;

pub fn shown(ui: &mut Ui, l: &Lore, k: &mut Kept, slide: f32) -> Option<Goes> {
    let all = ui.available_rect_before_wrap();
    let first = all.left() + (WHEN + 1.0) * UNIT;
    let way = |i: usize| first + (i as f32 + 0.5) * WAY * UNIT;
    let words = first + (l.lines.len() as f32 * WAY + 1.5) * UNIT;
    heads(ui, l, k, (all, words), &way);
    ui.multiply_opacity(slide.max(0.2));
    let mut to = None;
    look::list(ui, ScrollArea::vertical().id_salt("timeline").auto_shrink([false, false]), |ui| {
        let under = ui.painter().add(Shape::Noop);
        let right = ui.max_rect().right().min(words + 52.0 * UNIT);
        let (mut at, mut gaps) = (Vec::with_capacity(l.times.len()), Vec::new());
        let (mut last, mut age, mut now) = (None, None, 0);
        let clip = ui.clip_rect();
        for (i, t) in l.times.iter().enumerate() {
            if let Some(gone) = last.zip(t.ago).and_then(|(a, b): (f64, f64)| goes_by(a - b)) {
                let y = ui.cursor().top();
                let (r, _) = ui.allocate_exact_size(vec2(1.0, 3.2 * UNIT), Sense::hover());
                ui.painter().text(pos2(words, r.center().y), egui::Align2::LEFT_CENTER, gone, look::read(0.95), SECOND);
                gaps.push([y, r.bottom()]);
            }
            last = t.ago.or(last);
            if age != Some(t.age) {
                age = Some(t.age);
                ui.add_space(0.6 * UNIT);
                let top = ui.cursor().min;
                ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_size(pos2(words, top.y), vec2(right - words, 1.4 * UNIT))), |ui| {
                    look::heading(ui, &l.ages[t.age.min(l.ages.len() - 1)])
                });
                ui.add_space(0.8 * UNIT);
                if k.jump == Some(t.age) {
                    drawn::to_top(ui, Rect::from_min_size(top, vec2(1.0, clip.height())));
                    k.jump = None;
                }
            }
            let dim = k.only.is_some_and(|o| !t.on.contains(&o));
            let top = ui.cursor().top();
            at.push(top + AT);
            to = to.or(event(ui, l, i, ([all.left(), words, right], top), dim));
            ui.add_space(1.1 * UNIT);
            if top < clip.center().y {
                now = t.age;
            }
        }
        k.now = now;
        let end = ui.cursor().top();
        let hovered = ui.input(|i| i.pointer.hover_pos()).filter(|p| clip.contains(*p));
        let pointed = hovered.and_then(|p| at.iter().rposition(|y| p.y >= y - AT));
        let drawn = lines(l, (&at, &gaps, end), &way, (words, clip), (k.only, pointed));
        ui.painter().set(under, Shape::Vec(drawn));
    });
    to
}
/// Over it: each people by name, pressed alone; then the ages.
fn heads(ui: &mut Ui, l: &Lore, k: &mut Kept, (all, words): (Rect, f32), way: &dyn Fn(usize) -> f32) {
    let high = 6.2 * UNIT;
    let (r, _) = ui.allocate_exact_size(vec2(all.width(), high), Sense::hover());
    for (i, (name, colour)) in l.lines.iter().enumerate() {
        let foot = pos2(way(i), r.bottom() - 0.9 * UNIT);
        let place = Rect::from_min_max(pos2(foot.x - 0.5 * WAY * UNIT, r.top()), pos2(foot.x + 0.5 * WAY * UNIT, r.bottom()));
        let response = ui.interact(place, ui.scope_id().with(("people", i)), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        let lit = response.hovered() || response.has_focus() || k.only == Some(i);
        let dim = k.only.is_some_and(|o| o != i) && !lit;
        let c = if lit {
            WHITE
        } else if dim {
            look::faded(SECOND, 0.5)
        } else {
            TEXT
        };
        let g = ui.painter().layout_no_wrap(name.clone(), look::read(0.95), c);
        ui.painter().add(TextShape::new(foot + vec2(-0.55 * UNIT, -1.5 * UNIT), g, c).with_angle(-0.8));
        ui.painter().circle_filled(foot, 0.4 * UNIT, if dim { look::faded(*colour, 0.35) } else { *colour });
        if response.on_hover_text(format!("{name} alone")).clicked() {
            k.only = (k.only != Some(i)).then_some(i);
            // (To the age it begins in.)
            k.jump = k.only.and_then(|o| l.times.iter().find(|t| t.on.contains(&o))).map(|t| t.age);
        }
    }
    let ages = Rect::from_min_max(pos2(words, r.bottom() - 2.4 * UNIT), pos2(r.right(), r.bottom() - 0.4 * UNIT));
    ui.scope_builder(UiBuilder::new().max_rect(ages), |ui| {
        ui.horizontal(|ui| {
            for (i, age) in l.ages.iter().enumerate() {
                if look::button(ui, age, true, k.now == i).clicked() {
                    k.jump = Some(i);
                }
            }
        })
    });
    let y = r.bottom();
    ui.painter().line_segment([pos2(all.left(), y), pos2(all.right(), y)], Stroke::new(1.0, look::faded(LINE, 0.5)));
}
/// An event's date and its words.
fn event(ui: &mut Ui, l: &Lore, i: usize, ([left, words, right], top): ([f32; 3], f32), dim: bool) -> Option<Goes> {
    let t = &l.times[i];
    let seen = if dim { 0.3 } else { 1.0 };
    let mut job = egui::text::LayoutJob::simple(t.when.clone(), look::strong(0.95), look::faded(LIME, seen), WHEN * UNIT);
    job.halign = Align::RIGHT;
    let when = ui.painter().layout_job(job);
    let high = when.size().y;
    ui.painter().galley(pos2(left + WHEN * UNIT, top), when, LIME);
    let room = Rect::from_min_max(pos2(words, top), pos2(right, f32::INFINITY));
    let to = ui.scope_builder(UiBuilder::new().max_rect(room), |ui| {
        ui.multiply_opacity(seen);
        ui.spacing_mut().item_spacing.y = 0.2 * UNIT;
        ui.label(RichText::new(&t.title).font(look::strong(1.1)).color(WHITE));
        drawn::said(ui, l, &t.what, 1.0, TEXT)
    });
    let under = ui.cursor().top();
    ui.add_space((top + high - under).max(0.0));
    to.inner.map(Goes::Entry)
}

/// Every line with its events, from the places they were given: `at` each event's, `gaps` where much time goes by, `end` under the last.
fn lines(
    l: &Lore,
    (at, gaps, end): (&[f32], &[[f32; 2]], f32),
    way: &dyn Fn(usize) -> f32,
    (words, clip): (f32, Rect),
    (only, pointed): (Option<usize>, Option<usize>),
) -> Vec<Shape> {
    let mut out = Vec::new();
    let seen = |i: usize, c: Color32| if only.is_some_and(|o| o != i) { look::faded(c, 0.16) } else { c };
    const BEND: f32 = 2.4 * UNIT;
    for (i, (_, colour)) in l.lines.iter().enumerate() {
        let Some(first) = l.times.iter().position(|t| t.on.contains(&i)) else { continue };
        let last = l.times.iter().position(|t| t.ends.contains(&i));
        let (x, stroke) = (way(i), Stroke::new(3.0, seen(i, *colour)));
        let mut from = at[first];
        if let Some(old) = l.times[first].out.iter().find(|o| o.0 == i).map(|o| way(o.1)) {
            let bend = [pos2(old, from), pos2(old, from + 0.67 * BEND), pos2(x, from + 0.25 * BEND), pos2(x, from + BEND)];
            out.push(CubicBezierShape::from_points_stroke(bend, false, Color32::TRANSPARENT, stroke).into());
            from += BEND;
        }
        let to = last.map_or(end, |t| at[t]);
        for (a, b, broken) in pieces(from, to, gaps).into_iter().filter(|p| p.0 < clip.bottom() && p.1 > clip.top()) {
            let ends = [pos2(x, a), pos2(x, b)];
            if broken {
                out.extend(Shape::dotted_line(&ends, stroke.color, 0.55 * UNIT, 1.5));
            } else {
                out.push(Shape::line_segment(ends, stroke));
            }
        }
        if last.is_some() {
            let foot = to + 0.8 * UNIT;
            out.extend([Shape::line_segment([pos2(x, to), pos2(x, foot)], stroke), Shape::line_segment([pos2(x - 0.5 * UNIT, foot), pos2(x + 0.5 * UNIT, foot)], stroke)]);
        }
    }
    for (k, t) in l.times.iter().enumerate().filter(|(k, _)| (at[*k] - clip.center().y).abs() < 0.5 * clip.height() + UNIT) {
        let by = if only.is_some_and(|o| !t.on.contains(&o)) { 0.16 } else { 1.0 };
        let lit = pointed == Some(k);
        // (A line that comes out of another here has its own first point where it leaves it.)
        let mut on: Vec<usize> = t.on.iter().map(|i| t.out.iter().find(|o| o.0 == *i).map_or(*i, |o| o.1)).collect();
        on.sort_unstable();
        on.dedup();
        let (Some(a), Some(b)) = (on.first().map(|i| way(*i)), on.last().map(|i| way(*i))) else { continue };
        // (And to its words, a thread so thin that it is only followed when looked for.)
        out.push(Shape::line_segment(
            [pos2(b, at[k]), pos2(words - 0.5 * UNIT, at[k])],
            Stroke::new(1.0, look::faded(if lit { CYAN } else { LINE }, by * if lit { 0.9 } else { 0.2 })),
        ));
        if on.len() > 1 {
            out.push(Shape::line_segment([pos2(a, at[k]), pos2(b, at[k])], Stroke::new(2.0, look::faded(TEXT, by))));
        }
        for i in on {
            out.push(Shape::circle_filled(pos2(way(i), at[k]), if lit { 0.55 } else { 0.42 } * UNIT, look::faded(if lit { WHITE } else { l.lines[i].1 }, by)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_broken_where_much_time_goes_by_and_nowhere_else() {
        assert_eq!(pieces(0.0, 100.0, &[[20.0, 30.0], [90.0, 120.0]]), [(0.0, 20.0, false), (20.0, 30.0, true), (30.0, 90.0, false), (90.0, 100.0, true)]);
        assert_eq!(pieces(40.0, 50.0, &[[20.0, 30.0]]), [(40.0, 50.0, false)]);
        assert_eq!((goes_by(3e7), goes_by(1000.0), goes_by(50.0)), (Some("Tens of millions of years"), Some("A thousand years"), None));
    }
}
