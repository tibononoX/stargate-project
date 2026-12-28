//! A row of SHIP as both HUDs draw it (`glass.rs`, `plated.rs`): its sign, its name, the mark of a list that opens under it; what it is set to: ten notches, those it is set to outlined,
//! those it gives now filled, or a word. Each HUD's own colours and sizes.
use core::fmt::Write;

use super::super::hand::{Hand, Look, P2, Say, mix};
use super::super::plates::{self, rgb};
use super::{Deck, Tone};
use crate::hud_painter::{AMBER, Align, BLUE, CYAN, GOLD, PALE, WHITE, Words};

type Colour = [f32; 3];
/// How one HUD has it: its lines, what is in hand, picked, open, wrong, dim, told; its lamps' lights, as `sim::craft::plan::Tint` has them; a sign's colour and a list's mark's; its names' colours,
/// their sizes and their signs', those in a list first, not in hand then in hand; how far a name is from its sign.
#[derive(Debug)]
pub struct Style {
    pub line: Colour,
    pub hand: Colour,
    pub pick: Colour,
    pub open: Colour,
    pub wrong: Colour,
    pub dim: Colour,
    pub fact: Colour,
    pub tints: [Colour; 5],
    sign: Colour,
    turns: Colour,
    names: [Colour; 2],
    sizes: [P2; 2],
    signs: [P2; 2],
    gap: f64,
}
/// The jumper's, on its glass.
pub static GLASS: Style = Style {
    line: rgb(0x4aa8f0),
    hand: WHITE,
    pick: GOLD,
    open: rgb(0x4df0a0),
    wrong: AMBER,
    dim: PALE,
    fact: CYAN,
    tints: [rgb(0xffd48a), rgb(0xffb45e), rgb(0x6fe8ff), rgb(0xff8a5c), rgb(0x7fa4ff)],
    sign: CYAN,
    turns: CYAN,
    names: [WHITE; 2],
    sizes: [[12.5, 15.0], [13.5, 15.0]],
    signs: [[0.78, 1.0], [0.92, 1.1]],
    gap: 21.0,
};
/// Those of the HUDs that stand in a cockpit.
pub static PLATES: Style = Style {
    line: plates::CORAL,
    hand: plates::IVORY,
    pick: plates::GOLD,
    open: plates::GREEN,
    wrong: plates::RED,
    dim: plates::CREAM,
    fact: plates::GOLD,
    tints: [rgb(0xffdf9c), rgb(0xffb45e), rgb(0x9ff2ff), rgb(0xff4a2c), rgb(0x7d86ff)],
    sign: plates::CORAL,
    turns: plates::GOLD,
    names: [plates::CREAM, plates::IVORY],
    sizes: [[12.5; 2], [13.5; 2]],
    signs: [[0.78; 2], [0.9; 2]],
    gap: 16.0,
};
/// How far in a row of a list is; its signs are told in a square of 16 points (`hud_signs`: of 12).
pub const DEEP: f64 = 20.0;
const SIGN: f64 = 0.75;
/// Its notches: so many, so far apart, so wide, half so high; the first so far before the row's end.
const NOTCHES: usize = 10;
const APART: f64 = 7.0;
const WIDE: f64 = 4.4;
const HIGH: f64 = 5.0;
const FIRST: f64 = 100.0;

/// The spine a glass's list of rows hangs from is blue whatever is in hand.
pub const SPINE: Colour = BLUE;

/// A row, its sign there, its value ending so far across.
pub fn one(h: &mut Hand<'_>, d: &Deck, k: usize, [x, y]: P2, end: f64) {
    let (st, by, which) = (d.style, d.by(k), usize::from(!Deck::is_nested(k)));
    let (held, of) = (by > 0.5, |of: &[P2; 2]| mix(of[which][0], of[which][1], by));
    let x = if which == 0 { x + DEEP } else { x };
    h.sign([x, y], d.sign(k), &Look::of(if held { st.hand } else { st.sign }, 1.6).glow(3.0), of(&st.signs) / SIGN);
    let wide = h.word([x + st.gap, y + 4.6], d.name(k), &Say::of(of(&st.sizes), st.names[which]));
    if let Some(list) = Deck::turned(k) {
        // (Pointing on, then down as it is open.)
        let (s, c) = (d.turn(list) * core::f64::consts::FRAC_PI_2).sin_cos();
        let q = |a: f64, b: f64| [x + st.gap + 13.0 + wide + a * c - b * s, y + a * s + b * c];
        h.line(&[q(-2.5, -4.0), q(2.0, 0.0), q(-2.5, 4.0)], &Look::of(if held { st.hand } else { st.turns }, 1.8).glow(2.0));
    }
    value(h, d, k, [end, y], held);
}
/// The mark of a row that opens a page of its own.
pub fn leads(h: &mut Hand<'_>, [x, y]: P2, ink: Colour) {
    h.line(&[[x - 2.5, y - 4.0], [x + 2.0, y], [x - 2.5, y + 4.0]], &Look::of(ink, 1.8).glow(2.0));
}
fn value(h: &mut Hand<'_>, d: &Deck, k: usize, [x, y]: P2, held: bool) {
    let st = d.style;
    let ink = if held { st.hand } else { st.fact };
    let say = |c: Colour| Say::of(13.0, c).to(Align::End);
    if let Some((word, tone)) = d.value(k) {
        let c = match tone {
            Tone::Asked => st.wrong,
            Tone::On => st.open,
            Tone::Plain => ink,
        };
        h.word([x, y + 4.6], word, &say(c));
        return;
    }
    let Some((set, now)) = d.level(k) else {
        h.word([x, y + 4.6], "Mixed", &say(st.fact));
        return;
    };
    for i in 0..NOTCHES {
        let ([a, b], n) = (notch(i, x, h.s.side), i as f64);
        let on = set * NOTCHES as f64 - n > 0.5;
        h.round(&[[a, y - HIGH], [b, y - HIGH], [b, y + HIGH], [a, y + HIGH]], &Look::of(if on { st.fact } else { st.line }, 0.9).op(if on { 0.9 } else { 0.28 }).glow(0.0));
        let lit = (now * NOTCHES as f64 - n).clamp(0.0, 1.0);
        if lit > 0.02 {
            h.fade([[a, y - HIGH], [b, y - HIGH], [a, y + HIGH], [b, y + HIGH]], ink, [0.95 * lit; 2]);
        }
    }
    if set < 0.05 {
        h.word([x, y + 4.6], "Off", &Say::of(12.5, if held { st.hand } else { st.dim }).to(Align::End).op(0.7));
    } else {
        let mut w = Words::default();
        let _ = write!(w, "{:.0}", set * 100.0);
        h.word([x, y + 4.6], w.as_str(), &Say::of(12.5, ink).to(Align::End));
    }
}
/// Across which a notch is, its row ending there. (From the co-pilot's seat the sheet is turned about: they are not, less is to the left.)
fn notch(i: usize, end: f64, side: f64) -> P2 {
    let a = end - FIRST + APART * if side > 0.0 { i } else { NOTCHES - 1 - i } as f64;
    [a, a + WIDE]
}
/// How far up the notch there sets a group, its row ending so far across.
pub fn tenth(x: f64, end: f64, side: f64) -> Option<f64> {
    let gap = 0.5 * (APART - WIDE);
    (0..NOTCHES).find(|i| (notch(*i, end, side)[0] - gap..notch(*i, end, side)[1] + gap).contains(&x)).map(|i| (i + 1) as f64 / NOTCHES as f64)
}
