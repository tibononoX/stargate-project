//! WHERE TO GO on the HUD that stands in a cockpit as a sheet of light (docs/teltak-plan/hud.md): the same list, its rows on a black screen; beside it what tells of the row
//! in hand, on another. What it holds and how it moves: `go.rs`; what it says and shows of a place: `laid.rs`, `about.rs`.
use core::fmt::Write;

use super::super::Told;
use super::super::deck::rows;
use super::super::hand::{Hand, Kind, Look, P2, Say, mix, soft};
use super::super::heights::Heights;
use super::super::plates::{BAR, BLACK, CORAL, CREAM, GOLD, GREEN, IVORY, Plate, RED, WARM, WINE, cut};
use super::super::small::Small;
use super::super::tablet::{TITLE, title};
use super::super::{Icon, come};
use super::about::{FIGURES, figures, listed};
use super::laid::{far_to, many_of, sight};
use super::{FILTER, Near, Of, PAGES, SHOWN, Spot, State, options, sift};
use crate::hud_painter::{Align, Words};
use crate::hud_signs::Sign;

/// Its first row under its screen's top, how far each is under the last; how far in a row is under the one it belongs to: points.
const FIRST: f64 = 43.0;
const EACH: f64 = 26.0;
const IN: f64 = 16.0;
/// How far apart its pages' signs are, from its title's right end.
const APART: f64 = 30.0;
const END: f64 = 20.0;
/// What tells of the row in hand: its name, what it is, how far it is, its first figures, how far each two are under the last, how far the second is from the first.
const NAME: f64 = 50.0;
const WHAT: f64 = 68.0;
const FAR: f64 = 91.0;
const TELLS: f64 = 122.0;
const UNDER: f64 = 24.0;
const ACROSS: f64 = 108.0;
/// The middle of its picture, from its screen's right end and its top; how large that is.
const PICTURE: P2 = [98.0, 142.0];
const LARGE: f64 = 1.12;
type Box = [f64; 4];

