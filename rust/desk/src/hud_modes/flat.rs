//! The ground right under a ship on a screen of its own, for a HUD that stands in the cockpit as a sheet of light (docs/rust-plan/16-flying-better/12-the-ground-under-a-hover.md; the owner,
//! 2026-12-29: "In the tel'tak it actually clips through the UI, and I think the tel'tak should display those informations differently anyways (maybe an actual menu with a flat map on it"): a
//! map seen from straight above, the ship in its middle, its nose up, laid between its screen's own corners, so that it never leaves it; beside it the same ground cut from its tail to its
//! nose and the ship over it, as high as it is.
use crate::displays::hand::{Hand, Look, P2, mix};
use crate::displays::plates::{CORAL, GOLD};
use crate::displays::sheet::Sheet;
use crate::hud_holo::{Flat, Kept, Looks, SIDE, Shown, mapped};
use crate::hud_painter::Painter;
use crate::hud_pictured::Aside;
use crate::hud_relief::{Landing, Relief};
use crate::hud_stands::outline;

/// Its colours: clear ground bronze, the rest dark red, water a blue near violet, trees ivory, what is in its way red.
const GILDED: Looks = Looks {
    clear: [0.50, 0.29, 0.085],
    held: [0.17, 0.055, 0.035],
    steep: [0.40, 0.07, 0.035],
    sea: [0.13, 0.12, 0.30],
    line: ([1.0, 0.55, 0.28], 0.10),
    rim: WATER,
    print: [[0.72, 0.95, 0.48], [1.0, 0.35, 0.24]],
    thing: ([0.86, 0.66, 0.40], 0.94),
    room: ([1.0, 0.22, 0.10], 0.95),
    gilt: ([1.0, 0.80, 0.42], 0.95),
    hides: 1.0,
};
const WATER: [f32; 3] = [0.5, 0.45, 0.95];
/// The map goes so much of its reach ahead of the ship and behind it; how much of the screen's width the cut beside it has, the gap between them (points).
const HALF: f64 = 0.62;
const BESIDE: f64 = 0.3;
const GAP: f64 = 8.0;
/// The cut goes so far ahead of the ship's middle and behind it, over its length; its ground so high over the screen's foot (points); told at so many places.
const ALONG: f64 = 0.9;
const LOW: f64 = 20.0;
const CUT: usize = 33;
/// So much at the screen's foot is its words', all of it out.
const WORDS: f64 = 44.0;

