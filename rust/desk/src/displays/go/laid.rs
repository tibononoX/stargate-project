//! WHERE TO GO, as it is laid (rust/docs/systems/the-jumpers-hud-displays.md; the mockup's `going` and `sight`): its rows, its icons, the row in hand seen in small, the line
//! from it to where it is on the glass; one's own marks on the land. What it holds and how it moves: `go.rs`.
use core::fmt::Write;

use sim::space::Which as Key;

use super::super::hand::{Hand, Kind, Look, P2, Say, mix, soft};
use super::super::heights::{HALF, Heights, Round, SIDE};
use super::super::sheet::{go_spine, pillar_x};
use super::super::small::{self, Ball, Gate, Laid, ROUND, Room, Small, V3, View, World, spun};
use super::super::{Told, come, deck::rows, said};
use super::{FILTER, about, options, sift};
use super::{IN, MARKS, Near, Of, PAGES, PITCH, Row, SHOWN, State, TOP, WIDE, far_side, icon, length};
use crate::displays::Icon;
use crate::hud_painter::{AMBER, Align, BLUE, CYAN, GOLD, PALE, WHITE, Words};
use crate::hud_places::distance;
use crate::hud_signs::Sign;
use crate::hud_space::time;

/// How long it takes to get there is said for no slower than this, m/s, and no longer than this, s.
const SLOW: f64 = 5.0;
const LONG: f64 = 6.0 * 3600.0;
/// A mark just made: how long its ring opens, s.
const MARKED_S: f64 = 1.4;
/// A mark's name, how wide and how high with a little room round it.
const NAMED: P2 = [62.0, 14.0];
/// The mockup's colours for a place in small.
const LAND: [V3; 2] = [[0.012, 0.13, 0.21], [0.95, 1.25, 1.3]];

/// Behind it: the list; its picture beside it, the list in hand and no screen telling of it.
pub fn behind(h: &mut Hand<'_>, s: &State, out: f64, hand: bool) {
    let v = said(out);
    let foot = (TOP + SHOWN as f64 * PITCH - 12.0).min(s.y(s.rows.len() as f64) - 12.0).max(TOP);
    h.pane([200.0, foot], &|y| [go_spine(y) + 14.0, far_side(y) + 20.0], v, 17.0);
    if hand && !s.rows.is_empty() && s.screen < 0.5 && s.places() {
        let y = s.y(s.lit);
        h.pane_box([far_side(y) + 48.0, y - 52.0, far_side(y) + 150.0, y + 70.0], 1.1 * v, 24.0);
    }
}

