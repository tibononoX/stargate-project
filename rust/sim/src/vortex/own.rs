//! One opening's or closing's own look, a little another each time, and whom its vortex catches.
use base::stream::Stream;
use base::sums::{cos, length, power, sin, sqrt};
use std::f64::consts::PI;

use super::disc::OFF;
use super::plume::{Widths, radius_at, reach_at, width_at};
use super::{VortexParams, clamp01};

numbers! {
    /// One opening's vortex as it is made: its length, its head's radius, its neck's (m), its billows' depth (m) and size, its tones and edge; how wide
    /// it is at each of its moments; its base, where it leaves the event horizon; the bubbles on its column; its foam and spray, how pointed its head
    /// is, how uneven it is all along, its spikes.
    Shape {
        length, head, neck, lumps, lump_size, streaks, blue, frayed, fabric, merge, patches, detail, sparkle, fineness, flow,
        width_burst, width_out, width_back, width_in,
        base_wide, base_long, base_curve, base_blend,
        body_bulge, body_cover, body_size, body_base, body_speed,
        head_long, uneven, foam_depth, foam_size, foam_blue, foam_light, foam_run, foam_steel, foam_top, foam_soft, foam_front, spray, spray_thick, spray_fine,
        crests, crests_size, crests_lean, crests_torn, crests_end,
        spiky, spiky_sharp, spiky_size, spiky_lean, spiky_down, spiky_torn, spiky_when,
    }
}
impl Shape {
    pub const fn widths(&self) -> Widths {
        Widths { burst: self.width_burst, out: self.width_out, back: self.width_back, into: self.width_in }
    }
}

/// One opening's or closing's own look: the vortex's shape; the way its tip leans (m, right and up); the foam's pieces (how fine); which side of the
/// ring goes first (radians); the disc's middle for it (where the last hole fills, or the first tears, in its radius) and how `long` that hole is
/// (1 round, less longer); `seed`, its own foam and billows, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Own {
    pub shape: Shape,
    pub lean: [f64; 2],
    pub patch: f64,
    pub side: f64,
    pub middle: [f64; 2],
    pub long: f64,
    pub seed: f64,
}

/// How it looks besides, not tuned: its length, its head's radius, its neck's, how far it may lean (m).
const SHAPE_LENGTH: f64 = 5.4;
const SHAPE_HEAD: f64 = 2.25;
const SHAPE_NECK: f64 = 1.7;
const SHAPE_LEAN: f64 = 0.3;
/// The disc's foam: how fine, how far from the sides it closes in.
const FOAM_PATCH: f64 = 3.2;
const FOAM_SIDES: f64 = 0.6;
/// How much each may differ from the next (its length and its head: how much less than the most).
const VARIES_LENGTH: f64 = 0.1;
const VARIES_HEAD: f64 = 0.08;
const VARIES_NECK: f64 = 0.1;
const VARIES_LUMPS: f64 = 0.18;
const VARIES_LUMP_SIZE: f64 = 0.16;

