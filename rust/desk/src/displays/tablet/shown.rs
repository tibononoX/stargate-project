//! The plates of the HUD on a sheet of light (docs/teltak-plan/hud.md): over the console, one dark red body for its screens between two brown brackets; at its sides, each
//! screen in its own; and the ring its key brings, as the ship's hatch: four leaves, the one pushed towards going out.
use super::super::called::Called;
use super::super::hand::{Hand, Icon, Look, P2, Say, mix, soft};
use super::super::plates::{BLACK, BROWN, CREAM, GOLD, HELD, IVORY, RED, WINE, cut, inset, part};
use super::super::ring::Wrong;
use super::band::BAND;
use super::{Screen, Tablet};
use crate::hud_painter::Align;

/// The ring's middle; how far its leaves go, how far one pushed towards goes out, how far its knob goes.
const RING: P2 = [792.0, 330.0];
const LEAF: P2 = [40.0, 74.0];
const OUT: f64 = 13.0;
const KNOB: f64 = 40.0;

/// Its screens' plates; `hand`, whether one has the keys.
pub fn plates(h: &mut Hand<'_>, t: &Tablet, hand: &dyn Fn(Screen) -> bool) {
    let (mut sides, mut open, mut many) = ([f64::INFINITY, f64::NEG_INFINITY], 0.0f64, 0);
    for (_, [x0, y0, x1, y1], v) in t.there() {
        sides = [sides[0].min(x0), sides[1].max(x1)];
        open = open.max(v * (y1 - y0));
        many += 1;
    }
    if many == 0 {
        return;
    }
    let apart = soft(t.apart);
    let one = 1.0 - soft((3.0 * t.apart).clamp(0.0, 1.0));
    h.alpha(one, |h| body(h, sides, open));
    for (s, [x0, y0, x1, y1], v) in t.there() {
        // (They open from their middle; together, from their foot.)
        let mid = mix(y1, 0.5 * (y0 + y1), 0.5 + 0.5 * apart);
        let at = [x0, mix(mid, y0, v), x1, mix(mid, y1, v)];
        if t.apart > 0.34 {
            let own = v * soft((1.5 * t.apart - 0.5).clamp(0.0, 1.0));
            let round = inset(at, -12.0);
            h.wine(round, [16.0; 4], own);
            for (x, s) in [(round[0], 1.0), (round[2], -1.0)] {
                h.gilt(&[[x, round[1] + 26.0], [x + s * 7.0, round[1] + 30.0], [x + s * 7.0, round[3] - 30.0], [x, round[3] - 26.0]], own);
            }
        }
        h.plate(&cut(at, [7.0; 4]), &BLACK, v);
        let held = hand(s) && many > 1;
        h.round(&cut(at, [7.0; 4]), &Look::of(GOLD, if held { 2.0 } else { 1.0 }).op(v * if held { 0.9 } else { 0.45 }).glow(if held { 6.0 } else { 2.0 }));
    }
}
/// The one body they share, joined to the band, and its two brackets.
fn body(h: &mut Hand<'_>, [x0, x1]: P2, open: f64) {
    let y = BAND.y - 14.0 - open;
    let at = [x0 - 14.0, y - 12.0, x1 + 14.0, BAND.y - 3.0];
    h.wine(at, [14.0, 14.0, 0.0, 0.0], (open / 40.0).min(1.0));
    let tall = ((open - 50.0) / 40.0).clamp(0.0, 1.0);
    if tall <= 0.0 {
        return;
    }
    for (a, d) in [(at[0], -1.0), (at[2], 1.0)] {
        let end = if (a - BAND.x).abs() < BAND.half { BAND.y - 5.0 } else { BAND.y + 22.0 };
        let q = |x: f64, y: f64| [a + d * x, y];
        let inner = [q(5.0, y + 16.0), q(5.0, y + 0.36 * open), q(5.0, y + 0.42 * open), q(5.0, y + 0.62 * open), q(5.0, y + 0.68 * open), q(5.0, end)];
        let outer = [q(40.0, y + 6.0), q(40.0, y + 0.36 * open), q(31.0, y + 0.42 * open), q(31.0, y + 0.62 * open), q(40.0, y + 0.68 * open), q(40.0, end - 14.0)];
        h.plate_between(&inner, &outer, &BROWN, tall);
        let mut round = [[0.0; 2]; 12];
        for k in 0..6 {
            (round[k], round[11 - k]) = (outer[k], inner[k]);
        }
        h.round(&round, &Look::of(GOLD, 1.1).op(0.7 * tall).glow(2.0));
        for i in 0..5 {
            h.roof(q(18.0, y + 0.52 * open + (f64::from(i) - 2.0) * 9.0 + 3.0), [6.0, 5.0, 2.4], GOLD, 0.75 * tall);
        }
        // (Its corner in gold: along its top, and down its side.)
        h.gilt(&[[a, at[1] + 14.0], [a - d * 14.0, at[1]], [a - d * 44.0, at[1]], [a - d * 36.0, at[1] + 7.0], [a - d * 14.0, at[1] + 7.0]], tall);
        h.gilt(&[[a, at[1] + 14.0], [a - d * 7.0, at[1] + 16.0], [a - d * 7.0, at[1] + 46.0], [a, at[1] + 54.0]], tall);
    }
}

