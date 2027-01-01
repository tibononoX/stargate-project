//! The ship itself on the HUD that stands in a cockpit as a sheet of light (docs/teltak-plan/hud.md): its engine, its lights and its door as three buttons down the left of a black
//! screen, itself in small on the right, leaning with what is asked of it.
use sim::craft::Craft;

use super::super::Told;
use super::super::hand::{Hand, Icon, Look, P2, Say, mix, soft};
use super::super::plates::{BAR, CREAM, GOLD, IVORY, RED, WARM, cut};
use super::super::small::{Room, Small};
use super::super::tablet::{TITLE, title};
use super::{NAMES, RAMP, SIGNS, State, model, picture, seen, why};
use crate::hud_painter::Align;

/// A button's box from its screen's corner, how far each is under the last; its picture's middle there, how large.
const BUTTON: [f64; 4] = [12.0, 38.0, 128.0, 86.0];
const EACH: f64 = 56.0;
const SEEN: P2 = [264.0, 140.0];
const LARGE: f64 = 0.92;
/// How far off it is seen from.
const NEAR: f64 = 13.5;

fn button([x0, y0, ..]: [f64; 4], i: usize) -> [f64; 4] {
    let [a, b, c, d] = BUTTON;
    let y = y0 + EACH * i as f64;
    [x0 + a, y + b, x0 + c, y + d]
}
/// The button a place of its screen is on.
pub fn part_at(at: [f64; 4], [x, y]: P2) -> Option<usize> {
    (0..NAMES.len()).find(|i| {
        let [x0, y0, x1, y1] = button(at, *i);
        x > x0 && x < x1 && y > y0 && y < y1
    })
}
/// What its door is called.
pub fn named(craft: Craft, i: usize) -> &'static str {
    match (craft, i) {
        (Craft::Teltak, RAMP) => "Hatch",
        _ => NAMES[i],
    }
}
/// It in its box, so formed, in hand or not.
pub fn shown(h: &mut Hand<'_>, small: &mut Small, s: &State, (at, form, hand): ([f64; 4], f64, bool), t: &Told<'_>) {
    let [x0, y0, _, _] = at;
    let craft = t.body.craft;
    title(h, at, craft.spec().sign, hand);
    let (wrong, fly) = (t.wrong.said[Icon::Ship as usize].is_some(), !t.mode.folded());
    let (model, a) = (model(s.lean, t.now, fly), t.head[0] * 0.25);
    let view = seen([NEAR * a.sin(), 0.4 * NEAR - t.head[1] * 2.0, -NEAR * a.cos()], &model, (craft, t.parts.ramp[0]));
    picture(small, &view, &model, s, (form, hand, wrong, fly), t);
    let [_, _, wide, high] = Room::Ship.at();
    h.scaled(LARGE, [x0 + SEEN[0] - 0.5 * LARGE * wide, y0 + SEEN[1] - 0.5 * LARGE * high], |h| small.lay(h, Room::Ship, [0.0; 2]));
    for i in 0..NAMES.len() {
        one(h, i, s, (at, hand, wrong), t);
    }
    const { assert!(BUTTON[1] > TITLE) };
}
/// A button: its sign, its name, whether it is on or open, what goes with it; its key.
fn one(h: &mut Hand<'_>, i: usize, s: &State, (at, hand, wrong): ([f64; 4], bool, bool), t: &Told<'_>) {
    let ([x0, y0, x1, y1], is) = (button(at, i), t.parts.is(i));
    let by = if hand { (1.0 - (i as f64 - s.lit).abs()).clamp(0.0, 1.0) } else { 0.0 };
    let bad = i == RAMP && wrong;
    let edge = cut([x0, y0, x1, y1], [8.0; 4]);
    if by > 0.01 {
        h.plate(&edge, &BAR, by);
    }
    let line = if bad {
        RED
    } else if by > 0.5 {
        GOLD
    } else {
        CREAM
    };
    h.round(&edge, &Look::of(line, mix(1.0, 1.7, by)).op(if bad { 0.9 } else { mix(0.4, 1.0, by) }).glow(3.0));
    let colour = if bad {
        WARM
    } else if is {
        GOLD
    } else {
        CREAM
    };
    h.sign([x0 + 21.0, y0 + 24.0], SIGNS[i], &Look::of(colour, 1.6).op(if is || bad { 1.0 } else { 0.6 }).glow(if is { 6.0 } else { 2.0 }), 1.5);
    h.word([x0 + 40.0, y0 + 21.0], named(t.body.craft, i), &Say::of(13.0, IVORY));
    h.word([x1 - 9.0, y0 + 14.0], t.keys[i].as_str(), &Say::of(10.5, CREAM).op(0.55).to(Align::End));
    if i == RAMP && t.parts.waits {
        h.word([x0 + 40.0, y0 + 39.0], "Sure?", &Say::of(12.5, WARM));
        return;
    }
    // (What goes with it: how hard it pushes, the air its door opens on; else whether it is on.)
    let (sign, w) = why(i, t);
    match sign {
        Some(sign) => {
            h.sign([x0 + 45.0, y0 + 35.0], sign, &Look::of(if bad { WARM } else { CREAM }, 1.2).glow(1.0), 0.8);
            h.word([x0 + 55.0, y0 + 39.0], w.as_str(), &Say::of(12.0, CREAM).op(0.85));
        }
        None => {
            let _ = h.word([x0 + 40.0, y0 + 39.0], if is { "on" } else { "off" }, &Say::of(12.0, colour).op(mix(0.7, 1.0, soft(f64::from(u8::from(is))))));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Its three buttons are on its screen, one under another, each under the cursor where it is.
    #[test]
    fn its_buttons_are_under_the_cursor() {
        let at = [590.0, 502.0, 994.0, 754.0];
        for i in 0..NAMES.len() {
            let [x0, y0, x1, y1] = button(at, i);
            assert!(y0 > at[1] + TITLE && y1 < at[3] && x1 < at[2]);
            assert_eq!(part_at(at, [0.5 * (x0 + x1), 0.5 * (y0 + y1)]), Some(i));
        }
        assert_eq!(part_at(at, [at[2] - 10.0, at[1] + 60.0]), None);
    }
}
