//! The pages of a ship's display (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/ship-display.html; the owner, 2027-01-01: "reworking the right
//! "ship status" display and move the current settings tab over there"): how it stands, its systems (`deck.rs`), its settings (`settings.rs`), each by its sign beside the display's
//! title, turned as the list's own pages are. Called, it is on the first.
use super::super::hand::{Hand, Kind, Look, P2, Say, TAB};
use super::super::plates::{CREAM, GOLD, IVORY};
use super::super::sheet::ship_spine;
use super::super::tablet::{TITLE as HEAD, title};
use super::{State, TITLE};
use crate::hud_painter::{Align, GOLD as LINE, PALE};
use crate::hud_signs::Sign;

pub const STATUS: usize = 0;
pub const SYSTEMS: usize = 1;
pub const SETTINGS: usize = 2;
pub const PAGES: [&str; 3] = ["Status", "Systems", "Settings"];
/// The same over a screen of the HUD that stands in a cockpit.
const HEADS: [&str; 3] = ["STATUS", "SYSTEMS", "SETTINGS"];
/// How far apart their signs are; how far the last is from the display's title, from a screen's right end.
const APART: f64 = 30.0;
const OFF: f64 = 26.0;
const END: f64 = 20.0;

fn back(k: usize) -> f64 {
    APART * (PAGES.len() - 1 - k) as f64
}
/// Where a page's sign is on the glass; on a screen.
pub fn on_glass(k: usize) -> P2 {
    [ship_spine(TITLE) + 8.0 - TAB - 20.0 - OFF - back(k), TITLE - 5.0]
}
fn on_plate([_, y0, x1, _]: [f64; 4], k: usize) -> P2 {
    [x1 - END - back(k), y0 + 12.5]
}
/// The page whose sign is at a place of the glass; of a screen.
pub fn at([x, y]: P2) -> Option<usize> {
    (0..PAGES.len()).find(|k| (x - on_glass(*k)[0]).hypot(y - on_glass(*k)[1]) < 15.0)
}
pub fn at_plate(b: [f64; 4], [x, y]: P2) -> Option<usize> {
    (0..PAGES.len()).find(|k| y < b[1] + HEAD && (x - on_plate(b, *k)[0]).abs() < 0.5 * APART)
}
fn sign(h: &mut Hand<'_>, at: P2, k: usize, colour: [f32; 3], (size, op): (f64, f64)) {
    let look = Look::of(colour, 1.6).op(op).glow(4.0);
    match k {
        STATUS => h.sign(at, Sign::Gauge, &look, size),
        SYSTEMS => h.sign(at, Sign::Ship, &look, size),
        _ => h.mark(at, Kind::Gear, colour, size, (op, 4.0)),
    }
}
/// Their signs on the glass, the one it is on underlined, the one the cursor is on named.
pub fn glass(h: &mut Hand<'_>, s: &State) {
    for (k, name) in PAGES.iter().enumerate() {
        let ([x, y], on) = (on_glass(k), s.page == k);
        sign(h, [x, y], k, Hand::told(on), (1.25, if on { 1.0 } else { 0.6 }));
        if on {
            h.line(&[[x - 8.0, TITLE + 7.0], [x + 8.0, TITLE + 7.0]], &Look::of(LINE, 1.4).glow(3.0));
        }
        if s.tip == Some(k) {
            h.word([x, TITLE - 22.0], name, &Say::of(11.0, PALE).to(Align::Middle));
        }
    }
}
/// A screen's title: the page it is on, and their signs.
pub fn plate(h: &mut Hand<'_>, b: [f64; 4], s: &State, hand: bool) {
    title(h, b, HEADS[s.page], hand);
    for (k, name) in PAGES.iter().enumerate() {
        let ([x, y], on) = (on_plate(b, k), s.page == k);
        sign(h, [x, y], k, if on { GOLD } else { CREAM }, (1.15, if on || s.tip == Some(k) { 1.0 } else { 0.5 }));
        if on {
            h.line(&[[x - 9.0, b[1] + HEAD], [x + 9.0, b[1] + HEAD]], &Look::of(IVORY, 2.4).glow(5.0));
        }
        if s.tip == Some(k) {
            h.word([on_plate(b, 0)[0] - 16.0, y + 4.5], name, &Say::of(11.0, CREAM).to(Align::End));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each page's sign is under the cursor where it is, in both HUDs; turned from one to the next, none past the ends; called, it is on the first again.
    #[test]
    fn its_pages_are_turned_by_their_signs() {
        let b = [800.0, 480.0, 1204.0, 732.0];
        for k in 0..PAGES.len() {
            assert_eq!((at(on_glass(k)), at_plate(b, on_plate(b, k))), (Some(k), Some(k)));
        }
        let mut s = State::default();
        for (by, to) in [(-1, STATUS), (1, SYSTEMS), (1, SETTINGS), (1, SETTINGS), (-1, SYSTEMS)] {
            s.aside(by);
            assert_eq!(s.page, to);
        }
        s.called();
        assert_eq!(s.page, STATUS);
    }
}