/// It, so far out and so formed, in hand or not.
pub fn go(h: &mut Hand<'_>, (small, heights): (&mut Small, &mut Heights), s: &mut State, (out, form, hand): (f64, f64, bool), t: &Told<'_>, n: &Near<'_>) -> Option<Row> {
    let (v, all) = (soft(out), said(out));
    if v <= 0.01 {
        return None;
    }
    if s.anew {
        s.make(n);
    }
    let many = s.rows.len();
    h.moved([-18.0 * (1.0 - v), 0.0], |h| {
        h.alpha(v, |h| {
            h.title([pillar_x(176.0) + 8.0, 176.0], Icon::Go, 1.0);
            icons(h, s);
            let end = (TOP + SHOWN as f64 * PITCH - 8.0).min(s.y(many as f64 - 1.0) + 14.0).max(TOP);
            const N: usize = 48;
            let foot = mix(190.0, end, v);
            let y = |k: usize| mix(182.0, foot, k as f64 / (N - 1) as f64);
            let points: [P2; N] = core::array::from_fn(|k| [go_spine(y(k)), y(k)]);
            h.line_by(&points, &Look::of(BLUE, 1.8).op(if hand { 1.0 } else { 0.6 }), &|k| ((end + 4.0 - y(k)) / 44.0).clamp(0.0, 1.0));
        });
        h.alpha(all * if hand { 1.0 } else { 0.72 }, |h| {
            if many > 0 {
                let y = s.y(s.lit);
                let near = |y: f64| [go_spine(y) + 2.0, y];
                let far = |y: f64| [go_spine(y) + WIDE + 12.0, y];
                h.band([near(y - 17.0), near(y + 17.0)], [far(y - 17.0), far(y + 17.0)], 1.0);
                for y in [y - 17.0, y + 17.0] {
                    const N: usize = 9;
                    let points: [P2; N] = core::array::from_fn(|k| [mix(near(y)[0], near(y)[0] + WIDE - 2.0, k as f64 / (N - 1) as f64), y]);
                    h.line_by(&points, &Look::of(CYAN, 1.0).glow(0.0), &|k| 0.75 * (1.0 - (k as f64 + 0.5) / (N - 1) as f64));
                }
            }
            // (Its key held on a mark: how soon it is taken off, along the row's foot.)
            if s.taken() > 0.0 {
                let y = s.y(s.lit) + 17.0;
                let x = go_spine(y) + 2.0;
                h.line(&[[x, y], [x + (WIDE - 2.0) * s.taken(), y]], &Look::of(AMBER, 2.2));
            }
            let first = s.top_at.floor().max(0.0) as usize;
            for i in first..(first + SHOWN + 1).min(many) {
                row(h, s, i, out, n);
            }
        });
    });
    let r = s.rows.get(s.lit.round().max(0.0) as usize).copied()?;
    // (A choice is nowhere: nothing of it to show in small, nor to lead to.)
    if !hand || r.of.nowhere() {
        return Some(r);
    }
    let y = s.y(s.lit);
    let x = far_side(y) + 92.0;
    let k = all * (1.0 - (s.lit - s.lit.round()).abs() * 2.4).clamp(0.0, 1.0);
    let there = ((TOP + SHOWN as f64 * PITCH - y) / 30.0).clamp(0.0, 1.0);
    // (Told of on its screen, it is seen in small there, and its line goes from its row.)
    let beside = s.screen < 0.5;
    if beside {
        h.alpha(k * there * (1.0 - 2.0 * s.screen), |h| sight(h, (small, heights), s, &r, ([x, y + 2.0], form), t, n));
    }
    h.alpha(k * soft(out * 1.6 - 0.6), |h| to_it(h, s, &r, [if beside { x + 58.0 } else { far_side(y) + 16.0 }, y + if beside { 2.0 } else { 0.0 }], t, n));
    Some(r)
}
/// The screen that tells of what is in hand, on the glass's other side, so far out (`about.rs`); itself in small on it.
pub fn details(h: &mut Hand<'_>, (small, heights): (&mut Small, &mut Heights), s: &mut State, r: &Row, (v, form, on): (f64, f64, Option<P2>), t: &Told<'_>, n: &Near<'_>) {
    if let Of::Option(k) = r.of {
        return about::option(h, r, (k, s.set[k]), v);
    }
    if let Of::Type(k) = r.of {
        return about::of_type(h, r, sift::ticked(s.off, k), v);
    }
    about::about(h, s, r, (v, on), n);
    if s.screen >= 0.5 {
        h.alpha(said(v), |h| sight(h, (small, heights), s, r, (about::picture(), form), t, n));
    }
}
fn icons(h: &mut Hand<'_>, s: &State) {
    for (k, (kind, name)) in PAGES.iter().enumerate() {
        // (Something left out of the list: its filter is lit, whatever page is on.)
        let ([x, y], on, sifted) = (icon(k), s.page == k, k == FILTER && s.off != 0);
        h.mark([x, y], *kind, if sifted { GOLD } else { Hand::told(on) }, 1.3, (if on || sifted { 1.0 } else { 0.6 }, 4.0));
        if on {
            h.line(&[[x - 8.0, 181.0], [x + 8.0, 181.0]], &Look::of(GOLD, 1.4).glow(3.0));
        }
        if s.tip == Some(k) {
            h.word([x, 151.0], name, &Say::of(11.0, PALE).to(Align::Middle));
        }
    }
}
/// How far to it and how long at the speed it goes, where that says something.
pub(super) fn far_to(r: &Row, n: &Near<'_>) -> (Words, Option<Words>) {
    let at = match r.of {
        Of::Body(id) => n.here.bodies.iter().find(|b| b.id == Some(id)).map_or(r.at, |b| b.at),
        _ => r.at,
    };
    let far = (length(n.here.from.way(at)) - r.radius).max(0.0);
    let mut w = Words::default();
    // (The world whose air one flies in: one is there, not so far from it.)
    if !n.here.space && matches!(r.of, Of::Body(id) if n.here.bodies.first().is_some_and(|b| b.id == Some(id))) {
        return (w, None);
    }
    distance(far, &mut w);
    let speed = n.here.going.map_or(0.0, length);
    let t = (speed > SLOW && far / speed < LONG).then(|| {
        let mut w = Words::default();
        time(far / speed, &mut w);
        w
    });
    (w, t)
}
/// So much of a fact as there is room for beside its distance: all of it, or its first parts, the most telling first; none if not one fits.
fn told_in<'a>(fact: &'a str, room: f64, wide: &dyn Fn(&str) -> f64) -> &'a str {
    let mut said = fact;
    while wide(said) > room {
        let Some((first, _)) = said.rsplit_once(" · ") else { return "" };
        said = first;
    }
    said
}
/// A row, faint toward an end of the list where there is more; large in hand.
fn row(h: &mut Hand<'_>, s: &State, i: usize, out: f64, n: &Near<'_>) {
    let (r, y, many) = (&s.rows[i], s.y(i as f64), s.rows.len() as f64);
    let last = TOP + (SHOWN as f64 - 0.45) * PITCH;
    let more = ((last - y) / if s.top_at < many - SHOWN as f64 - 0.02 { 44.0 } else { 6.0 }).clamp(0.0, 1.0);
    let less = ((y - TOP + 14.0) / if s.top_at > 0.02 { 40.0 } else { 6.0 }).clamp(0.0, 1.0);
    let there = more.min(less);
    if there <= 0.0 {
        return;
    }
    let by = (1.0 - (i as f64 - s.lit).abs()).clamp(0.0, 1.0);
    let (x, end, chosen) = (go_spine(y) + IN * steps(r) as f64, far_side(y), s.picked == Some(r.of));
    let c = come(out, (i as f64 - s.top_at).max(0.0), SHOWN);
    let gold = |c: [f32; 3]| if chosen { GOLD } else { c };
    let set = if let Of::Option(k) = r.of { Some((k, s.set[k])) } else { None };
    let ticked = if let Of::Type(k) = r.of { Some(sift::ticked(s.off, k)) } else { None };
    let (far, t) = match set {
        None if ticked.is_some() => (many_of(r), None),
        Some((k, now)) => (super::words(options::ALL[k].of[usize::from(now)]), None),
        None => far_to(r, n),
    };
    h.alpha(there * c * if ticked == Some(false) { mix(0.55, 0.85, by) } else { 1.0 }, |h| {
        h.moved([-14.0 * (1.0 - c), 0.0], |h| {
            under(h, s, i, x);
            let ink = gold(if by > 0.5 { WHITE } else { CYAN });
            match set {
                // (An option: a light; off, a wide faint ring, open however bright the HUD is.)
                Some((options::SHIP, _)) => h.sign([x, y], Sign::Ship, &Look::of(ink, 1.6).glow(3.0), mix(1.2, 1.45, by)),
                Some((k, 0)) if k != options::LIGHT => h.ring([x, y], 4.4 * mix(0.95, 1.2, by), &Look::of(ink, 1.1).op(0.6).glow(1.0), 0.0),
                Some(_) => h.ring([x, y], 3.4 * mix(0.95, 1.3, by), &Look::of(ink, 1.5).glow(4.0), 1.0),
                None if ticked.is_some() => h.tick([x, y], ticked == Some(true), ink, mix(0.95, 1.2, by), 1.0),
                None => h.mark([x, y], r.kind, ink, mix(0.95, 1.3, by), (1.0, 4.0)),
            }
            // (Its fact is told on its screen, with that out.)
            let told = if r.fact.as_str().is_empty() { 0.0 } else { 1.0 - s.screen };
            let up = 5.5 * by * told;
            // (One is on it: the jumper's own icon, in the place of how far.)
            if matches!(set, Some((options::SHIP, _))) {
                rows::leads(h, [end - 5.0, y], ink);
            } else if far.as_str().is_empty() && ticked.is_none() {
                h.icon([end - 9.0, y + 0.5], Icon::Ship, if by > 0.5 { WHITE } else { CYAN }, 0.55);
            }
            h.word([x + 24.0, y + 4.5 - up], r.name.as_str(), &Say::of(mix(12.5, 16.0, by), gold(WHITE)));
            if by < 1.0 {
                h.alpha(1.0 - by, |h| {
                    h.word([end, y + 4.5], far.as_str(), &Say::of(12.0, CYAN).to(Align::End));
                });
            }
            if by > 0.0 {
                h.alpha(by, |h| {
                    // (Its fact has the line under its name: alone there, or as much of it as there is room for beside the distance.)
                    let (big, small) = (Say::of(14.0, gold(WHITE)).to(Align::End), Say::of(11.0, CYAN).to(Align::End));
                    let mut room = end - x - 25.0;
                    match &t {
                        Some(t) => {
                            h.word([end, y - 1.0], t.as_str(), &big);
                            h.word([end, y + 13.0], far.as_str(), &small);
                            // (By its widest figures: as it nears, nothing comes and goes.)
                            let mut widest = Words::default();
                            far.as_str().chars().for_each(|c| _ = widest.write_char(if c.is_ascii_digit() { '0' } else { c }));
                            room -= h.wide(widest.as_str(), &small) + 8.0;
                        }
                        None => {
                            h.word([end, y + 4.5 - up], far.as_str(), &big);
                        }
                    }
                    let say = Say::of(11.0, PALE);
                    let fact = told_in(r.fact.as_str(), room, &|w| h.wide(w, &say));
                    h.word([x + 25.0, y + 13.0], fact, &say.op(told));
                });
            }
        });
    });
}

