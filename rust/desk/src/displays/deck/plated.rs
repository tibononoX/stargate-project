//! SHIP on the screens of a HUD that stands in a cockpit (`deck.rs`, `tablet.rs`; docs/rust-plan/16-flying-better/engineering.html): its rows on the one, its inside seen from above on the other,
//! which grow as it opens.
use core::fmt::Write;

use super::super::hand::{Hand, Look, P2, Say, soft};
use super::super::plates::{BAR, CREAM, GOLD, cut};
use super::super::tablet::title;
use super::map::View;
use super::{Deck, MOST, Spot, rows};
use crate::hud_painter::{Align, Words};

type Box = [f64; 4];
/// As it is open: how high its screens are; from where to where across each is, together over the console, and at its sides.
pub const HIGH: f64 = 298.0;
pub const TOGETHER: [P2; 2] = [[287.0, 661.0], [673.0, 1297.0]];
pub const APART: [P2; 2] = [[42.0, 446.0], [1022.0, 1542.0]];
/// Its first row, how far each is under the last; how far in its rows begin and end.
const FIRST: f64 = 43.0;
const PITCH: f64 = 27.0;
const IN: f64 = 34.0;
const END: f64 = 16.0;
/// How far in from its screen's sides, its top and its foot the map is.
const ROUND: [f64; 3] = [34.0, 58.0, 44.0];

/// How large its map is, open.
pub fn full(parted: bool) -> P2 {
    let [_, [x0, x1]] = if parted { APART } else { TOGETHER };
    [x1 - x0 - 2.0 * ROUND[0], HIGH - ROUND[1] - ROUND[2]]
}
fn map([x0, y0, x1, y1]: Box) -> Box {
    [x0 + ROUND[0], y0 + ROUND[1], x1 - ROUND[0], y1 - ROUND[2]]
}
/// What of it is at a place of its first screen; of its second.
pub fn spot(d: &Deck, [x0, y0, x1, _]: Box, [x, y]: P2) -> Option<Spot> {
    let row = d.row_at((y - y0 - FIRST) / PITCH).filter(|_| x > x0 && x < x1)?;
    let tenth = Deck::has_level(row).then(|| rows::tenth(x, x1 - END, 1.0)).flatten().filter(|_| d.level(row).is_some());
    Some(tenth.map_or(Spot::Row(row), |to| Spot::Tenth(row, to)))
}
pub fn on_map(d: &Deck, b: Box, p: P2) -> Option<Spot> {
    View::of(d.now?.plan, d.full, map(b), 1.0).near(d, p).map(Spot::Map)
}
/// Its rows.
pub fn list(h: &mut Hand<'_>, d: &Deck, b: Box, hand: bool) {
    let [x0, y0, x1, _] = b;
    title(h, b, "SHIP", hand);
    let y = |i: f64| y0 + FIRST + PITCH * i;
    let v = y(d.band());
    let bar = cut([x0 + 8.0, v - 12.0, x1 - 8.0, v + 12.0], [6.0; 4]);
    h.plate(&bar, &BAR, if hand { 1.0 } else { 0.5 });
    h.round(&bar, &Look::of(GOLD, 1.3).op(if hand { 1.0 } else { 0.5 }).glow(3.0));
    h.line(&[[x0 + 14.0, v - 5.0], [x0 + 19.0, v], [x0 + 14.0, v + 5.0]], &Look::of(if hand { GOLD } else { CREAM }, 2.0));
    for k in 0..MOST {
        let (i, there) = d.at(k);
        if there > 0.01 {
            h.alpha(there, |h| rows::one(h, d, k, [x0 + IN, y(i)], x1 - END));
        }
    }
}
/// Its map, what is told of the row in hand under it; the ship by its name over it.
pub fn whole(h: &mut Hand<'_>, d: &Deck, b: Box, ship: &str) {
    let mut name = Words::default();
    let _ = name.write_str("THE ");
    ship.chars().for_each(|c| _ = name.write_char(c.to_ascii_uppercase()));
    title(h, b, name.as_str(), false);
    let Some(n) = d.now else { return };
    h.alpha(soft((d.out() - 0.3) * 1.6), |h| View::of(n.plan, d.full, map(b), h.s.side).lay(h, d));
    h.alpha(soft((d.out() - 0.7) * 4.0), |h| {
        h.word([b[2] - END, b[3] - 13.0], d.says(), &Say::of(12.5, CREAM).to(Align::End));
    });
}