fn way(k: Option<Icon>) -> P2 {
    match k {
        Some(Icon::Go) => [-1.0, 0.0],
        Some(Icon::Ship) => [1.0, 0.0],
        Some(Icon::Under) => [0.0, 1.0],
        None => [0.0, -1.0],
    }
}
/// The ring.
pub fn ring(h: &mut Hand<'_>, c: &Called, wrong: &Wrong, ship: &str) {
    let r = &c.ring;
    if r.v <= 0.01 {
        return;
    }
    let ([x, y], v) = (RING, soft(r.v));
    let far = mix(LEAF[0], LEAF[1], v);
    h.alpha(v, |h| {
        for k in [Some(Icon::Go), Some(Icon::Ship), Some(Icon::Under), None] {
            let ([a, b], on) = (way(k), k.is_some() && r.way == k);
            let d = 6.0 + if on { OUT } else { 0.0 };
            // (So far out along its way, so far aside.)
            let q = |out: f64, aside: f64| [x + a * (d + out) - b * aside, y + b * (d + out) + a * aside];
            let leaf = [q(0.0, 0.0), q(far, -far), q(far + 14.0, -0.55 * far), q(far + 14.0, 0.55 * far), q(far, far)];
            h.plate(&leaf, if on { &HELD } else { &WINE }, if k.is_some() { 1.0 } else { 0.6 });
            h.round(&leaf, &Look::of(if on { IVORY } else { CREAM }, if on { 2.0 } else { 1.4 }).op(if k.is_some() { 0.95 } else { 0.35 }).glow(if on { 10.0 } else { 4.0 }));
            let Some(k) = k else { continue };
            let colour = if wrong.said[k as usize].is_some() {
                RED
            } else if on {
                IVORY
            } else if r.was[k as usize] {
                GOLD
            } else {
                CREAM
            };
            h.emblem(part(q(0.0, 0.0), q(far, 0.0), 0.70), k, colour, 1.25, 1.0);
            if on {
                let (name, to, by) = match k {
                    Icon::Go => ("Where to go", Align::End, [-1.0, 0.0]),
                    Icon::Ship => (ship, Align::Start, [1.0, 0.0]),
                    Icon::Under => ("Reference Body", Align::Middle, [0.0, 1.0]),
                };
                h.word([x + by[0] * (far + 46.0), y + by[1] * (far + 52.0) + 5.0], name, &Say::of(15.0, IVORY).to(to));
            }
        }
        let long = r.at[0].hypot(r.at[1]);
        let m = long.min(KNOB) / long.max(1e-9);
        h.ring([x + r.at[0] * m, y + r.at[1] * m], 4.0, &Look::of(IVORY, 0.0).glow(8.0), 1.0);
    });
}