/// How many there are of a type; nothing said of all of them.
pub(super) fn many_of(r: &Row) -> Words {
    let mut w = Words::default();
    if r.wide > 0.0 {
        w.grouped(r.wide);
    }
    w
}

/// How many steps in a row stands: an option under another one more, or the list's slant hides that it is under it; a type one, its box off the list's spine.
fn steps(r: &Row) -> usize {
    r.deep + usize::from(matches!(r.of, Of::Type(_)) || r.deep > 0 && matches!(r.of, Of::Option(_)))
}

/// The line from a row to the one it is under, or to the one before it that is under the same.
fn under(h: &mut Hand<'_>, s: &State, i: usize, x: f64) {
    let (deep, y) = (s.rows[i].deep, s.y(i as f64));
    if deep == 0 {
        return;
    }
    let look = Look::of(BLUE, 1.0).op(0.6).glow(0.0);
    let steps = steps(&s.rows[i]);
    let column = |y: f64| go_spine(y) + IN * (steps - 1) as f64;
    let from = (0..i).rev().find(|k| s.rows[*k].deep <= deep).map_or(y, |k| s.y(k as f64) + if s.rows[k].deep < deep { 8.0 } else { 0.0 });
    // (Under a star, the list's own spine is its line.)
    if steps > 1 {
        let from = from.max(TOP - 14.0);
        h.line(&[[column(from), from], [column(y), y]], &look);
    }
    h.line(&[[column(y), y], [x - 8.0, y]], &look);
}

