use base::sums::{acos, log, sin};

use crate::map::climate::wet_enough;
use crate::map::covers::QuickBiome::{self, *};
use crate::map::kit::KitNumbers;

/// Those of a map, in the order of the land's table.
const COVERS: [QuickBiome; 24] = [
    Ice,
    BareRock,
    Tundra,
    Taiga,
    Woods,
    Meadows,
    Steppe,
    Savanna,
    Jungle,
    Desert,
    Badlands,
    HighGround,
    LavaPlain,
    FrostBrokenStone,
    DriedSeaBed,
    SandSea,
    Beach,
    PolarDesert,
    ColdDesert,
    TussockMoor,
    EvergreenForest,
    Mediterranean,
    HeathAndMoor,
    TemperateRainforest,
];
const PLANTED: [QuickBiome; 12] = [Tundra, Taiga, Woods, Meadows, Steppe, Savanna, Jungle, TussockMoor, EvergreenForest, Mediterranean, HeathAndMoor, TemperateRainforest];

/// How far each border is told in, °C, m, the rain's doubling; and the hair by which a border is crossed.
const WARMTH: f64 = 1.5;
const HIGH: f64 = 300.0;
const DRY_HIGH: f64 = 150.0;
const HAIR: f64 = 1e-6;

/// All of it past a border, none before; half where a cell stands on it, as the map's rounded numbers often do.
fn side(m: f64) -> f64 {
    let t = 1f64.min(0f64.max((m + HAIR) / (2.0 * HAIR)));
    t * t * (3.0 - 2.0 * t)
}

/// A cell's climate: its summer's, its year's, its winter's warmth (°C), its rain over its dry edge and by itself (m), its growing season's warmth, what its
/// driest month lacks (mm), how mountainous it is, its rain's season; its height (m).
pub struct Here {
    pub summer: f64,
    pub half: f64,
    pub rain: f64,
    pub term: f64,
    pub driest: f64,
    pub belts: f64,
    pub above: f64,
}
/// The mean warmth of the part of a year warmer than what things grow from, °C.
fn growing(mean: f64, half: f64) -> f64 {
    const GROWS: f64 = 0.9;
    let a = 0.01f64.max(half.abs());
    let c = (GROWS - mean) / a;
    if c <= -1.0 {
        return mean;
    }
    if c >= 1.0 {
        return GROWS - 5.0;
    }
    let t0 = acos(c);
    mean + (a * sin(t0)) / t0
}

/// The shares as they are handed out, 32 bits each as today's are: on a border which of two has more hangs on it.
struct Shares {
    of: [f32; 24],
    rest: f64,
}
impl Shares {
    fn give(&mut self, to: QuickBiome, much: f64) {
        if let Some(k) = COVERS.iter().position(|c| *c == to) {
            self.of[k] = (f64::from(self.of[k]) + much) as f32;
        }
    }
    fn take(&mut self, to: QuickBiome, share: f64) {
        self.give(to, self.rest * share);
        self.rest *= 1.0 - share;
    }
}

