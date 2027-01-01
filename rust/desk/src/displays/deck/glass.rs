//! SHIP on the jumper's glass (`deck.rs`; docs/rust-plan/16-flying-better/ship-display.html): its rows down the ship's display, under its pages; its inside seen from above on the other side,
//! where the list of where to go is when that is out (the owner, 2027-01-01: "you can move the ship diagram to the left instead of above"; "have the jumper layout on the left be lower").
use super::super::hand::{Hand, Look, P2, Say, mix, soft};
use super::super::sheet::ship_spine;
use super::map::View;
use super::{Deck, MOST, SHOWN, Spot, aired, rows};
use crate::hud_painter::{Align, CYAN};

/// Its first row, how far each is under the last, how wide they are, how far from the spine they end; half how high the hand's band is.
const TOP: f64 = 366.0;
const PITCH: f64 = 27.0;
const WIDE: f64 = 262.0;
const END: f64 = 14.0;
const BAND: f64 = 13.5;
/// Where its map is: low on the left, by its rows' height, between the glass's rim, the way ahead and the ground a hover shows; what is told of the row in hand ends so far across, under it.
pub const MAP: [f64; 4] = [388.0, 380.0, 778.0, 530.0];
const SAYS: P2 = [700.0, 547.0];

pub fn full() -> P2 {
    [MAP[2] - MAP[0], MAP[3] - MAP[1]]
}
fn y(i: f64) -> f64 {
    TOP + PITCH * i
}
/// Where its rows are: a box round them.
pub fn round(d: &Deck) -> [f64; 4] {
    let foot = y(d.many().min(SHOWN) as f64) - 6.0;
    [ship_spine(foot) - WIDE - 14.0, 316.0, ship_spine(330.0) + 20.0, foot]
}
/// Whether a point is where it lies: of the sheet as its list is moved on it, as its map is.
pub fn covers([x, y]: P2, map: P2) -> bool {
    x > ship_spine(y) - WIDE - 20.0 && x < ship_spine(y) + 20.0 && y > TOP - 16.0 && y < TOP + SHOWN as f64 * PITCH || on_map(map)
}
pub fn on_map([x, y]: P2) -> bool {
    x > MAP[0] && x < MAP[2] && y > MAP[1] - 10.0 && y < MAP[3] + 26.0
}
/// What of it is there.
pub fn spot(d: &Deck, p: P2, on: P2, side: f64) -> Option<Spot> {
    if on_map(on) {
        return map(d, side)?.near(d, on).map(Spot::Map);
    }
    let x = ship_spine(p[1]);
    let row = d.row_at((p[1] - TOP) / PITCH).filter(|_| p[0] > x - WIDE - 14.0 && p[0] < x + 14.0)?;
    let tenth = Deck::has_level(row).then(|| rows::tenth(p[0], x - END, side)).flatten().filter(|_| d.level(row).is_some());
    Some(tenth.map_or(Spot::Row(row), |to| Spot::Tenth(row, to)))
}
fn map(d: &Deck, side: f64) -> Option<View> {
    d.now.map(|n| View::of(n.plan, full(), MAP, side))
}
/// What is darkened behind its list and behind its map, so much of it there.
pub fn behind_list(h: &mut Hand<'_>, d: &Deck, v: f64) {
    let foot = y(d.many().min(SHOWN) as f64) - 14.0;
    h.pane([354.0, foot], &|y| [ship_spine(y) - WIDE - 10.0, ship_spine(y) - 6.0], 0.9 * v, 20.0);
}
pub fn behind_map(h: &mut Hand<'_>, v: f64) {
    let [x0, y0, x1, y1] = MAP;
    h.pane([y0 - 2.0, y1 + 10.0], &|_| [x0 + 8.0, x1 - 26.0], 1.3 * v, 24.0);
}
/// Its rows, so much of them. (The line they hang from is the display's.)
pub fn list(h: &mut Hand<'_>, d: &Deck, v: f64) {
    h.alpha(v, |h| {
        let v = y(d.band());
        let (near, far) = (|y: f64| [ship_spine(y) - 2.0, y], |y: f64| [ship_spine(y) - WIDE - 12.0, y]);
        h.band([near(v - BAND), near(v + BAND)], [far(v - BAND), far(v + BAND)], 1.0);
        for v in [v - BAND, v + BAND] {
            const E: usize = 9;
            let points: [P2; E] = core::array::from_fn(|k| [mix(near(v)[0], far(v)[0], k as f64 / (E - 1) as f64), v]);
            h.line_by(&points, &Look::of(CYAN, 1.0).glow(0.0), &|k| 0.75 * (1.0 - (k as f64 + 0.5) / (E - 1) as f64));
        }
        for k in 0..MOST {
            let (i, there) = d.at(k);
            let (v, x) = (y(i), ship_spine(y(i)));
            if there > 0.01 {
                h.alpha(there, |h| {
                    h.ring([x, v], 2.4, &Look::of(rows::SPINE, 0.0).glow(2.0), 1.0);
                    rows::one(h, d, k, [x - WIDE + 6.0, v], x - END);
                });
            }
        }
    });
}
/// Its map, and what is told of the row in hand.
pub fn whole(h: &mut Hand<'_>, d: &Deck, v: f64) {
    let Some(view) = map(d, h.s.side) else { return };
    h.alpha(v * soft((d.out() - 0.3) * 1.6), |h| view.lay(h, d));
    h.alpha(v * soft((d.out() - 0.7) * 4.0), |h| {
        aired::says(h, d, SAYS, &Say::of(13.0, d.style.dim).to(Align::End));
    });
}