/// The gate as it is now, its chevrons locked and how long it stays open under it.
fn gate(h: &mut Hand<'_>, small: &mut Small, s: &State, ([x, y], form): (P2, f64), t: &Told<'_>) {
    let ([hx, hy], corner) = (t.head, [x - 90.0, y - 90.0]);
    let busy = s.dial.lit > 0 || s.dial.open;
    // (On its screen, from farther: clear of the words over it and under it.)
    let (from, under) = if s.screen < 0.5 { (13.0, 80.0) } else { (19.0, 60.0) };
    let view = View::of(Room::Sight, [hx * 1.6, 1.2 - hy, from], [0.0, -0.35, 0.0], 0.68, 0.0);
    let turn = if busy { 0.32 + 0.06 * (t.now * 0.6).sin() } else { 0.5 * (t.now * 0.5).sin() };
    small.gate(&view, &Gate { locked: s.ages, open: s.open, ring: s.dial.ring }, (turn, form, t.now));
    small.lay(h, Room::Sight, corner);
    let mut w = Words::default();
    let colour = if s.dial.open {
        let _ = match s.dial.left {
            Some(l) => write!(w, "open · {}:{:02}", (l / 60.0) as u32, (l % 60.0) as u32),
            None => write!(w, "open"),
        };
        WHITE
    } else {
        let _ = write!(w, "{} of 7", s.dial.lit);
        GOLD
    };
    if busy {
        h.word([x, y + under], w.as_str(), &Say::of(12.5, colour).to(Align::Middle));
    }
}
/// What the row in hand is, seen in small: the gate as it is, a world with its own light on it, the land itself there.
pub(super) fn sight(h: &mut Hand<'_>, (small, heights): (&mut Small, &mut Heights), s: &mut State, r: &Row, ([x, y], form): (P2, f64), t: &Told<'_>, n: &Near<'_>) {
    let form = (form * 1.3 - 0.3).clamp(0.0, 1.0);
    let ([hx, hy], corner) = (t.head, [x - 90.0, y - 90.0]);
    match r.of {
        Of::Gate => gate(h, small, s, ([x, y], form), t),
        // (Nowhere: `go` and `details` ask for none.)
        Of::Option(_) | Of::Type(_) | Of::Spot => {}
        Of::Body(id) => {
            let Some(q) = s.known.get(id as usize) else { return };
            let way = |at: V3| n.here.glass.lens.turned(n.here.from.way(at));
            let body = n.here.bodies.iter().find(|b| b.id == Some(id)).map_or(r.at, |b| b.at);
            // (Lit from where its sun is, as the eye would see it from here.)
            let sun = n.here.bodies.iter().find(|b| b.key == Key::Sun).map_or([-0.55, 0.45, 0.7], |sun| {
                let (a, b) = (way(sun.at), way(body));
                // (A star is its own light: lit from the eye.)
                if q.ball == Ball::Star { [0.0, 0.0, 1.0] } else { [a[0] - b[0], a[1] - b[1], b[2] - a[2]] }
            });
            let radius = if q.kind == Kind::Moon { 36.0 } else { 45.0 };
            small.world(
                Room::Sight,
                &World {
                    ball: q.ball,
                    at: [90.0, 90.0],
                    r: radius,
                    turn: spun(t.now * 0.16, 0.0),
                    sun,
                    seed: 3.7 * f64::from(id) + 11.0,
                    lines: 0.5,
                    fade: [0.0; 3],
                    tallest: 1.0,
                    seas: q.ball == Ball::World,
                    formed: form,
                },
            );
            small.lay(h, Room::Sight, corner);
        }
        Of::Place(_) | Of::Mark(_) => {
            let l = length(r.at);
            let about = Round { which: n.which, way: r.at.map(|v| v / l), wide: r.wide };
            let land = heights.round(about);
            if s.seen != Some(about) {
                (s.seen, s.formed) = (Some(about), 0.0);
            }
            let Some(land) = land else {
                // (Not read yet: its own mark where it will be, and its line of light has not begun.)
                s.formed = 0.0;
                return h.mark([x, y], r.kind, WHITE, 2.4, (0.5, 4.0));
            };
            let form = form.min(s.formed);
            let a = t.now * 0.13 + hx * 0.4;
            let view = View::of(Room::Sight, [3.5 * a.sin(), 2.5 - hy * 0.6, 3.5 * a.cos()], [0.0, 0.16, 0.0], 0.60, 0.0);
            let tall = (land.high - land.low).max(100.0);
            let middle = 0.5 * (SIDE as f64 - 1.0);
            let laid = Laid {
                first: land.first,
                side: SIDE,
                from: [middle; 2],
                right: [HALF, 0.0],
                ahead: [0.0, -HALF],
                up: (2.4 / r.wide).min(0.72 / tall),
                base: land.low - 0.02 * tall,
                foot: 0.1,
                tall: 1.05 * tall,
                ..Laid::default()
            };
            small.land(
                &view,
                &small::Land {
                    mesh: ROUND,
                    laid,
                    cells: [0.0; 2],
                    ends: [-1e6, -2e6],
                    low: LAND[0],
                    high: LAND[1],
                    thick: 0.94,
                    strong: 1.0,
                    formed: form,
                    span: 1.0,
                    lift: soft(form * 1.2),
                },
            );
            small.lay(h, Room::Sight, corner);
        }
    }
}

