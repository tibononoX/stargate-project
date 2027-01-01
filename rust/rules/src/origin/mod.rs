//! A gate's own point of origin, drawn from its address: each gate its own, as in the show: then no address holds it, and every gate reaches every other.
//! In a square 100 wide, a picture of something as cut in stone long ago: a body over the horizon, a bird, a gate, nails of cuneiform (`figures`, drawn
//! with `pen`), each drawn in many ways; one in three a few stars joined up, as the ring's 38 signs are (`stars`, `joined`). A special place's may be of what it is known for (`special`, drawn
//! by `places`), and the show's best known worlds have theirs picked by hand (`shown`). Which it is, is the gate's alone; how it is drawn is tried
//! again while it cannot be cut in stone (`clean`), while two pieces of it nearly touch (`crowd`), or while it is too like one of the 40 glyphs
//! (`glyphs`), any way round, or a cross with bent arms (`seen`). How it was settled: docs/GATE_PLAN.md, "Each gate's own point of origin".
mod built;
mod clean;
mod crowd;
mod figures;
mod glyphs;
mod joined;
mod kinds;
mod life;
mod pen;
mod places;
mod seen;
mod shown;
mod signs;
mod sky;
mod special;
mod stars;
mod stroke;

use std::f64::consts::PI;

use base::sums::{cos, sin};

pub use crowd::outline_of;
use pen::Pen;
use seen::Known;
pub use seen::{how_alike, is_bent_cross, like_glyphs};

/// A place in the symbol's square, 100 wide, y down.
pub type P = [f64; 2];
/// A piece of a symbol: its outline, and that of the hole in it.
pub type OriginShape = (Vec<P>, Option<Vec<P>>);

/// Too like one of the glyphs past this, as it stands (the 40 are as like one another, up to 0.83) and turned any way round, as on the ring.
pub const TOO_LIKE_UPRIGHT: f64 = 0.7;
pub const TOO_LIKE_ANY: f64 = 0.85;

/// A turn and a half turn rounded, as the stars' lines are drawn by.
#[allow(clippy::approx_constant)]
const ROUND: f64 = 6.283;
#[allow(clippy::approx_constant)]
const HALF: f64 = 3.14;

/// A draw's own run of numbers, from 0 to under 1 .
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
    /// A whole number from one to another, both among them.
    fn some(&mut self, from: f64, to: f64) -> f64 {
        from + (self.share() * (to - from + 1.0)).floor()
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.whole(of.len())]
    }
}

