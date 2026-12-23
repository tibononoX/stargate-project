//! The ring that comes while the displays' key is held, and what is wrong, told at the place of the display that tells of it
//! (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/06-the-displays.md, steps 2 and 6; the mockup's `ringOut`, `warn`): three arcs, an icon out
//! past each, a knob where one pushes it; a warning's icon beating, its words beside it, the rail lit under it.
use super::called::{Called, DISPLAYS};
use super::hand::{Hand, Icon, Look, P2, Say, mix, soft};
use crate::hud_painter::{AMBER, Align, BLUE, CYAN, GOLD, WHITE, Words};

const AT: P2 = [792.0, 392.0];
const RADIUS: f64 = 62.0;
/// Half of each of its arcs, radians; how far its knob goes at the most.
const HALF: f64 = 0.62;
const KNOB: f64 = 44.0;
/// Where a warning is: the jumper's, what is under it's.
const WARNED: [(Icon, P2); 2] = [(Icon::Ship, [1310.0, 636.0]), (Icon::Under, [792.0, 640.0])];

/// A display's name, as the hints and the ring say it.
pub fn name(k: Icon) -> &'static str {
    match k {
        Icon::Go => "Where to go",
        Icon::Ship => "The jumper",
        Icon::Under => "What is under it",
    }
}
fn way(k: Icon) -> P2 {
    match k {
        Icon::Go => [-1.0, 0.0],
        Icon::Ship => [1.0, 0.0],
        Icon::Under => [0.0, 1.0],
    }
}

/// What is wrong, by display (none: nothing), said.
#[derive(Clone, Copy, Default)]
pub struct Wrong {
    pub said: [Option<Words>; 3],
}
impl Wrong {
    pub fn is(&self) -> [bool; 3] {
        self.said.map(|s| s.is_some())
    }
}

/// Behind the ring and the warnings.
pub fn behind(h: &mut Hand<'_>, c: &Called, wrong: &Wrong) {
    let say = Say::of(13.0, AMBER);
    for (k, [x, y]) in WARNED {
        if let Some(w) = &wrong.said[k as usize] {
            let wide = h.wide(w.as_str(), &say);
            h.pane_box([x - 18.0, y - 13.0, x + 34.0 + wide, y + 11.0], 1.5 * (1.0 - c.out[k as usize].v), 9.0);
        }
    }
    if c.ring.v > 0.01 {
        h.pane_box([690.0, 330.0, 894.0, 510.0], 0.9 * c.ring.v, 40.0);
    }
}

/// What is wrong, till the display that tells of it is out.
pub fn warned(h: &mut Hand<'_>, c: &Called, wrong: &Wrong, now: f64) {
    let beat = 0.55 + 0.45 * (now * 6.0).sin();
    for (k, [x, y]) in WARNED {
        let (Some(said), v) = (&wrong.said[k as usize], c.out[k as usize].v) else { continue };
        if v >= 0.6 {
            continue;
        }
        h.alpha(1.0 - v / 0.6, |h| {
            h.lit(k, 0.55, AMBER);
            h.alpha(beat, |h| h.icon([x, y], k, AMBER, 0.95));
            h.word([x + if k == Icon::Ship { 28.0 } else { 26.0 }, y + 5.0], said.as_str(), &Say::of(13.0, AMBER));
        });
    }
}

/// The ring.
pub fn ring(h: &mut Hand<'_>, c: &Called, wrong: &Wrong) {
    let r = &c.ring;
    if r.v <= 0.01 {
        return;
    }
    let ([x, y], v) = (AT, soft(r.v));
    let r1 = mix(42.0, RADIUS, v);
    h.alpha(v, |h| {
        for k in DISPLAYS {
            let ([a, b], on) = (way(k), r.way == Some(k));
            let mid = b.atan2(a);
            let at = [x + a * (r1 + 36.0), y + b * (r1 + 32.0)];
            let colour = if wrong.said[k as usize].is_some() {
                AMBER
            } else if on {
                WHITE
            } else if r.was[k as usize] {
                GOLD
            } else {
                CYAN
            };
            let pen = Look::of(if on { WHITE } else { BLUE }, if on { 3.0 } else { 1.7 }).op(if on { 1.0 } else { 0.8 }).glow(if on { 10.0 } else { 4.0 });
            h.arc([x, y], r1, &pen, 0.0, [mid - HALF, mid + HALF]);
            if on {
                let p = |out: f64, aside: f64| [x + a * (r1 - out) - b * aside, y + b * (r1 - out) - a * aside];
                h.shape(&[p(7.0, 5.0), p(1.0, 0.0), p(7.0, -5.0)], WHITE, (1.0, 4.0));
            }
            h.icon(at, k, colour, if on { 1.18 } else { 1.0 });
            if on {
                let (to, by) = match k {
                    Icon::Under => (Align::Middle, [0.0, 34.0]),
                    Icon::Go => (Align::End, [-28.0, 4.5]),
                    Icon::Ship => (Align::Start, [28.0, 4.5]),
                };
                h.word([at[0] + by[0], at[1] + by[1]], name(k), &Say::of(13.0, WHITE).to(to));
            }
        }
        let long = r.at[0].hypot(r.at[1]);
        let m = long.min(KNOB) / long.max(1e-9);
        let knob = [x + r.at[0] * m, y + r.at[1] * m];
        if long > 6.0 {
            h.line(&[[x, y], knob], &Look::of(GOLD, 1.2).op(0.5));
        }
        h.ring(knob, 3.4, &Look::of(GOLD, 0.0).glow(9.0), 1.0);
    });
}