fn row(s: &State, top: f64, i: f64) -> f64 {
    top + FIRST + (i - s.top_at) * EACH
}
/// Where a page's sign is.
fn sign([_, y0, x1, _]: Box, k: usize) -> P2 {
    [x1 - END - APART * (PAGES.len() - 1 - k) as f64, y0 + 12.5]
}
/// What of it is at a place of its screen.
pub fn spot(s: &State, b: Box, [x, y]: P2) -> Option<Spot> {
    if y < b[1] + TITLE {
        return (0..PAGES.len()).find(|k| (x - sign(b, *k)[0]).abs() < 0.5 * APART).map(Spot::Page);
    }
    let i = ((y - b[1] - FIRST) / EACH + s.top_at).round();
    (i >= 0.0 && (i as usize) < s.rows.len()).then_some(Spot::Row(i as usize))
}
/// The list, in hand or not.
pub fn list(h: &mut Hand<'_>, s: &mut State, b: Box, hand: bool, n: &Near<'_>) {
    if s.anew {
        s.make(n);
    }
    let [x0, y0, x1, _] = b;
    title(h, b, ["WHERE TO GO", "FILTER", "OPTIONS"][s.page], hand);
    for (k, (kind, name)) in PAGES.iter().enumerate() {
        // (Something left out of the list: its filter is lit, whatever page is on.)
        let ([x, y], on, sifted) = (sign(b, k), s.page == k, k == FILTER && s.off != 0);
        h.sigil([x, y], *kind, if on || sifted { GOLD } else { CREAM }, 0.95, if on || sifted || s.tip == Some(k) { 1.0 } else { 0.5 });
        if on {
            h.line(&[[x - 9.0, y0 + TITLE], [x + 9.0, y0 + TITLE]], &Look::of(IVORY, 2.4).glow(5.0));
        }
        if s.tip == Some(k) {
            h.word([sign(b, 0)[0] - 16.0, y + 4.5], name, &Say::of(11.0, CREAM).to(Align::End));
        }
    }
    let many = s.rows.len();
    if many == 0 {
        return;
    }
    let y = row(s, y0, s.lit);
    let bar = cut([x0 + 8.0, y - 12.0, x1 - 10.0, y + 12.0], [6.0; 4]);
    h.plate(&bar, &BAR, if hand { 1.0 } else { 0.5 });
    h.round(&bar, &Look::of(GOLD, 1.3).op(if hand { 1.0 } else { 0.5 }).glow(3.0));
    h.line(&[[x0 + 15.0, y - 5.0], [x0 + 20.0, y], [x0 + 15.0, y + 5.0]], &Look::of(if hand { GOLD } else { CREAM }, 2.0));
    // (Its key held on a mark: how soon it is taken off, along the row's foot.)
    if s.taken() > 0.0 {
        h.line(&[[x0 + 14.0, y + 12.0], [x0 + 14.0 + (x1 - x0 - 30.0) * s.taken(), y + 12.0]], &Look::of(RED, 2.4));
    }
    let first = s.top_at.floor().max(0.0) as usize;
    for i in first..(first + SHOWN + 1).min(many) {
        one(h, s, i, b, n);
    }
}
/// Where the line that joins a row to the one it is under begins.
fn from(s: &State, top: f64, i: usize) -> f64 {
    let (deep, y) = (s.rows[i].deep, row(s, top, i as f64));
    let up = (0..i).rev().find(|k| s.rows[*k].deep <= deep).map_or(y, |k| row(s, top, k as f64) + if s.rows[k].deep < deep { 9.0 } else { 0.0 });
    up.max(top + FIRST - 13.0).min(y)
}
/// A row, gone softly toward an end of the list where there is more.
fn one(h: &mut Hand<'_>, s: &State, i: usize, [x0, y0, x1, _]: Box, n: &Near<'_>) {
    let (r, y, many) = (&s.rows[i], row(s, y0, i as f64), s.rows.len() as f64);
    let last = y0 + FIRST + (SHOWN as f64 - 0.45) * EACH;
    let more = ((last - y) / if s.top_at < many - SHOWN as f64 - 0.02 { 36.0 } else { 6.0 }).clamp(0.0, 1.0);
    let less = ((y - y0 - FIRST + 13.0) / if s.top_at > 0.02 { 32.0 } else { 6.0 }).clamp(0.0, 1.0);
    let (by, chosen) = ((1.0 - (i as f64 - s.lit).abs()).clamp(0.0, 1.0), s.picked == Some(r.of));
    let x = x0 + 34.0 + IN * r.deep as f64;
    let ticked = if let Of::Type(k) = r.of { Some(sift::ticked(s.off, k)) } else { None };
    h.alpha(more.min(less) * if ticked == Some(false) { mix(0.55, 0.85, by) } else { 1.0 }, |h| {
        if r.deep > 0 {
            // (To the one it is under, or to the one before it that is under the same, whatever is listed between: no higher than the list's top.)
            h.line(&[[x - 16.0, from(s, y0, i)], [x - 16.0, y], [x - 9.0, y]], &Look::of(CREAM, 1.0).op(0.5).glow(0.0));
        }
        let ink = |c: [f32; 3]| if chosen { GOLD } else { c };
        let inked = ink(if by > 0.5 { IVORY } else { CORAL });
        let opens = r.of == Of::Option(options::SHIP);
        if opens {
            h.sign([x, y], Sign::Ship, &Look::of(inked, 1.6).glow(3.0), 1.2);
        } else if let Some(on) = ticked {
            h.tick([x, y], on, inked, 0.95, 1.0);
        } else {
            h.sigil([x, y], r.kind, inked, if r.kind == Kind::Planet { 0.95 } else { 0.82 }, 1.0);
        }
        let end = x1 - 22.0;
        let mut said = Words::default();
        let told = |c: [f32; 3], w: &Words, h: &mut Hand<'_>| h.word([end, y + 4.5], w.as_str(), &Say::of(12.0, ink(c)).op(mix(0.8, 1.0, by)).to(Align::End));
        let wide = if opens {
            rows::leads(h, [end - 5.0, y], ink(GOLD));
            12.0
        } else if let Of::Option(k) = r.of {
            let _ = said.write_str(options::ALL[k].of[usize::from(s.set[k])]);
            told(GOLD, &said, h)
        } else if ticked.is_some() {
            said = many_of(r);
            told(CREAM, &said, h)
        } else {
            let (far, t) = far_to(r, n);
            if far.as_str().is_empty() {
                // (One is on it.)
                h.emblem([end - 9.0, y], Icon::Ship, if by > 0.5 { IVORY } else { CREAM }, 0.6, 0.9);
                20.0
            } else {
                said = far;
                if let Some(t) = t.filter(|_| by > 0.5) {
                    let _ = write!(said, " · {}", t.as_str());
                }
                told(CREAM, &said, h)
            }
        };
        let say = Say::of(13.0, ink(IVORY)).op(mix(0.86, 1.0, by));
        let room = end - 10.0 - wide - (x + 14.0);
        h.word([x + 14.0, y + 4.5], fits(r.name.as_str(), room, &|w| h.wide(w, &say)), &say);
    });
}
/// So much of a name as there is room for, by its words.
fn fits<'a>(name: &'a str, room: f64, wide: &dyn Fn(&str) -> f64) -> &'a str {
    let mut said = name;
    while wide(said) > room {
        let Some((first, _)) = said.rsplit_once(' ') else { break };
        said = first;
    }
    said
}
/// What tells of the row in hand, `on` where the cursor is: its name, what it is, how far, its figures; itself in small on the right. An option: what it does.
pub fn about(h: &mut Hand<'_>, (small, heights): (&mut Small, &mut Heights), s: &mut State, (b, form): (Box, f64), (t, on): (&Told<'_>, Option<P2>), n: &Near<'_>) {
    let [x0, y0, x1, _] = b;
    title(h, b, "DETAILS", false);
    let Some(r) = s.rows.get(s.lit.round().max(0.0) as usize).copied() else { return };
    let (x, middle) = (x0 + 16.0, [x1 - PICTURE[0], y0 + PICTURE[1]]);
    h.word([x, y0 + NAME], r.name.as_str(), &Say::of(17.0, IVORY));
    if let Of::Option(k) = r.of {
        let o = &options::ALL[k];
        h.word([x, y0 + WHAT + 4.0], o.of[usize::from(s.set[k])], &Say::of(14.0, GOLD));
        for (i, line) in o.told.iter().enumerate() {
            h.word([x, y0 + 104.0 + 17.0 * i as f64], line, &Say::of(12.5, CREAM));
        }
        if k == options::SCREENS {
            screens(h, [middle[0] + 14.0, y0 + 200.0], s.set[k] != 0);
        }
        return;
    }
    if let Of::Type(k) = r.of {
        h.word([x, y0 + WHAT], listed(sift::ticked(s.off, k)), &Say::of(12.0, CORAL));
        return;
    }
    let Some((what, all)) = figures(s, &r, n) else { return };
    let many = all.iter().take_while(|f| f.0.is_some()).count();
    let cell = |i: usize| [x + 6.0 + if i % 2 == 1 { ACROSS } else { 0.0 }, y0 + TELLS + UNDER * (i / 2) as f64];
    let pointed = on.and_then(|p| (0..many).find(|i| (p[1] - cell(*i)[1]).abs() < 0.5 * UNDER && p[0] > cell(*i)[0] - 8.0 && p[0] < cell(*i)[0] + ACROSS - 10.0));
    // (What a sign says is told where the cursor is on it, in the place of what the body is.)
    h.word([x, y0 + WHAT], pointed.map_or(what.as_str(), |i| all[i].1), &Say::of(12.0, CORAL));
    let (far, time) = far_to(&r, n);
    let mut w = far;
    if let Some(time) = time {
        let _ = write!(w, " · {}", time.as_str());
    }
    h.word([x, y0 + FAR], w.as_str(), &Say::of(14.0, GOLD));
    for (i, (sign, _, said)) in all.iter().enumerate().take(many) {
        let (Some(sign), [a, y]) = (*sign, cell(i)) else { continue };
        let colour = match sign {
            Sign::People => GREEN,
            Sign::NoPeople => WARM,
            _ if pointed == Some(i) => IVORY,
            _ => CORAL,
        };
        h.alpha(come(form, (i / 2) as f64, FIGURES / 2), |h| {
            h.sign([a, y], sign, &Look::of(colour, 1.3).glow(2.0), 1.0);
            h.word([a + 14.0, y + 4.3], said.as_str(), &Say::of(12.5, IVORY));
        });
    }
    h.scaled(LARGE, middle, |h| sight(h, (small, heights), s, &r, ([0.0; 2], form), t, n));
}
/// Its screens over the console, or at its sides, as the option has them.
fn screens(h: &mut Hand<'_>, [x, y]: P2, sides: bool) {
    let one = |h: &mut Hand<'_>, [a, b, w, t]: [f64; 4], p: &Plate, line: [f32; 3]| {
        let c = cut([x + a, y + b, x + a + w, y + b + t], [4.0; 4]);
        h.plate(&c, p, 1.0);
        h.round(&c, &Look::of(line, 1.4).glow(3.0));
    };
    one(h, [-34.0, 14.0, 68.0, 13.0], &WINE, CREAM);
    for s in [-1.0, 1.0] {
        let m = if sides { 66.0 } else { 27.0 };
        one(h, [s * m - 24.0, if sides { -12.0 } else { -28.0 }, 48.0, 34.0], &BLACK, GOLD);
    }
    h.alpha(soft(1.0), |h| h.line(&[[x - 96.0, y - 40.0], [x - 78.0, y - 54.0], [x + 78.0, y - 54.0], [x + 96.0, y - 40.0]], &Look::of(CREAM, 1.2).op(0.4).glow(0.0)));
}