/// From its picture to where it is on the glass: a line of dashes that run to it, its brackets. (Out of sight, only what is picked has an arrow: `Places::target`.)
fn to_it(h: &mut Hand<'_>, s: &State, r: &Row, from: P2, t: &Told<'_>, n: &Near<'_>) {
    let chosen = s.picked == Some(r.of);
    let colour = if chosen { GOLD } else { CYAN };
    let at = match r.of {
        Of::Body(id) => n.here.bodies.iter().find(|b| b.id == Some(id)).map_or(r.at, |b| b.at),
        _ => r.at,
    };
    let g = n.here.glass;
    let e = g.lens.turned(n.here.from.way(at));
    let seen = g.lens.on_window(e).filter(|w| g.clear_at(*w));
    let Some([tx, ty]) = seen.and_then(|w| h.point(w)) else { return };
    if tx >= from[0] + 20.0 {
        const N: usize = 49;
        let points: [P2; N] = core::array::from_fn(|k| {
            let t = k as f64 / (N - 1) as f64;
            [mix(from[0], tx, t), mix(from[1], ty, soft(t))]
        });
        // (Not over the middle of the glass, nor in the brackets.)
        let look = Look::of(colour, 1.3).op(0.75).glow(2.0).dashed([5.0, 6.0], t.now * 14.0);
        let clear = |p: P2| (p[0] - tx).hypot(p[1] - ty) >= 20.0 && (p[0] - 792.0).hypot(p[1] - 300.0) >= 40.0;
        let mut k = 0;
        while k < N {
            let long = points[k..].iter().take_while(|p| clear(**p)).count();
            if long > 1 {
                h.line(&points[k..k + long], &look);
            }
            k += long.max(1);
        }
    }
    h.brackets([tx, ty], 13.0, colour, 2.0);
}