/// What a gate's own is a picture of.
enum Of {
    Stars,
    Joined,
    Figure(usize),
    /// What its world is known for.
    Place(special::Draw),
    /// Picked by hand, of one of the show's worlds.
    Shown(shown::Draw),
}
/// One in so many is of stars joined up, as the ring's 38 are (the owner, 2027-01-01: "we still have symbols looking close to the original ones, right?"),
/// half of them drawn by `stars`, half by `joined`.
const STARS: f64 = 1.0 / 3.0;
/// The gate whose own the show itself shows, and no glyph is: the Gamekeeper's world, a leaning cone of stripes.
const STRIPED: &str = "BkRFWX";
fn of(address: &str, seed: u32, world: u32) -> Of {
    if let Some((_, by_hand)) = shown::SHOWN.iter().find(|s| s.0 == address) {
        return Of::Shown(*by_hand);
    }
    if let Some(place) = special::told_of(world, &mut special::run(seed)) {
        return Of::Place(place);
    }
    let mut r = Chance((seed ^ 0x3c6e_f372).wrapping_mul(0x9e37_79b1));
    if r.under(STARS) { if r.under(0.5) { Of::Stars } else { Of::Joined } } else { Of::Figure(figures::picked(&mut r)) }
}
/// Its draw so many tries on, whatever it looks like; none: this try draws nothing.
fn draw(of: &Of, seed: u32, tries: u32) -> Option<Vec<OriginShape>> {
    let mut r = Chance((seed ^ 0x5bd1_e995 ^ tries.wrapping_mul(0x27d4_eb2f)).wrapping_mul(0x9e37_79b1));
    let mut pen = match of {
        Of::Stars => return stars::stars_of(&mut r),
        _ => Pen::new(&mut r, Chance((seed ^ tries).wrapping_mul(0x85eb_ca6b))),
    };
    match of {
        Of::Figure(which) => {
            let (name, figure, _) = figures::FIGURES[*which];
            figure(&mut pen, &mut r);
            let odds = match pen.many() {
                0..=2 => 0.6,
                3 | 4 => 0.3,
                _ => 0.06,
            };
            if name != "pairs" && r.under(odds) {
                pen.companion(&mut r);
            }
        }
        Of::Joined => joined::joined(&mut pen, &mut r),
        Of::Place(place) => place(&mut pen, &mut r),
        Of::Shown(by_hand) => {
            pen.lean = Some(0.0);
            by_hand(&mut pen);
        }
        Of::Stars => {}
    }
    let mut pieces = pen.shapes(if matches!(of, Of::Shown(_)) { 1.0 } else { r.one() });
    if pen.lean.is_none() && r.under(0.25) {
        let by = (r.pick(&[-14.0, -9.0, 9.0, 14.0]) * PI) / 180.0;
        pieces.iter_mut().for_each(|(shape, _)| *shape = turned(shape, by));
    }
    if crowd::crowded(&pieces) { None } else { Some(pieces.into_iter().map(|p| p.0).collect()) }
}
/// A shape turned so far, radians, about the square's middle.
fn turned((line, hole): &OriginShape, by: f64) -> OriginShape {
    let (c, s) = (cos(by), sin(by));
    let at = |p: &P| -> P { [50.0 + (p[0] - 50.0) * c - (p[1] - 50.0) * s, 50.0 + (p[0] - 50.0) * s + (p[1] - 50.0) * c] };
    (line.iter().map(at).collect(), hole.as_ref().map(|h| h.iter().map(at).collect()))
}
/// Its shapes turned so far, radians, about its middle.
pub fn turned_origin(shapes: &[OriginShape], by: f64) -> Vec<OriginShape> {
    shapes.iter().map(|s| turned(s, by)).collect()
}

/// The point of origin of the gate at this address, on the world of this seed, none but its own: its shapes (some thousandths of a second: whoever asks often keeps it). Empty:
/// none in a thousand tries, where today's fails.
pub fn origin_of(address: &str, world: u32) -> Vec<OriginShape> {
    let (seed, known) = (address_seed(address), Known::new());
    let of = of(address, seed, world);
    for tries in 0..1000 {
        let Some(shapes) = draw(&of, seed, tries) else { continue };
        if !clean::is_clean(&shapes) {
            continue;
        }
        // (The show's own is as it is: softened to be compared, its stripes run together.)
        if address == STRIPED {
            return shapes;
        }
        let look = seen::seen(&shapes);
        let too_like = seen::most_like(&look, &known.glyphs, TOO_LIKE_UPRIGHT) > TOO_LIKE_UPRIGHT;
        if too_like || seen::bent_cross(&known, &look) || seen::like_as(&known, &shapes, TOO_LIKE_ANY, &look).1 > TOO_LIKE_ANY {
            continue;
        }
        return shapes;
    }
    Vec::new()
}
/// Whether the sign of this gate tells of its world: of what it is known for, or of what the show tells of it.
pub fn tells_of_its_world(address: &str, world: u32) -> bool {
    matches!(of(address, address_seed(address), world), Of::Place(_) | Of::Shown(_))
}
/// The gates whose sign was picked by hand.
pub fn by_hand() -> impl Iterator<Item = &'static str> {
    shown::SHOWN.iter().map(|s| s.0)
}
/// A number of an address's own (FNV-1a).
pub fn address_seed(address: &str) -> u32 {
    address.encode_utf16().fold(0x811c_9dc5u32, |h, c| (h ^ u32::from(c)).wrapping_mul(0x0100_0193))
}
