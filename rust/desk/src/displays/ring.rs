//! The ring that comes while the displays' key is held, and what is wrong, told at the place of the display that tells of it
//! (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/06-the-displays.md, steps 2 and 6; the mockup's `ringOut`, `warn`): three arcs, an icon out
//! past each, a knob where one pushes it; a warning's icon beating, its words beside it, the rail lit under it.
use core::fmt::Write;

use super::called::{Called, DISPLAYS};
use super::Flown;
use super::hand::{Hand, Icon, Look, P2, Say, mix, soft};
use crate::hud_edge::Mode;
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
        Icon::Under => "Reference Body",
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

/// Where one is by this seat: what is under it's over the sill as it is there; from outside, both over the window's foot, clear of the keys' hints.
fn at(h: &Hand<'_>, (k, [x, y]): (Icon, P2)) -> P2 {
    let down = h.s.moves(Icon::Under)[1];
    [x - if k == Icon::Ship && h.s.flat { 170.0 } else { 0.0 }, y + down + if k == Icon::Under { h.s.sill } else { 0.0 }]
}

/// Behind the ring and the warnings.
pub fn behind(h: &mut Hand<'_>, c: &Called, wrong: &Wrong) {
    let say = Say::of(13.0, AMBER);
    for (k, place) in WARNED {
        let [x, y] = at(h, (k, place));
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
    for (k, place) in WARNED {
        let [x, y] = at(h, (k, place));
        let (Some(said), v) = (&wrong.said[k as usize], c.out[k as usize].v) else { continue };
        if v >= 0.6 {
            continue;
        }
        h.alpha(1.0 - v / 0.6, |h| {
            h.lit_there(k, 0.55, AMBER);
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

/// The ground met, or the path come down, within so long is told as wrong, s.
const SOON: [f64; 2] = [60.0, 180.0];
/// What is wrong, by the display that tells of it.
pub fn wrong(f: &Flown<'_>) -> Wrong {
    let mut w = Wrong::default();
    if f.parts.waits || (f.parts.ramp[1] > 0.0 && f.mode != Mode::Hover) {
        let mut said = Words::default();
        let words = match (f.body.craft, f.parts.waits, f.air) {
            (_, true, None) => "No air outside. Press again",
            (_, true, Some(p)) if sim::airs::thin(p) >= 1.0 => "Thin air outside. Press again",
            (sim::craft::Craft::Jumper, true, _) => "Lower the ramp? Press again",
            (sim::craft::Craft::Jumper, false, _) => "Ramp open",
            (_, true, _) => "Open the hatch? Press again",
            (_, false, _) => "Hatch open",
        };
        let _ = said.write_str(words);
        w.said[Icon::Ship as usize] = Some(said);
    }
    for (k, words) in [(0, "The ground in "), (1, "Comes down in ")] {
        if let Some(t) = f.meets[k].filter(|t| *t < SOON[k]) {
            let mut said = Words::default();
            let _ = write!(said, "{words}");
            crate::hud_space::time(t, &mut said);
            w.said[Icon::Under as usize] = Some(said);
        }
    }
    w
}

#[cfg(test)]
mod tests {

    use super::super::sheet::{Rest, Sheet};
    use super::*;
    use crate::hud::{plane_of_the_rail, seated_at};
    use crate::hud_edge::{Engine, Flight, Laid, Rail, edge};
    use crate::hud_painter::Painter;
    use crate::hud_words::{over_each_other, words};

    /// From either front seat a warning is over the sill's tabs, not on their figures: from the co-pilot's, where the sill is higher, "The ground in 4 s"
    /// was written over the jumper's height till 2026-12-23.
    #[test]
    fn a_warning_is_clear_of_the_sill_s_figures() {
        let glass = forms::jumper::windshield::glass();
        let mut wrong = Wrong::default();
        for (k, said) in [(Icon::Under, "Comes down in 4 min 22 s"), (Icon::Ship, "Ramp open")] {
            let mut w = Words::default();
            let _ = write!(w, "{said}");
            wrong.said[k as usize] = Some(w);
        }
        for side in [1.0, -1.0] {
            let (rail, (lens, rim)) = (Rail::of(&glass, side), seated_at(side));
            let mut p = Painter { letters: Some(ui::letters::made(&crate::hud::SIZES.map(|s| s as f32))), ..Painter::default() };
            p.begin(1.0);
            let mut laid = Laid { lens: &lens, rim: &rim, across: 0.56 * side, rail: &rail, on: &mut Vec::new(), line: &mut Vec::new(), fades: &mut Vec::new() };
            let flight = Flight { mode: Mode::Flight, throttle: 1.0, nose: [0.0, 0.0, 1.0], going: None, speed: 532.2, height: (None, 12_794.0), under: Some((crate::hud_signs::Sign::Over, 12_272.0)), engine: Engine::RUNS, read: Default::default() };
            let tabs = edge(&mut p, &mut laid, &flight).tabs.expect("its tabs");
            let rest = Rest::of(plane_of_the_rail(), &rail);
            warned(&mut Hand::new(&mut p, &Sheet::of(&rest, &lens, &rim)), &Called::default(), &wrong, 0.0);
            assert_eq!(over_each_other(&p, 0.0), [], "seat {side}");
            let said = words(&p).into_iter().find(|s| s.words.starts_with("Comes")).expect("said");
            println!("seat {side}: from {:?} to {:?}, over the tabs at {tabs:?}", said.from, said.to);
            assert!(said.to[1] < tabs[1] + 2.0 && said.to[1] > tabs[1] - 40.0, "seat {side}: {:?} by the tabs at {tabs:?}", said.to);
        }
    }
    /// The ramp open in flight, the ground met soon, the path come down: told as wrong by the display that shows it; not hovering, nor late enough to wait.
    #[test]
    fn what_is_wrong_is_told_by_its_display() {
        let body = sim::ship::Body::parked([0.0; 3], 0.0);
        let of = |mode, ramp: f64, meets| {
            wrong(&Flown {
                mode,
                body: &body,
                high: None,
                throttle: 0.0,
                parts: super::super::ship::Parts { engine: true, lights: false, ramp: [ramp, ramp], waits: false, gear: 0.0 },
                air: None,
                day: true,
                meets,
                dial: super::super::go::Dial::default(),
                steers: [0.0; 3],
                ship: None,
            })
        };
        assert_eq!(of(Mode::Hover, 1.0, [None; 2]).is(), [false; 3]);
        assert_eq!(of(Mode::Flight, 1.0, [None; 2]).is(), [false, true, false]);
        assert_eq!(of(Mode::Flight, 0.0, [Some(59.0), None]).is(), [false, false, true]);
        assert_eq!(of(Mode::Flight, 0.0, [Some(61.0), Some(181.0)]).is(), [false; 3]);
        let w = of(Mode::Space, 0.0, [None, Some(120.0)]);
        assert_eq!(w.said[Icon::Under as usize].map(|w| w.as_str().starts_with("Comes down in ")), Some(true));
    }
}