/// Whether a mark's name is told: not where a nearer one's would be under it.
fn named(seen: &[Option<(P2, f64)>], k: usize) -> bool {
    let Some(([x, y], far)) = seen[k] else { return false };
    let over = |(j, s): (usize, &Option<(P2, f64)>)| j != k && s.is_some_and(|([a, b], f)| (f, j) < (far, k) && (a - x).abs() < NAMED[0] && (b - y).abs() < NAMED[1]);
    !seen.iter().enumerate().any(over)
}
/// What is come to is told so long, s.
const COME_S: f64 = 0.9;
/// One's own marks where they are on the land, and the brackets closing on what was just picked, opening from what was come to: the list out or not.
pub fn on_the_land(h: &mut Hand<'_>, s: &State, n: &Near<'_>) {
    let g = n.here.glass;
    let on = |h: &Hand<'_>, at: V3| n.here.from.seen(at).and_then(|e| g.lens.on_window(g.lens.turned(e))).filter(|w| g.clear_at(*w)).and_then(|w| h.s.point(w));
    // (Where each is seen, how far; what is picked before all of them.)
    let mut seen = [None; MARKS + 1];
    for (p, m) in seen.iter_mut().zip(&s.marks) {
        let far = if s.picked == Some(Of::Mark(m.id)) { 0.0 } else { length(n.here.from.way(m.at)) };
        *p = on(h, m.at).map(|p| (p, far));
    }
    // (The gate's own name before any mark's.)
    seen[MARKS] = n.here.gate.and_then(|g| on(h, g)).map(|p| (p, 0.0));
    for (k, m) in s.marks.iter().enumerate().take(MARKS) {
        let chosen = s.picked == Some(Of::Mark(m.id));
        if let Some(([x, y], _)) = seen[k] {
            h.mark([x, y], Kind::Mark, if chosen { GOLD } else { CYAN }, 0.95, (1.0, 4.0));
            if !chosen && named(&seen, k) {
                let name = &m.name;
                // (Over the sill's figures where they are beside it: on the sheet, right and left as it is laid.)
                let say = Say::of(12.0, WHITE);
                let (side, u, wide) = (h.s.side, h.p.unit, h.wide(name.as_str(), &say));
                let up = h.on([x, y]).map_or(0.0, |w| {
                    let from = if side > 0.0 { w[0] + 20.0 * u } else { w[0] - (20.0 + wide) * u };
                    g.raised([from, w[1] - 12.0 * u, from + wide * u, w[1]]) / u
                });
                h.word([x + 20.0, y - 3.0 - up], name.as_str(), &say);
            }
        }
    }
    // (The last one made: a ring that opens from it.)
    if s.marked < MARKED_S
        && let Some(p) = s.marks.last().and_then(|m| on(h, m.at))
    {
        let k = s.marked / MARKED_S;
        h.ring(p, 6.0 + 46.0 * soft(1.4 * k), &Look::of(GOLD, 1.6).op(1.0 - soft(1.3 * k)), 0.0);
    }
    if s.since < 0.35
        && let Some((at, ..)) = s.target(n)
        && let Some(p) = on(h, at)
    {
        h.brackets(p, mix(34.0, 14.0, soft(s.since / 0.35)), GOLD, 2.0);
    }
    // (What was come to: they open from it as it is let go.)
    if s.since < COME_S
        && let Some(p) = s.came.and_then(|at| on(h, at))
    {
        let k = soft(s.since / COME_S);
        h.brackets(p, mix(14.0, 46.0, k), GOLD, 2.0 * (1.0 - k));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fact never runs into the distance beside it: its last part goes first; with no room for one, none of it is said.
    #[test]
    fn a_fact_is_cut_by_its_parts() {
        let wide = |w: &str| 6.0 * w.chars().count() as f64;
        let fact = "Earth-like air · 1.14 g";
        assert_eq!([200.0, 130.0, 84.0, 83.0].map(|room| told_in(fact, room, &wide)), [fact, "Earth-like air", "Earth-like air", ""]);
        assert_eq!(told_in("", 10.0, &wide), "");
    }
    /// Of marks seen one over another the nearest is named; one apart is, and one out of sight takes no name from another.
    #[test]
    fn names_of_marks_do_not_lie_on_one_another() {
        let seen = [Some(([800.0, 420.0], 13_000.0)), Some(([801.0, 431.0], 38_000.0)), Some(([860.0, 448.0], 3_700.0)), None, Some(([805.0, 425.0], 900.0))];
        assert_eq!([0, 1, 2, 3, 4].map(|k| named(&seen, k)), [false, false, true, false, true]);
        assert!(named(&[Some(([800.0, 420.0], 5.0)), Some(([800.0, 420.0], 5.0))], 0), "as far, the first");
    }
}
