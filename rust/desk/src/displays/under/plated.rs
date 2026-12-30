//! REFERENCE BODY on the HUD that stands in a cockpit as a sheet of light (docs/teltak-plan/hud.md): the same pieces of the world on a black screen, what is told of them along its foot.
//! Not called, it shows by itself, half as high: hovering, whether one may set down; in orbit, the orbit.
use super::super::Told;
use super::super::go;
use super::super::hand::{Hand, Look, P2, Say, mix};
use super::super::plates::{CREAM, GOLD, GREEN, IVORY, WARM};
use super::super::small::{Ball, Small};
use super::super::tablet::{TITLE, title};
use super::{AT, BALL, Below, Facts, State, between, flight};
use crate::hud_edge::Mode;
use crate::hud_painter::Align;
use crate::hud_relief::Landing;
use crate::hud_signs::{Sign, why};

/// How much of the size it was drawn for its picture has, all of the screen or half of it; that size.
const WHOLE: f64 = 0.84;
const PEEKS: f64 = 0.5;
/// The land ahead, larger: about the middle of its screen, its picture's own middle there.
const AHEAD: f64 = 1.32;
const PICTURE: P2 = [480.0, 250.0];
/// How dark its foot is behind words, how high that goes: whole, and half as high.
const DARK: [f32; 3] = [0.02, 0.008, 0.01];
const FOOT: P2 = [84.0, 44.0];

/// It in its box, so formed; `whole`: called.
pub fn shown(h: &mut Hand<'_>, small: &mut Small, (s, marks): (&mut State, &go::State), (at, form, whole, hand): ([f64; 4], f64, bool, bool), t: &Told<'_>, (n, b): (&go::Near<'_>, &Below<'_>)) {
    let [x0, y0, x1, y1] = at;
    let mode = s.mode();
    title(h, at, "REFERENCE BODY", hand);
    if whole {
        steps(h, s, [x1, y0]);
    }
    let told = if mode == Mode::Hover {
        whole.then(|| s.clear.facts(b, t))
    } else {
        let ahead = whole && s.found.is_some();
        let k = if ahead { AHEAD } else if whole { WHOLE } else { PEEKS };
        let ball = b.by.and(b.body).and_then(|id| marks.ball(id)).unwrap_or(Ball::This);
        let along = s.found.take();
        let to = [0.5 * (x0 + x1) - k * (AT[0] + 0.5 * PICTURE[0]), if ahead { 0.5 * (y0 + TITLE + y1) - k * (AT[1] + 0.5 * PICTURE[1]) } else { y0 + TITLE + 1.0 - k * AT[1] }];
        let mut told = None;
        h.scaled(k, to, |h| {
            told = match (&along, mode) {
                (Some(a), _) => Some(flight(h, small, s, a, form, (n, marks), (t, b))),
                (None, Mode::Space) => Some(super::super::globe::globe(h, small, [between(&BALL, s.at), s.look[0]], form, t, (b, ball))),
                _ => {
                    s.formed = 0.0;
                    None
                }
            };
        });
        told
    };
    if told.is_none() && mode != Mode::Hover {
        return;
    }
    // (Under its map its words have the screen's foot to themselves; over it, half as high, what is told is on the map alone.)
    let (high, dark, to) = if mode == Mode::Hover { (FOOT[1], if whole { 0.0 } else { 0.6 }, x0 + 0.68 * (x1 - x0)) } else { (FOOT[usize::from(!whole)], 0.86, x1 - 1.0) };
    // (The words' ground: dark at the screen's foot, gone up it.)
    h.fade([[x0 + 1.0, y1 - 1.0], [x0 + 1.0, y1 - high], [to, y1 - 1.0], [to, y1 - high]], DARK, [dark, 0.0]);
    match &told {
        Some(f) => facts(h, f, (mode == Mode::Space).then_some(b.name).filter(|n| !n.is_empty()), (at, whole)),
        None => landing(h, s, [x0, y1]),
    }
}
/// What is told: its name, then its two lines side by side under it; whose, at the right; half as high, its name and its first line alone.
fn facts(h: &mut Hand<'_>, f: &Facts, of: Option<&str>, ([x0, _, x1, y1], whole): ([f64; 4], bool)) {
    let said = |h: &mut Hand<'_>, sign: Option<Sign>, [x, y]: P2, w: &str, say: &Say| {
        let k = say.size / 13.0;
        let past = if sign.is_some() { 18.0 * k } else { 0.0 };
        if let Some(sign) = sign {
            h.sign([x + 6.0 * k, y - 0.36 * say.size], sign, &Look::of(say.colour, 1.1 + 0.4 * k), k);
        }
        x + past + h.word([x + past, y], w, say)
    };
    let lines = |k: usize| Say::of(12.5, f.lines[k].1);
    let (x, name) = (x0 + 14.0, Say::of(16.0, f.colour));
    if !whole {
        let to = said(h, f.signs[0], [x, y1 - 12.0], f.name.as_str(), &Say::of(14.0, f.colour));
        said(h, f.signs[1], [to + 16.0, y1 - 12.0], f.lines[0].0.as_str(), &lines(0));
        return;
    }
    said(h, f.signs[0], [x, y1 - 31.0], f.name.as_str(), &name);
    let to = said(h, f.signs[1], [x, y1 - 12.0], f.lines[0].0.as_str(), &lines(0));
    let to = if to > x + 1.0 { to + 18.0 } else { x };
    said(h, f.signs[2], [to, y1 - 12.0], f.lines[1].0.as_str(), &lines(1));
    if let Some(of) = of {
        h.word([x1 - 14.0, y1 - 31.0], of, &Say::of(12.5, CREAM).to(Align::End));
    }
}
/// Whether it may set down where it is: what refuses it, how far and which way the nearest clear place is.
fn landing(h: &mut Hand<'_>, s: &State, [x0, y1]: P2) {
    let (x, y) = (x0 + 24.0, y1 - 17.0);
    match s.clear.landing() {
        Some(Landing::Clear) => h.sign([x, y], Sign::Clear, &Look::of(GREEN, 1.8).glow(4.0), 1.4),
        Some(Landing::Refused(w)) => {
            h.sign([x, y], Sign::Refused, &Look::of(WARM, 1.8).glow(4.0), 1.4);
            h.sign([x + 28.0, y], why(w), &Look::of(IVORY, 1.6).glow(3.0), 1.3);
            if let Some((far, way)) = s.clear.nearest() {
                let mut w = crate::hud_painter::Words::default();
                let _ = core::fmt::Write::write_fmt(&mut w, format_args!("{far:.0} m"));
                h.sign([x + 62.0, y], way, &Look::of(GREEN, 1.5).glow(3.0), 1.1);
                h.word([x + 76.0, y + 5.0], w.as_str(), &Say::of(14.0, GREEN));
            }
        }
        None => {}
    }
}
/// How far it is told: three small roofs at its title's end, the one in hand gold.
fn steps(h: &mut Hand<'_>, s: &State, [x1, y0]: P2) {
    for i in 0..3 {
        let by = (1.0 - (s.at - i as f64).abs()).clamp(0.0, 1.0);
        h.roof([x1 - 48.0 + 17.0 * i as f64, y0 + 14.0], [5.5, 6.0, 2.6], if by > 0.5 { GOLD } else { CREAM }, mix(0.35, 1.0, by));
    }
}