#[cfg(test)]
mod tests {
    use super::super::tests::with;
    use super::*;

    /// A star, a planet of it with two moons, another planet: each row is joined to the one it is under, or to the last before it under the same, whatever is
    /// between; none from over the list's top.
    #[test]
    fn each_body_is_joined_to_the_one_it_goes_round() {
        let mut s = with(5);
        for (r, deep) in s.rows.iter_mut().zip([0, 1, 2, 2, 1]) {
            r.deep = deep;
        }
        let y = |s: &State, i: usize| row(s, 500.0, i as f64);
        for (i, k, under) in [(1, 0, 9.0), (2, 1, 9.0), (3, 2, 0.0), (4, 1, 0.0)] {
            assert_eq!(from(&s, 500.0, i), y(&s, k) + under, "row {i}");
        }
        s.top_at = 3.0;
        assert_eq!(from(&s, 500.0, 4), 500.0 + FIRST - 13.0);
    }

    /// Its eight rows are on its screen, each under the cursor where it is laid; the signs over them are its pages, each where it is.
    #[test]
    fn its_rows_are_under_the_cursor_where_they_are() {
        let (s, b) = (with(20), [400.0, 500.0, 804.0, 752.0]);
        for i in 0..SHOWN {
            let y = row(&s, b[1], i as f64);
            assert!(y - 12.0 > b[1] + TITLE && y + 12.0 < b[3], "{i}: {y}");
            assert_eq!(spot(&s, b, [600.0, y]), Some(Spot::Row(i)));
        }
        for k in 0..PAGES.len() {
            let p = sign(b, k);
            assert!(p[0] > b[0] + 150.0 && p[0] < b[2] - 8.0);
            assert_eq!(spot(&s, b, p), Some(Spot::Page(k)));
        }
        assert_eq!(fits("The Long Range", 9.0, &|w| w.len() as f64), "The Long");
    }
}
