//! A gate's own point of origin, drawn from its address (today's shared `origin.ts`): each gate its own, in the glyphs' own style, as in the show: then no
//! address holds it, and every gate reaches every other. In a square 100 wide: of the 40, 27 are of one piece, of one to four strokes, lopsided, leaning,
//! uneven in thickness, their ends flared: a few stars joined up. So a path that bends, an arc, a path with a branch, a loop with a tail, a line broken, a
//! long ring, two side by side, a frame as a bone, wedges alone (`stars`); one in six has a small piece apart; one in twenty-five is of a rarer kind, more
//! of a picture (`parts`). Drawn again while too like one of the 40 (`glyphs`), any way round, or a cross with bent arms (`seen`), or while it cannot be
//! cut in stone (`clean`). How it was settled: docs/point-of-origin/. The same number, the same symbol, to the bit as today's.
//! (Not here: today's `originPath`, the symbol as an SVG path, which only the page's DHD draws.)
mod clean;
mod glyphs;
mod kinds;
mod parts;
mod seen;
mod stars;
mod stroke;

use base::sums::{cos, sin};

pub use seen::{is_bent_cross, like_glyphs};

/// A place in the symbol's square, 100 wide, y down.
pub type P = [f64; 2];
/// A piece of a symbol: its outline, and that of the hole in it.
pub type OriginShape = (Vec<P>, Option<Vec<P>>);

/// Too like one of the glyphs past this, as it stands (the 40 are as like one another, up to 0.83) and turned any way round, as on the ring.
pub const TOO_LIKE_UPRIGHT: f64 = 0.7;
pub const TOO_LIKE_ANY: f64 = 0.85;

/// A turn and a half turn as today's has them, rounded: kept, or the symbols would be others.
#[allow(clippy::approx_constant)]
const ROUND: f64 = 6.283;
#[allow(clippy::approx_constant)]
const HALF: f64 = 3.14;

/// A draw's own run of numbers, from 0 to under 1 (today's, in `draw`).
struct Chance(u32);
impl Chance {
    fn share(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let a = self.0;
        let mut t = (a ^ (a >> 15)).wrapping_mul(a | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
    /// A whole number under so many.
    fn whole(&mut self, many: usize) -> usize {
        (self.share() * many as f64).floor() as usize
    }
    fn under(&mut self, odds: f64) -> bool {
        self.share() < odds
    }
    fn between(&mut self, a: f64, b: f64) -> f64 {
        a + self.share() * (b - a)
    }
    /// One way or the other: -1 or 1.
    fn one(&mut self) -> f64 {
        if self.share() < 0.5 { -1.0 } else { 1.0 }
    }
    fn near(&mut self, v: f64, by: f64) -> f64 {
        v + (self.share() - 0.5) * 2.0 * by
    }
    /// A whole number from one to another, both among them.
    fn some(&mut self, from: f64, to: f64) -> f64 {
        from + (self.share() * (to - from + 1.0)).floor()
    }
}

/// Its draw so many tries on, whatever it looks like.
fn draw(seed: u32, tries: u32) -> Vec<OriginShape> {
    let mut r = Chance((seed ^ 0x5bd1_e995 ^ tries.wrapping_mul(0x27d4_eb2f)).wrapping_mul(0x9e37_79b1));
    let common = if r.under(1.0 / 25.0) { None } else { stars::stars_of(&mut r) };
    common.unwrap_or_else(|| parts::parts_of(&mut r))
}
/// Its shapes turned so far, radians, about its middle.
pub fn turned_origin(shapes: &[OriginShape], by: f64) -> Vec<OriginShape> {
    let (c, s) = (cos(by), sin(by));
    let at = |p: &P| -> P { [50.0 + (p[0] - 50.0) * c - (p[1] - 50.0) * s, 50.0 + (p[0] - 50.0) * s + (p[1] - 50.0) * c] };
    shapes.iter().map(|(line, hole)| (line.iter().map(at).collect(), hole.as_ref().map(|h| h.iter().map(at).collect()))).collect()
}

/// The point of origin of the gate at this address, none but its own: its shapes (some thousandths of a second: whoever asks often keeps it). Empty:
/// none in a thousand tries, where today's fails.
pub fn origin_of(address: &str) -> Vec<OriginShape> {
    let (seed, known) = (address_seed(address), seen::Known::new());
    for tries in 0..1000 {
        let shapes = draw(seed, tries);
        // (The cheapest to tell first.)
        let look = seen::seen(&shapes);
        let too_like = seen::most_like(&look, &known.glyphs, TOO_LIKE_UPRIGHT) > TOO_LIKE_UPRIGHT;
        if too_like || seen::bent_cross(&known, &look) || !clean::is_clean(&shapes) || seen::like_as(&known, &shapes, TOO_LIKE_ANY, &look).1 > TOO_LIKE_ANY {
            continue;
        }
        return shapes;
    }
    Vec::new()
}
/// A number of an address's own (FNV-1a).
pub fn address_seed(address: &str) -> u32 {
    address.encode_utf16().fold(0x811c_9dc5u32, |h, c| (h ^ u32::from(c)).wrapping_mul(0x0100_0193))
}