/// The cover that has most of a cell, its borders unbroken; of two alike, the first in the land's table.
pub fn cover_at(h: &Here, kit: &KitNumbers) -> QuickBiome {
    let mut s = Shares { of: [0.0; 24], rest: 1.0 };
    if kit.no_water > 0.5 {
        dried(h, kit, &mut s)
    } else {
        wetted(h, &mut s)
    }
    if kit.no_plants > 0.5 {
        for p in PLANTED {
            let k = COVERS.iter().position(|c| *c == p).unwrap_or(0);
            let had = f64::from(std::mem::take(&mut s.of[k]));
            s.give(if matches!(p, Tundra | Taiga | TussockMoor) { FrostBrokenStone } else { Badlands }, had);
        }
    }
    let most = (1..24).fold(0, |most, k| if s.of[k] > s.of[most] { k } else { most });
    COVERS[most]
}
/// Without liquid water: its caps, its old seas' floors, its old high ground, its plains.
fn dried(h: &Here, kit: &KitNumbers, s: &mut Shares) {
    s.take(Ice, side((kit.caps - h.summer) / WARMTH));
    s.take(DriedSeaBed, side((kit.old_sea - h.above) / DRY_HIGH));
    s.take(HighGround, side((h.above - kit.high) / DRY_HIGH));
    s.take(LavaPlain, 1.0);
}
fn wetted(h: &Here, s: &mut Shares) {
    let warm = h.summer - h.half;
    let winter = warm - h.half;
    let edge = 0.02f64.max(0.02 * warm + h.term);
    let doubling = log(1.0 + 0.2);
    let lw = log(1e-6f64.max(h.rain / edge));
    s.take(Ice, side((-1.0 - h.summer) / WARMTH));
    let bare = side((3.0 - h.summer) / WARMTH);
    let polar = side((1100.0 - h.above) / HIGH);
    s.give(PolarDesert, s.rest * bare * polar);
    s.give(BareRock, s.rest * bare * (1.0 - polar));
    s.rest *= 1.0 - bare;
    let desert = side((log(0.5) - lw) / doubling);
    let sand = side((log(0.085) - lw) / doubling / 3.0);
    let cold = side((12.0 - warm) / WARMTH);
    s.give(SandSea, s.rest * desert * sand);
    s.give(ColdDesert, s.rest * desert * (1.0 - sand) * cold);
    s.give(Desert, s.rest * desert * (1.0 - sand) * (1.0 - cold));
    s.rest *= 1.0 - desert;
    let mass = 0.0065 * 300.0 * 1f64.min(0f64.max(h.belts));
    let forest = side(((growing(warm, h.half) + mass - 6.4) / WARMTH).min((lw - log(1.88)) / doubling));
    let rain = (h.rain / edge) * edge;
    let swing = h.summer - warm;
    let dry_summer = side((0.07 - h.term) / 0.02);
    let rain_dry = dry_summer * side((warm - 3.0) / WARMTH) * side((13.0 - warm) / WARMTH) * side((rain - 0.8) / 0.15);
    let rain_wet = side((rain - 1.5) / 0.15) * side((23.0 - h.summer) / WARMTH) * side((11.0 - swing) / WARMTH);
    let mild = side((winter - -3.0) / WARMTH) * side((18.0 - winter) / WARMTH) * side((h.summer - 17.0) / WARMTH) * side((lw - log(0.75)) / doubling);
    s.take(Mediterranean, dry_summer * mild * (1.0 - forest * rain_dry));
    if forest > 0.0 {
        let heath = side((9.0 - swing) / WARMTH) * side((16.5 - h.summer) / WARMTH) * side((warm - 3.0) / WARMTH) * side((rain - 0.9) / 0.15);
        let lacks = wet_enough(h.rain * 1000.0) - (h.rain * h.driest * 1000.0) / 12.0;
        let cloud = side((2.5 - swing) / WARMTH) * side((warm - 9.0) / WARMTH) * side((h.above - 900.0) / HIGH);
        forested(s, forest, &Wood { warm, winter, lacks, cloud, heath, soaked: 1.0 - (1.0 - rain_wet) * (1.0 - rain_dry) });
    }
    let cold8 = side((8.0 - h.summer) / WARMTH);
    let moor = side(6.0 - swing) * side(lw / doubling);
    s.give(TussockMoor, s.rest * cold8 * moor);
    s.give(Tundra, s.rest * cold8 * (1.0 - moor));
    s.rest *= 1.0 - cold8;
    let dry = side((-lw / doubling).max((winter - 18.0) / WARMTH));
    let hot = side((warm - 18.0) / WARMTH);
    s.give(Savanna, s.rest * dry * hot);
    s.give(Steppe, s.rest * dry * (1.0 - hot));
    s.give(Meadows, s.rest * (1.0 - dry));
}
/// A wood's climate: °C; mm its driest month lacks; how much of it is a cloud forest, a heath, a rainforest.
struct Wood {
    warm: f64,
    winter: f64,
    lacks: f64,
    cloud: f64,
    heath: f64,
    soaked: f64,
}
fn forested(s: &mut Shares, forest: f64, w: &Wood) {
    let r = s.rest * forest;
    let taiga = side((-1.0 - w.warm) / WARMTH);
    let tropical = side((w.winter - 18.0) / WARMTH);
    let jungle = side(-w.lacks / 10.0);
    let evergreen = side((w.winter - 4.0) / WARMTH);
    s.give(Taiga, r * taiga);
    s.give(Jungle, r * (1.0 - taiga) * tropical * jungle);
    s.give(Savanna, r * (1.0 - taiga) * tropical * (1.0 - jungle));
    let mut mild = r * (1.0 - taiga) * (1.0 - tropical);
    s.give(Woods, mild * w.cloud);
    mild *= 1.0 - w.cloud;
    s.give(HeathAndMoor, mild * w.heath);
    s.give(TemperateRainforest, mild * (1.0 - w.heath) * w.soaked);
    s.give(EvergreenForest, mild * (1.0 - w.heath) * (1.0 - w.soaked) * evergreen);
    s.give(Woods, mild * (1.0 - w.heath) * (1.0 - w.soaked) * (1.0 - evergreen));
    s.rest *= 1.0 - forest;
}