/// Where the map and the cut are on their screen, its words' part of its foot as much as it is open (0 to 1).
fn places([x0, y0, x1, y1]: [f64; 4], open: f64) -> [[f64; 4]; 2] {
    let (side, foot) = (BESIDE * (x1 - x0), y1 - 1.0 - mix(0.0, WORDS, open));
    [[x0 + 1.0, y0 + 1.0, x1 - side - GAP, foot], [x1 - side, y0 + 1.0, x1 - 1.0, foot]]
}
/// A box's corners on the window: its top left, its top right, its bottom left, its bottom right; none, one of them behind the eye.
fn corners(sheet: &Sheet<'_>, [x0, y0, x1, y1]: [f64; 4]) -> Option<[P2; 4]> {
    Some([sheet.on([x0, y0])?, sheet.on([x1, y0])?, sheet.on([x0, y1])?, sheet.on([x1, y1])?])
}
/// The cut: its box; how far it goes either way and how high, m; how many m a point of it is; how far its ground's foot is under the spot, how high over it the ship's feet are shown, m.
struct Cut {
    at: [f64; 4],
    span: [f64; 2],
    each: f64,
    low: f64,
    feet: f64,
}
impl Cut {
    fn of(at: [f64; 4], shown: &Shown) -> Cut {
        let [_, tall, long] = outline(shown.craft);
        let each = 2.0 * ALONG * long / (at[2] - at[0]);
        let (low, high) = (LOW * each, (at[3] - at[1]) * each);
        // (Higher than its screen goes, at its top: its height is told on the band.)
        Cut { at, span: [ALONG * long, high], each, low, feet: shown.high.clamp(0.0, (high - low - 1.15 * tall).max(0.0)) }
    }
    /// So far ahead of the ship's middle and so high over the spot, m.
    fn on(&self, ahead: f64, up: f64) -> P2 {
        let [x0, y0, _, y1] = self.at;
        [x0 + (ahead + self.span[0]) / self.each, (y1 - (self.low + up) / self.each).clamp(y0 + 2.0, y1 - 1.0)]
    }
    /// The ground so far ahead of the ship's middle: how high over the spot's, m, whether it is the sea; none, not read.
    fn ground(r: &Relief, shown: &Shown, ahead: f64) -> Option<(f64, bool)> {
        let (here, [fx, fz]) = (r.height(shown.at)?, shown.ahead);
        r.ground([shown.at[0] + fx * ahead, shown.at[1] + fz * ahead]).map(|(h, sea)| (h - here, sea))
    }
    /// Its ground, bright along its top, gone down to its foot.
    fn laid(&self, h: &mut Hand<'_>, (r, shown): (&Relief, &Shown)) {
        let place = |i: usize| self.span[0] * (2.0 * i as f64 / (CUT - 1) as f64 - 1.0);
        let mut before = None;
        for ahead in (0..CUT).map(place) {
            let now = Cut::ground(r, shown, ahead).map(|(up, sea)| (self.on(ahead, up), sea));
            if let (Some((a, _)), Some((b, sea))) = (before, now) {
                let (colour, foot) = (if sea { WATER } else { CORAL }, self.at[3]);
                h.fade([a, [a[0], foot], b, [b[0], foot]], colour, [0.34, 0.03]);
                h.line(&[a, b], &Look::of(colour, 1.5).glow(3.0));
            }
            before = now;
        }
    }
    /// Dashed lines from the ship's two ends down to the ground under them, green where it may set down.
    fn drops(&self, h: &mut Hand<'_>, (r, shown): (&Relief, &Shown)) {
        let refused = matches!(shown.landing, Some(Landing::Refused(_)));
        let long = outline(shown.craft)[2];
        for ahead in [-0.45 * long, 0.45 * long] {
            let (feet, ground) = (self.on(ahead, self.feet), self.on(ahead, Cut::ground(r, shown, ahead).map_or(0.0, |g| g.0)));
            if ground[1] > feet[1] + 1.0 {
                h.line(&[feet, ground], &Look { dash: Some(([2.0, 3.0], 0.0)), ..Look::of(GILDED.print[usize::from(refused)], 1.0) });
            }
        }
    }
}
/// It on its screen, so far open; false, not all of it before the eye.
pub(super) fn laid(p: &mut Painter, sheet: &Sheet<'_>, (at, open): ([f64; 4], f64), (r, shown): (&Relief, &Shown), kept: &mut Kept) -> bool {
    let [map, side] = places(at, open);
    let (Some(on), Some(by)) = (corners(sheet, map), corners(sheet, side)) else { return false };
    let cut = Cut::of(side, shown);
    cut.laid(&mut Hand::new(p, sheet), (r, shown));
    let span = [HALF * SIDE * (map[2] - map[0]) / (map[3] - map[1]), HALF * SIDE];
    mapped(p, (Flat { corners: on, span }, &GILDED, Some(Aside { corners: by, span: cut.span, low: cut.low, feet: cut.feet })), (r, shown), kept);
    let h = &mut Hand::new(p, sheet);
    cut.drops(h, (r, shown));
    let x = side[0] - 0.5 * GAP;
    h.line(&[[x, side[1] + 5.0], [x, side[3] - 5.0]], &Look::of(GOLD, 1.0).op(0.5));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The map and the cut are in their screen, neither on the other, open or not; the ship is in the cut however high it is, higher the higher it is till it is at its top.
    #[test]
    fn it_never_leaves_its_screen() {
        let screen = [400.0, 300.0, 804.0, 425.0];
        for open in [0.0, 0.5, 1.0] {
            let screen = [screen[0], screen[1], screen[2], mix(screen[3], 527.0, open)];
            let [map, side] = places(screen, open);
            for b in [map, side] {
                assert!(b[0] >= screen[0] && b[1] >= screen[1] && b[2] <= screen[2] && b[3] <= screen[3] && b[2] > b[0] && b[3] > b[1], "{b:?}");
            }
            assert!(map[2] < side[0]);
            let mut was = f64::INFINITY;
            for high in [0.0, 5.0, 20.0, 300.0] {
                let shown = Shown { high, craft: sim::craft::Craft::Teltak, ..crate::hud_holo::tests::view(25.0).shown };
                let c = Cut::of(side, &shown);
                let ([_, feet], [_, top]) = (c.on(0.0, c.feet), c.on(0.0, c.feet + outline(shown.craft)[1]));
                assert!(top >= side[1] && feet <= side[3] && feet <= was && top < feet, "{high} m: {top} to {feet} in {side:?}");
                was = feet;
            }
        }
    }
}