fn swing(random: &mut Stream) -> f64 {
    2.0 * random.share() - 1.0
}
/// That of the one begun at `at` (server time, ms).
pub fn own_of(at: f64, p: &VortexParams) -> Own {
    let mut random = Stream::new(((if at.is_finite() { at } else { 0.0 }).floor().abs() % 2_147_483_647.0) as u32, 811);
    let seed = random.share();
    // (The left or the right first, more or less level, as in the show.)
    let side = (if random.share() < 0.5 { 0.0 } else { PI }) + 0.75 * swing(&mut random);
    let off = OFF * sqrt(random.share());
    let about = 2.0 * PI * random.share();
    // How spiky this one is, from none to all that is set.
    let spikes = 1.0 - p.spiky_varies * Stream::new((seed * 2_147_483_646.0).floor() as u32, 977).share();
    let shape = Shape {
        length: SHAPE_LENGTH * p.length * sqrt(p.size) * (1.0 - VARIES_LENGTH * random.share()),
        head: SHAPE_HEAD * p.size * (1.0 - VARIES_HEAD * random.share()),
        neck: SHAPE_NECK * p.neck * f64::min(1.2, p.size) * (1.0 + VARIES_NECK * swing(&mut random)),
        lumps: 1.2 * p.billows * (1.0 + VARIES_LUMPS * swing(&mut random)),
        lump_size: 1.7 * (1.0 + VARIES_LUMP_SIZE * swing(&mut random)),
        streaks: p.streaks,
        blue: clamp01(p.blue + 0.05 * swing(&mut random)),
        frayed: p.frayed,
        fabric: p.fabric,
        merge: p.merge,
        patches: p.patches,
        detail: p.detail,
        sparkle: p.sparkle,
        fineness: p.fineness,
        flow: p.flow,
        width_burst: p.width_burst,
        width_out: p.width_out,
        width_back: p.width_back,
        width_in: p.width_in,
        base_wide: p.base_wide,
        base_long: p.base_long,
        base_curve: p.base_curve,
        base_blend: p.base_blend,
        body_bulge: p.body_bulge,
        body_cover: p.body_cover,
        body_size: p.body_size,
        body_base: p.body_base,
        body_speed: p.body_speed,
        head_long: p.head_long,
        uneven: p.uneven,
        foam_depth: p.foam_depth,
        foam_size: p.foam_size,
        foam_blue: p.foam_blue,
        foam_light: p.foam_light,
        foam_run: p.foam_run,
        foam_steel: p.foam_steel,
        foam_top: p.foam_top,
        foam_soft: p.foam_soft,
        foam_front: p.foam_front,
        spray: p.spray,
        spray_thick: p.spray_thick,
        spray_fine: p.spray_fine,
        crests: p.crests * spikes,
        crests_size: p.crests_size,
        crests_lean: p.crests_lean,
        crests_torn: p.crests_torn,
        crests_end: p.crests_end,
        spiky: p.spiky * spikes,
        spiky_sharp: p.spiky_sharp,
        spiky_size: p.spiky_size,
        spiky_lean: p.spiky_lean,
        spiky_down: p.spiky_down,
        spiky_torn: p.spiky_torn,
        spiky_when: p.spiky_when,
    };
    // (It leans to either side, and up more than down: below is the ground.)
    let lean = [SHAPE_LEAN * swing(&mut random), SHAPE_LEAN * (random.share() - 0.12)];
    let patch = FOAM_PATCH * (1.0 + 0.25 * swing(&mut random));
    let long = f64::max(0.2, 1.0 - FOAM_SIDES * (1.0 + 0.3 * swing(&mut random)));
    Own { shape, lean, patch, side, middle: [off * cos(about), off * sin(about)], long, seed }
}
/// How long the hole is that the white closes in on, for an opening's own `long`, coming this much from two sides.
pub fn sided(long: f64, sides: f64) -> f64 {
    f64::max(0.08, 1.0 - ((1.0 - long) * sides) / FOAM_SIDES)
}
fn widest(p: &VortexParams) -> f64 {
    f64::max(f64::max(f64::max(f64::max(1.0, p.width_burst), p.width_out), p.width_back), p.width_in)
}
/// The biggest one may be, for its layer to have room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roomiest {
    pub length: f64,
    pub head: f64,
    pub neck: f64,
    pub lumps: f64,
    pub lean: f64,
}
pub fn roomiest(p: &VortexParams) -> Roomiest {
    Roomiest {
        length: SHAPE_LENGTH * p.length * sqrt(p.size),
        head: SHAPE_HEAD * p.size * widest(p),
        neck: SHAPE_NECK * p.neck * f64::min(1.2, p.size) * (1.0 + VARIES_NECK) * widest(p),
        lumps: 1.2 * p.billows * (1.0 + VARIES_LUMPS),
        lean: SHAPE_LEAN,
    }
}
/// Its middle `z` m out, from the gate's: how much of the lean.
pub fn leant(z: f64, length: f64) -> f64 {
    power(f64::max(0.0, z) / length, 1.4)
}

/// How much of its width kills (its edges are foam), and how much of his height he is caught by, m over his feet.
const CORE: f64 = 0.85;
const BODY: [f64; 2] = [0.2, 1.65];
/// Whether the vortex has him: his feet at `at` (m: right, up, out of the gate), the gate's middle `centre` m over the ground, `ms` into its opening.
/// In the ring itself too; not behind it.
pub fn caught(at: [f64; 3], centre: f64, ms: f64, own: &Own) -> bool {
    let (p, [x, y, z]) = (&own.shape, at);
    let reach = reach_at(ms, p.length);
    if reach <= 0.0 || z < -0.6 || z > reach - 0.2 {
        return false;
    }
    let k = leant(z, p.length);
    let middle = centre + k * own.lean[1];
    let near = f64::min(y + BODY[1], f64::max(y + BODY[0], middle));
    length([x - k * own.lean[0], near - middle])
        < CORE * f64::max(if z < 0.5 { p.neck } else { 0.0 }, radius_at(reach - f64::max(0.0, z), p.head, p.neck, p.head_long, width_at(ms, &p.widths())))
}

/// Under the sea it comes less far (the water holds it), and its bubbles rise for a while after, ms.
const SEA_LENGTH: f64 = 0.6;
pub(crate) const BUBBLES: f64 = 2900.0;
pub fn in_sea(own: &Own, sea: bool) -> Own {
    if sea { Own { shape: Shape { length: own.shape.length * SEA_LENGTH, ..own.shape }, ..*own } } else { *own }
}
