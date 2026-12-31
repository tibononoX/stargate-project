//! The sea's waves as the processor knows them (docs/rust-plan/28-water, WA1): what raises them where the eye is (the wind, the room it has, the world's pull and
//! air, a swell from its windiest belt), how strong each size of them is, where the eye stands among them. The card makes them each frame from that
//! (`draw/src/waves.rs`, `draw/shaders/pass/sea_waves.wgsl`), as `world/rules/sea.wgsl` reads them.
use std::f64::consts::TAU;

use base::bytemuck::{Pod, Zeroable};
use rules::light::V3;
use rules::vec3::dot3;

use super::place::Chart;
use crate::map::ways::cross;
use crate::worlds::{Ground, Placed, Squares};

/// The four pictures' widths, m, and the longest and the shortest wave each holds: `SEA_WIDES_` and `SEA_ENDS_` of sea.wgsl. No width a whole number of another; six
/// waves of its longest across each but the first, so that none is one wave alone.
pub const WIDES: [f64; 4] = [1400.0, 260.0, 47.0, 8.6];
pub const ENDS: [f64; 5] = [700.0, 43.3, 7.8, 1.43, 0.134];
/// So many waves a side of each.
pub const SIDE: usize = 256;
/// The time in which all of them come round, s: sea.wgsl's `SEA_TIME_`.
pub const TIME: f64 = 600.0;

/// A wind sea by its wind (m/s over water, as the Earth's air would push), its room (m of water behind the wind) and its world's pull (m/s²): the longest it raises
/// (Pierson and Moskowitz; with little room the Shore Protection Manual's), how high (four times the heights' spread).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Raised {
    pub long: f64,
    pub high: f64,
    /// How steep its long waves are, then its short ones: the slopes' spread to each doubling by e of the size.
    steep: [f64; 2],
}
/// How far the slopes spread over a sea, all sizes together, by its wind (Cox and Munk 1954).
pub fn spread(wind: f64) -> f64 {
    0.003 + 0.00512 * wind
}
impl Raised {
    pub fn by(wind: f64, room: f64, pull: f64) -> Raised {
        let wind = wind.max(0.3);
        let unit = wind * wind / pull;
        let far = room / unit;
        let long = (0.013 * far.powf(2.0 / 3.0)).min(8.3);
        let high = (0.0016 * far.sqrt()).min(0.21);
        // (A spectrum of so steep waves down from its longest is that high: 6.17 is 2.5 (2 pi / 4)².)
        let steep = (6.17 * (high / long).powi(2)).min(0.012);
        Raised { long: long * unit, high: high * unit, steep: [steep, 0.1 * spread(wind)] }
    }
    /// The slopes' spread to each doubling by e of the wave number k (one over m).
    fn at(&self, k: f64) -> f64 {
        let over = k * self.long / TAU;
        let t = ((over.max(1e-9).ln() - 4f64.ln()) / 4f64.ln()).clamp(0.0, 1.0);
        let e = self.steep[0] + (self.steep[1] - self.steep[0]) * t * t * (3.0 - 2.0 * t);
        e * (-1.25 / (over * over)).exp()
    }
    /// The slopes' spread that a picture holds of it, its waves of so many a metre up.
    fn held(&self, c: usize, least: f64) -> f64 {
        let [from, to] = [least.max(TAU / ENDS[c]), TAU / ENDS[c + 1]].map(f64::ln);
        let step = (to - from) / 48.0;
        (0..48).map(|n| self.at((from + (f64::from(n) + 0.5) * step).exp()) * step).sum()
    }
    /// How high a picture's waves stand for how they lean, squared, m²: so much of the slopes' spread of a swell among the first's.
    fn tall(&self, c: usize, swell: Option<&Swell>) -> f64 {
        let [from, to] = [TAU / ENDS[c], TAU / ENDS[c + 1]].map(f64::ln);
        let step = (to - from) / 48.0;
        let mut sums = [0.0; 2];
        for k in (0..48).map(|n| (from + (f64::from(n) + 0.5) * step).exp()) {
            let much = self.at(k) * step;
            sums = [sums[0] + much, sums[1] + much / (k * k)];
        }
        if let Some(s) = swell {
            sums = [sums[0] + s.steep(), sums[1] + s.steep() * (s.long / TAU).powi(2)];
        }
        sums[1] / sums[0].max(1e-12)
    }
    /// How much of it is white by each picture's crests, `white` in all, how far each folds before it breaks, and the folds' spread of all the slopes' of its wind sea (`folded`). What breaks is an eighth as long as its longest wave, more
    /// or less (its crests run at some third of the longest's speed; at a quarter, the largest were white rafts 20 m wide); the last picture's are too short to hold any air.
    fn breaks(&self, pull: f64, white: f64) -> [[f64; 3]; 3] {
        let by = [0, 1, 2].map(|c| if self.held(c, 0.0) > 1e-6 { (-0.5 * (((ENDS[c] * ENDS[c + 1]).sqrt() / (0.12 * self.long)).ln() / 0.9).powi(2)).exp() } else { 0.0 });
        let all: f64 = by.iter().sum::<f64>().max(1e-9);
        [0, 1, 2].map(|c| {
            let much = white * by[c] / all;
            if much < 1e-5 {
                return [0.0, f64::from(NEVER), 0.0];
            }
            // (So much of it past the mark at once, and so often again at a place: how fast its waves rise and fall, by the folds they make.)
            let [from, to] = [TAU / ENDS[c], TAU / ENDS[c + 1]].map(f64::ln);
            let (mut folds, mut fast, mut held) = (0.0, 0.0, 0.0);
            for n in 0..48 {
                let k = (from + (f64::from(n) + 0.5) * (to - from) / 48.0).exp();
                let much = self.at(k) * folded(self.narrow(k));
                (folds, fast, held) = (folds + much, fast + much * pull * k, held + self.at(k));
            }
            let often = (fast / folds.max(1e-12)).sqrt() / TAU;
            let shown = |m: f64| 1.0 - (-(past(m) + often * LINGERS * (-0.5 * m * m).exp())).exp();
            let (mut low, mut high) = (-1.0, 6.0);
            for _ in 0..30 {
                let m = 0.5 * (low + high);
                if shown(m) > much { low = m } else { high = m }
            }
            [much, low - 0.5 * SOFT, folds / held.max(1e-12)]
        })
    }
    /// How narrowly its waves of the number k run with the wind: the longest most, the short ones nearly every way (Mitsuyasu and others 1975).
    fn narrow(&self, k: f64) -> f64 {
        (8.0 * (k * self.long / TAU).max(1.0).powf(-0.6)).max(1.2)
    }
}

/// How much of a field of many waves stands over m, its spread 1 (Abramowitz and Stegun, 26.2.17).
fn past(m: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.2316419 * m.abs());
    let over = (-0.5 * m * m).exp() / TAU.sqrt() * t * (0.319381530 + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429))));
    if m < 0.0 { 1.0 - over } else { over }
}

/// A swell, come from its world's windiest belt: the way it runs, a unit; its length, m; its height, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swell {
    pub to: V3,
    pub long: f64,
    pub high: f64,
}
impl Swell {
    /// Its slopes' spread: a height is four times the heights'.
    fn steep(&self) -> f64 {
        (self.high / 4.0 * TAU / self.long.max(1.0)).powi(2)
    }
}
/// How far its lengths spread round its own, as a share of it; how narrowly its ways do.
const SWELL_WIDE: f64 = 0.12;
const SWELL_NARROW: f64 = 40.0;
/// Of all the slopes there are over a sea, no more is told wave by wave: the rest is too fine at one's feet.
pub const HELD: f64 = 0.85;

/// What raises the waves where the eye is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Raising {
    /// The wind over open water, m/s, as the Earth's air would push; the way it blows to, a unit, in the gate's land's frame.
    pub wind: f64,
    pub to: V3,
    /// What of it its storms and its hour bring over what always blows there, in its map's frame, as told: m/s of its own air.
    pub storm: V3,
    /// How much sea it has behind it, m; how wide the lake is where the eye is, or was last.
    pub sea: f64,
    pub lake: f64,
    /// Whether the eye is by the lake, 1, or the sea, 0: which of them the pictures are made for. The other reads them by its own shares.
    pub on_lake: f64,
    pub swell: Swell,
}
impl Raising {
    /// Its sea, its lake.
    fn both(&self, pull: f64) -> [Raised; 2] {
        [Raised::by(self.wind, self.sea, pull), Raised::by(self.wind * sheltered(self.lake), self.lake, pull)]
    }
    /// The wind over the water the eye is by.
    fn over(&self) -> f64 {
        self.wind * (1.0 + (sheltered(self.lake) - 1.0) * self.on_lake)
    }
    /// What the pictures are made for: between the two as the eye goes from the one to the other.
    fn form(&self, pull: f64) -> Raised {
        let t = self.on_lake;
        Raised::by(self.over(), (self.sea.ln() + (self.lake.ln() - self.sea.ln()) * t).exp(), pull)
    }
    fn far(&self, was: &Raising) -> bool {
        let off = |a: f64, b: f64| (a - b).abs() > 0.005 * a.abs().max(b.abs());
        let turned = |a: V3, b: V3| dot3(a, b) < 1.0 - 2e-5;
        let gusts = (0..3).any(|k| (self.storm[k] - was.storm[k]).abs() > 0.05);
        gusts || off(self.wind, was.wind) || off(self.sea, was.sea) || off(self.lake, was.lake) || (self.on_lake - was.on_lake).abs() > 0.005 || off(self.swell.long, was.swell.long) || (self.swell.high - was.swell.high).abs() > 0.02 || turned(self.to, was.to) || turned(self.swell.to, was.swell.to)
    }
}
/// How much of the wind over open water a lake so wide has: its shores stand in its way (0.45 of it on any, before).
pub fn sheltered(wide: f64) -> f64 {
    (0.3 + 0.2 * (wide / 100.0).max(1.0).log10()).min(1.0)
}

/// What makes the waves on the card (`draw/shaders/pass/sea_waves.wgsl` `SeaAsk_`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Ask {
    /// Each picture's width, m; what makes its slopes' spread 1; the longest and the shortest of its waves, m.
    pub pictures: [[f32; 4]; 4],
    /// The wind's way on the sea's own chart; its longest wave, m; how steep its long ones are.
    pub wind: [f32; 4],
    /// The swell's way; its length, m; its slopes' spread.
    pub swell: [f32; 4],
    /// How steep its short ones are; the world's pull, m/s²; the time, a share of `TIME`.
    pub more: [f32; 3],
    pub seed: u32,
    /// How far each picture's surface folds, of its folds' spread, before it breaks white; `NEVER` where none does.
    pub marks: [f32; 4],
    /// How much of its white is left since the frame before; whether what was there is of another place, 1; free.
    pub foam: [f32; 4],
    /// What makes each picture's folds' spread 1.
    pub folds: [f32; 4],
}
/// Past any fold.
const NEVER: f32 = 99.0;
/// How long white stays where a crest broke, s: a third of it left after so long.
pub const LINGERS: f64 = 3.5;
/// Of its folds' spread, how much further than its mark a crest folds before it is all white.
const SOFT: f64 = 0.9;
/// No sea is whiter than this, whatever blows: past 28 m/s the law has it all white at 39, which nobody saw (Holthuijsen and others 2012: foam and streaks level off).
const WHITEST: f64 = 0.35;
/// How much of a sea is white by its wind, m/s (Monahan and O'Muircheartaigh 1980): none till its first crests break (3.4 m/s); seaWaves.wgsl's `seaWhite_`.
pub fn whitened(wind: f64) -> f64 {
    (3.84e-6 * wind.max(0.0).powf(3.41) * base::sums::smooth(3.4, 5.0, wind)).min(WHITEST)
}
/// What reads them (sea.wgsl `SeaTold_`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Told {
    /// From the eye's chart to the sea's own, and to the one it goes over to: turned by (cos, sin); how much of it is there.
    pub turns: [[f32; 4]; 2],
    /// Where the eye stands in each picture: how far across it, then how far in a cell of the net it is laid by; which cell.
    pub at: [[f32; 4]; 8],
    pub cells: [[i32; 4]; 8],
    /// The slopes' spread each picture has over the sea, and over a lake.
    pub sea: [f32; 4],
    pub lake: [f32; 4],
    /// Whether any are told; how hard its air pushes, the Earth's 1; how much of the wind a lake has; whether the eye is low enough to see one.
    pub world: [f32; 4],
    /// How much of the sea is white by the crests of each of the first three pictures, and by all: none, 0.
    pub white: [f32; 4],
    /// What the storms where the eye is add to the wind that always blows, in its map's frame, m/s; how long the edges of the finest of its moved top are, m.
    pub storm: [f32; 4],
    /// How high the waves of each picture stand for how they lean, m.
    pub tall: [f32; 4],
}

/// A chart the sea's waves are laid on, the same for whoever is there: its middle one of the places of a net over the planet, so that near it nothing is drawn out
/// (a thousandth of a thousandth at its edge), and a crest stands where it does for all.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Laid {
    place: [i32; 3],
    chart: Chart,
}
/// The net's places along a face's side: an odd number, so that a world's gate, a face's middle, is a place's.
const PLACES: i32 = 27;
/// Past its chart's edge by so much, m, the eye goes over to the next, over so long, s; at once from higher than so, m, whence no wave is seen by itself.
const PAST: f64 = 3000.0;
const OVER: f64 = 6.0;
const HIGH: f64 = 20_000.0;
fn place_of(way: V3) -> [i32; 3] {
    let face = (0..3).max_by(|a, b| way[*a].abs().total_cmp(&way[*b].abs())).unwrap_or(1);
    let m = way[face].abs();
    let along = |v: f64| ((((v / m).atan() / std::f64::consts::FRAC_PI_2 + 0.5) * f64::from(PLACES)).floor() as i32).clamp(0, PLACES - 1);
    [if way[face] < 0.0 { face as i32 + 3 } else { face as i32 }, along(way[(face + 1) % 3]), along(way[(face + 2) % 3])]
}
fn way_of([face, a, b]: [i32; 3]) -> V3 {
    let on = |v: i32| (((f64::from(v) + 0.5) / f64::from(PLACES) - 0.5) * std::f64::consts::FRAC_PI_2).tan();
    let (axis, mut out) = ((face % 3) as usize, [0.0; 3]);
    out[axis] = if face > 2 { -1.0 } else { 1.0 };
    (out[(axis + 1) % 3], out[(axis + 2) % 3]) = (on(a), on(b));
    unit(out)
}
fn unit(v: V3) -> V3 {
    let l = dot3(v, v).sqrt().max(1e-12);
    v.map(|c| c / l)
}
impl Laid {
    fn at(place: [i32; 3]) -> Laid {
        Laid { place, chart: Chart { turn: Chart::default().frame(way_of(place)), at_gate: false } }
    }
    fn off(&self, way: V3, radius: f64) -> f64 {
        base::sums::length(self.chart.flat(way, radius))
    }
}

/// Where a place lies on a picture and on its net, p over the picture's width: across it (0 to 1), then the net's cell and how far in it.
fn lies(p: [f64; 2]) -> ([f64; 4], [i32; 2]) {
    let net = [p[0] - p[1] / 3f64.sqrt(), 2.0 * p[1] / 3f64.sqrt()];
    let [i, j] = net.map(f64::floor);
    ([p[0].rem_euclid(1.0), p[1].rem_euclid(1.0), net[0] - i, net[1] - j], [i as i32, j as i32])
}
/// How far aside a cell's corner reads its picture (sea.wgsl `seaAside_`): the same numbers on the card.
fn aside([i, j]: [i32; 2], c: u32) -> [f64; 2] {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B1) ^ (j as u32).wrapping_mul(0x85EB_CA77) ^ c.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    [f64::from(h & 0xFFFF) / 65536.0, f64::from(h >> 16) / 65536.0]
}
/// How far on a wave is at the first (sea_waves.wgsl `begun`), a share of a turn.
fn begins([n, m]: [i32; 2], c: u32, seed: u32) -> f64 {
    let mut h = (n as u32).wrapping_mul(0x9E37_79B1) ^ (m as u32).wrapping_mul(0x85EB_CA77) ^ c.wrapping_add(seed.wrapping_mul(4)).wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    f64::from(h >> 8) / 16_777_216.0
}
/// How much of the waves runs off the wind's way by an angle of this cosine, so narrowly: 1 all round together.
fn runs(cos: f64, narrow: f64) -> f64 {
    0.2821 * (narrow + 0.318).sqrt() * (0.5 + 0.5 * cos).max(0.0).powf(narrow)
}
/// How much of the slopes' spread of waves so narrow folds the water along the wind, each by the fourth power of its angle's cosine: what breaks is a line along
/// its crest, and by waves of all ways alike it was a round spot.
fn folded(narrow: f64) -> f64 {
    (0..64).map(|n| (f64::from(n) + 0.5) / 64.0 * TAU).map(|a| runs(a.cos(), narrow) * a.cos().powi(8)).sum::<f64>() * TAU / 64.0
}
/// The slopes' spread of one wave of a picture before it is made 1 in all, its number k (x, z, one over m), by the pictures' own numbers.
fn spread_of(ask: &Ask, form: &Raised, c: usize, k: [f64; 2]) -> f64 {
    let much = k[0].hypot(k[1]);
    if much < TAU / ENDS[c] || much >= TAU / ENDS[c + 1] {
        return 0.0;
    }
    let cos = |w: [f32; 4]| (k[0] * f64::from(w[0]) + k[1] * f64::from(w[1])) / much;
    let off = (much * f64::from(ask.swell[2]) / TAU).ln() / SWELL_WIDE;
    let swell = f64::from(ask.swell[3]) * (-0.5 * off * off).exp() / (SWELL_WIDE * TAU.sqrt()) * runs(cos(ask.swell), SWELL_NARROW);
    let apart = TAU / WIDES[c];
    (form.at(much) * runs(cos(ask.wind), form.narrow(much)) + swell) * (apart / much).powi(2)
}
/// What of a world its waves go by: how far round it is, m; its pull, m/s²; how hard its air pushes, the Earth's 1; its seed.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub radius: f64,
    pub pull: f64,
    pub push: f64,
    pub seed: u32,
}
impl Body {
    fn of(place: &Placed) -> Body {
        Body { radius: place.globe.radius, pull: (place.mapped.facts.body.gravity * 9.81).max(0.2), push: pushes(place), seed: place.mapped.facts.seed }
    }
}
/// Of the first picture so many waves each way are summed one by one, a swell being but a few of them; the rest all round at once.
const ONE_BY_ONE: i32 = 16;

/// Seconds till what raises the waves has given way to what does now.
const EASES: f64 = 12.0;
/// The waves over a world, as one goes over it.
pub struct Waves {
    reader: Ground,
    laid: Option<Laid>,
    /// The one it goes over to, since when.
    next: Option<(Laid, f64)>,
    raising: Option<Raising>,
    /// By which the card was last told what makes them.
    was: Option<(Raising, [i32; 3])>,
    belt: Option<(f64, f64)>,
    lake: Lake,
    eye: V3,
    /// Its clock, s: the moment's own as the world is opened, so that a crest stands where it does for all who are there.
    time: Option<f64>,
    /// Since the beat before, s; whether it is elsewhere than then.
    since: f64,
    elsewhere: bool,
    pub ask: Ask,
    pub told: Told,
}
/// How wide a lake is: looked for a place a beat, round the eye, then every way from the water found.
#[derive(Default)]
struct Lake {
    step: usize,
    from: Option<[f64; 2]>,
    far: [f64; WAYS],
    ends: [bool; WAYS],
    wide: Option<f64>,
    /// Whether the last look found one.
    here: bool,
}
const WAYS: usize = 8;
const ROUND: [f64; 4] = [0.0, 25.0, 120.0, 500.0];
const OUT: [f64; 9] = [15.0, 40.0, 90.0, 180.0, 350.0, 700.0, 1400.0, 2800.0, 5600.0];
/// A lake not looked at yet, m.
const A_LAKE: f64 = 1500.0;
fn round(k: usize) -> [f64; 2] {
    let a = TAU * k as f64 / WAYS as f64;
    [a.cos(), a.sin()]
}
impl Lake {
    /// One place looked at; `water`: whether a lake's or a river's water stands so far off the eye's own place, none where the land is not there. Whether it is told.
    fn look(&mut self, water: &mut impl FnMut([f64; 2]) -> Option<bool>) -> bool {
        let Some(from) = self.from else {
            let (k, n) = (self.step / WAYS, self.step % WAYS);
            if k >= ROUND.len() {
                (self.step, self.here) = (0, false);
                return true;
            }
            let at = round(n).map(|c| c * ROUND[k]);
            if water(at) == Some(true) {
                (self.from, self.step, self.far, self.ends) = (Some(at), 0, [OUT[0]; WAYS], [false; WAYS]);
            } else {
                self.step += if k == 0 { WAYS } else { 1 };
            }
            return false;
        };
        while self.step < WAYS * OUT.len() {
            let (k, n) = (self.step / WAYS, self.step % WAYS);
            self.step += 1;
            if self.ends[n] {
                continue;
            }
            let at = round(n);
            if water([from[0] + at[0] * OUT[k], from[1] + at[1] * OUT[k]]) == Some(true) {
                self.far[n] = OUT[k];
            } else {
                self.ends[n] = true;
            }
            return false;
        }
        // (As wide as it is every way on the mean, there and back.)
        self.wide = Some(2.0 * self.far.iter().sum::<f64>() / WAYS as f64);
        (self.step, self.from, self.here) = (0, None, true);
        true
    }
}
/// How far over the map the sea is looked along, m, a step at a time.
const SEAS: [f64; 7] = [8e3, 2e4, 4e4, 8e4, 1.6e5, 3e5, 6e5];
/// So near, m, the land may still be where the sea begins.
const SHORE: f64 = 5e4;
/// How far water is drawn apart from its bed, m: still, and with waves as high as a man's hip and more. The second is short of where its moved top ends (`draw/src/waters.rs`).
pub const REACHES: [f64; 2] = [240.0, 700.0];
/// So far a storm's own wind has blown over the sea before it turns, m, however wide the sea is.
const STORMS: f64 = 3e5;
/// A sea so wide has a swell, none of it at the first, all at the second, m.
const SWELLS: [f64; 2] = [1.5e5, 4.5e5];
/// From so high, m, no wave is as wide as a pixel.
const NONE_FROM: f64 = 600_000.0;
/// The eye gone so far in a beat, m, is elsewhere: nothing is eased.
const ELSEWHERE: f64 = 20_000.0;

impl Waves {
    pub fn new(size: usize) -> Waves {
        Waves {
            reader: Ground::new(size),
            laid: None,
            next: None,
            raising: None,
            was: None,
            belt: None,
            lake: Lake::default(),
            eye: [0.0, 1.0, 0.0],
            time: None,
            since: 0.0,
            elsewhere: true,
            ask: Ask::default(),
            told: Told::default(),
        }
    }
    /// Those of a sea told outright, seen from the chart's middle: what a test holds the card to.
    pub fn told_outright(raising: Raising, body: Body, chart: &Chart, eye: V3, time: f64) -> Waves {
        let mut w = Waves::new(1);
        w.lay(eye, 0.0, body.radius, time, true);
        w.raising = Some(raising);
        w.tell(&body, chart, eye, time);
        w
    }
    /// All of it as it is there at the next beat, nothing eased, so many seconds into its clock: a picture's.
    pub fn afresh(&mut self, time: f64) {
        (self.raising, self.time) = (None, Some(time));
    }
    /// What raises them now.
    pub fn raising(&self) -> Option<&Raising> {
        self.raising.as_ref()
    }
    /// A beat of `since` s, at the world's moment `ms`, seen from `eye`, so high over the water, m; `lean`: its sun's (`Clock::lean`);
    /// `storm`: what its weather brings to its wind there (`AtEye::wind`).
    pub fn beat(&mut self, place: &Placed, (chart, eye, high): (&Chart, V3, f64), squares: &Squares, (lean, storm): (f64, V3), (ms, since): (f64, f64)) {
        if place.mapped.map.kit.no_water > 0.5 {
            return;
        }
        let time = self.time.map_or((ms / 1000.0).rem_euclid(TIME), |t| t + since);
        self.time = Some(time);
        let body = Body::of(place);
        let radius = body.radius;
        let gone = radius * dot3(self.eye, eye).clamp(-1.0, 1.0).acos();
        self.eye = eye;
        let anew = self.raising.is_none() || gone > ELSEWHERE;
        (self.since, self.elsewhere) = (since, anew);
        self.lay(eye, high, radius, time, anew);
        let reader = &mut self.reader;
        let mut water = |[x, z]: [f64; 2]| {
            let [a, b] = chart.flat(eye, radius);
            let way = chart.way([a + x, b + z], radius);
            reader.hold(place, way, |k| squares.get(k)).then(|| reader.here(place, way)).map(|h| h.water > 0.0 && !h.sea)
        };
        if high < HIGH {
            if anew {
                self.lake = Lake::default();
                while !self.lake.look(&mut water) {}
            } else {
                self.lake.look(&mut water);
            }
        }
        let now = self.raised(place, &body, eye, (lean, storm));
        let was = self.raising.unwrap_or(now);
        let t = if anew { 1.0 } else { 1.0 - (-since / EASES).exp() };
        let to = |a: f64, b: f64| a + (b - a) * t;
        // (Lengths by their logarithm: a pond and an ocean are ten thousand apart.)
        let by = |a: f64, b: f64| to(a.ln(), b.ln()).exp();
        let turned = |a: V3, b: V3| unit(core::array::from_fn(|k| to(a[k], b[k])));
        self.raising = Some(Raising {
            wind: to(was.wind, now.wind),
            to: turned(was.to, now.to),
            storm: core::array::from_fn(|k| to(was.storm[k], now.storm[k])),
            sea: by(was.sea, now.sea),
            lake: by(was.lake, now.lake),
            on_lake: to(was.on_lake, now.on_lake),
            swell: Swell { to: turned(was.swell.to, now.swell.to), long: by(was.swell.long, now.swell.long), high: to(was.swell.high, now.swell.high) },
        });
        self.tell(&body, chart, eye, time);
        self.told.world[3] = f32::from(high < NONE_FROM);
        // (The finest edges of its moved top: a quarter of a metre, twice that from each time as high, 100 m the first.)
        self.told.storm[3] = (0.25 * (high.max(1.0) / 100.0).log2().floor().max(0.0).exp2()) as f32;
    }
    /// The chart its waves lie on: the nearest of the net's, held till another is nearer by `PAST`.
    fn lay(&mut self, eye: V3, high: f64, radius: f64, time: f64, anew: bool) {
        let near = place_of(eye);
        let there = self.laid.filter(|_| !anew).unwrap_or_else(|| Laid::at(near));
        self.laid = Some(there);
        if anew {
            self.next = None;
        }
        if let Some((next, since)) = self.next {
            if time - since >= OVER || high > HIGH {
                (self.laid, self.next) = (Some(next), None);
            }
        } else if near != there.place {
            let next = Laid::at(near);
            if there.off(eye, radius) > next.off(eye, radius) + PAST {
                self.next = Some((next, time));
            }
        }
    }
    /// What raises them there now.
    fn raised(&mut self, place: &Placed, body: &Body, eye: V3, (lean, storm): (f64, V3)) -> Raising {
        let Body { radius, pull, push, .. } = *body;
        let on_map = place.globe.to_map(eye);
        let w = crate::weather::wind_over_sea(&place.numbers, on_map, lean);
        // (What a storm brings is told as it blows over the ground there: over water it is as much stronger as the wind that always blows is.)
        let over = (w.speed / place.wind(on_map, lean).speed.max(1e-3)).clamp(1.0, 2.0);
        let storm = storm.map(|v| v * over);
        let (blows, speed) = stormed(w.to, w.speed, storm);
        let to = unit(place.globe.from_map(blows));
        // (Its map's sea upwind, and in a fan either side: the wind has blown over that much of it.)
        let across = cross(eye, to);
        let far = [-0.7f64, -0.35, 0.0, 0.35, 0.7].map(|a| {
            let way: V3 = core::array::from_fn(|k| -to[k] * a.cos() + across[k] * a.sin());
            let on = |m: f64| -> V3 { core::array::from_fn(|k| eye[k] * (m / radius).cos() + way[k] * (m / radius).sin()) };
            let mut sea = 4e3;
            for m in SEAS {
                if place.high(on(m)) <= 0.0 {
                    sea = m;
                } else if m > SHORE || sea > 4e3 {
                    break;
                }
            }
            sea
        });
        let sea = far.iter().sum::<f64>() / far.len() as f64;
        let wide = if sea >= SEAS[SEAS.len() - 2] { 1e7 } else { sea };
        let wide = room_of(wide, dot3(storm, storm).sqrt() / speed.max(0.1));
        let (north, strong) = *self.belt.get_or_insert_with(|| windiest(place));
        let strong = strong * push;
        // (From its belt on this half of the planet: away from it, and half the way the wind blows.)
        let pole = place.globe.from_map([0.0, 1.0, 0.0]);
        let up = dot3(pole, eye);
        let away = if up.abs() > north { up.signum() } else { -up.signum() };
        let north_: V3 = core::array::from_fn(|k| pole[k] - eye[k] * up);
        let swell = Swell {
            to: unit(core::array::from_fn(|k| north_[k] * away + 0.5 * to[k] + 1e-6 * across[k])),
            long: ((10.0 + 0.5 * (strong - 8.0).clamp(0.0, 8.0)).powi(2) * 9.81 * 9.81 / pull / TAU).min(420.0),
            high: 0.07 * strong * strong / pull * base::sums::smooth(SWELLS[0], SWELLS[1], sea),
        };
        let on_lake = f64::from(self.lake.here && place.high(eye) > 0.0);
        Raising { wind: speed * push, to, storm, sea: wide, lake: self.lake.wide.unwrap_or(A_LAKE), on_lake, swell }
    }
    /// What the card is told.
    fn tell(&mut self, body: &Body, chart: &Chart, eye: V3, time: f64) {
        let (Some(r), Some(laid)) = (self.raising, self.laid) else { return };
        let Body { radius, pull, push, seed } = *body;
        let going = self.next.map(|(l, since)| (l, base::sums::smooth(0.0, OVER, time - since)));
        let own = chart.frame(eye);
        for (n, on) in [Some((laid, 1.0 - going.map_or(0.0, |g| g.1))), going].into_iter().enumerate() {
            let Some((laid, much)) = on else {
                self.told.turns[n] = [0.0; 4];
                continue;
            };
            let there = laid.chart.frame(eye);
            self.told.turns[n] = [dot3(own[0], there[0]) as f32, dot3(own[0], there[2]) as f32, much as f32, 0.0];
            let at = laid.chart.flat(eye, radius);
            for (c, wide) in WIDES.into_iter().enumerate() {
                let (lies, cell) = lies(at.map(|v| v / wide));
                self.told.at[4 * n + c] = lies.map(|v| v as f32);
                self.told.cells[4 * n + c] = [cell[0], cell[1], 0, 0];
            }
        }
        self.ask.more[2] = (time.rem_euclid(TIME) / TIME) as f32;
        self.ask.foam = [(-self.since / LINGERS).exp() as f32, f32::from(self.elsewhere), 0.0, 0.0];
        if self.was.is_some_and(|(was, on)| on == laid.place && !r.far(&was)) {
            return;
        }
        self.was = Some((r, laid.place));
        let there = laid.chart.frame(eye);
        let on = |v: V3| [dot3(v, there[0]) as f32, dot3(v, there[2]) as f32];
        let ([wx, wz], [sx, sz], form) = (on(r.to), on(r.swell.to), r.form(pull));
        self.ask.wind = [wx, wz, form.long as f32, form.steep[0] as f32];
        self.ask.swell = [sx, sz, r.swell.long as f32, r.swell.steep() as f32];
        (self.ask.more[0], self.ask.more[1], self.ask.seed) = (form.steep[1] as f32, pull as f32, seed);
        for (c, wide) in WIDES.into_iter().enumerate() {
            let apart = TAU / wide;
            let one_by_one = |n: i32| (-ONE_BY_ONE..=ONE_BY_ONE).filter(move |m| n * n + m * m <= ONE_BY_ONE * ONE_BY_ONE).map(move |m| [n, m]);
            let all = if c == 0 {
                let few: f64 = (-ONE_BY_ONE..=ONE_BY_ONE).flat_map(one_by_one).map(|k| spread_of(&self.ask, &form, c, k.map(|n| f64::from(n) * apart))).sum();
                few + form.held(c, (f64::from(ONE_BY_ONE) + 0.5) * apart)
            } else {
                form.held(c, 0.0)
            };
            self.ask.pictures[c] = [wide as f32, (1.0 / all.max(1e-9)) as f32, ENDS[c] as f32, ENDS[c + 1] as f32];
        }
        let white = whitened(r.over());
        let breaks = form.breaks(pull, white);
        self.ask.marks = [breaks[0][1] as f32, breaks[1][1] as f32, breaks[2][1] as f32, NEVER];
        // (Of a picture's leanings, 1 in all, a swell's are a part: it folds none.)
        for (c, of) in breaks.iter().enumerate() {
            let own = of[2] * form.held(c, 0.0) * f64::from(self.ask.pictures[c][1]);
            self.ask.folds[c] = if own > 1e-9 { own.powf(-0.5) as f32 } else { 0.0 };
        }
        self.told.white = [breaks[0][0] as f32, breaks[1][0] as f32, breaks[2][0] as f32, if white > 1e-5 { white as f32 } else { 0.0 }];
        let shares = r.both(pull).map(|of| core::array::from_fn::<f64, 4, _>(|c| of.held(c, 0.0)));
        let capped = |s: [f64; 4], wind: f64| {
            let by = (HELD * spread(wind) / s.iter().sum::<f64>().max(1e-9)).min(1.0);
            s.map(|v| (v * by) as f32)
        };
        let [mut sea, lake] = shares;
        sea[0] += r.swell.steep();
        let much = sheltered(r.lake);
        (self.told.sea, self.told.lake) = (capped(sea, r.wind), capped(lake, r.wind * much));
        self.told.world = [1.0, push as f32, much as f32, 1.0];
        (self.told.storm[0], self.told.storm[1], self.told.storm[2]) = (r.storm[0] as f32, r.storm[1] as f32, r.storm[2] as f32);
        self.told.tall = core::array::from_fn(|c| form.tall(c, (c == 0).then_some(&r.swell)).sqrt() as f32);
    }

    /// How high its waves are, four times their heights' spread, m, where the eye is.
    pub fn high_there(&self) -> f64 {
        let lake = self.raising.map_or(0.0, |r| r.on_lake);
        let of = |c: usize| (f64::from(self.told.sea[c]) * (1.0 - lake) + f64::from(self.told.lake[c]) * lake) * f64::from(self.told.tall[c]).powi(2);
        4.0 * (0..4).map(of).sum::<f64>().sqrt()
    }
    /// How far off the eye the water is drawn by itself, moved by them, m: the further the higher they are, no further than still water from where none is seen to stand up.
    pub fn reach(&self, high: f64) -> f64 {
        let smooth = base::sums::smooth;
        REACHES[0] + (REACHES[1] - REACHES[0]) * smooth(0.1, 0.8, self.high_there()) * (1.0 - smooth(200.0, 700.0, high))
    }

    /// The waves of its pictures that make the most of the sea's height, so many of them, as they stand: for what floats on it, and to hold the card to.
    pub fn strongest(&self, most: usize) -> Vec<Wave> {
        let Some(form) = self.raising.map(|r| r.form(f64::from(self.ask.more[1]))) else { return Vec::new() };
        let mut all: Vec<Wave> = Vec::new();
        for c in 0..WIDES.len() {
            let apart = TAU / WIDES[c];
            for [n, m] in (-63..64).flat_map(|n| (-63..64).map(move |m| [n, m])) {
                let k = [n, m].map(|v| f64::from(v) * apart);
                let steep = spread_of(&self.ask, &form, c, k) * f64::from(self.ask.pictures[c][1]) * f64::from(self.told.sea[c]);
                if steep > 0.0 {
                    let much = k[0].hypot(k[1]);
                    let turns = ((f64::from(self.ask.more[1]) * much).sqrt() * TIME / TAU).round();
                    all.push(Wave { picture: c, number: [n, m], high: (2.0 * steep).sqrt() / much, late: begins([n, m], c as u32, self.ask.seed) - turns * f64::from(self.ask.more[2]) });
                }
            }
        }
        all.sort_by(|a, b| b.high.total_cmp(&a.high));
        all.truncate(most);
        all
    }
    /// How high the sea stands over its level so far off the eye, m along its chart, by those of its waves; `drawn`: as the card reads it, straight from one of its
    /// pictures' points to the next, which takes up to a twelfth off the shortest wave of each.
    pub fn high(&self, waves: &[Wave], [x, z]: [f64; 2], drawn: bool) -> f64 {
        let mut high = 0.0;
        for n in 0..2 {
            let [c, s, much, _] = self.told.turns[n].map(f64::from);
            if much <= 0.0 {
                continue;
            }
            for (k, wide) in WIDES.into_iter().enumerate() {
                let p = [(c * x - s * z) / wide, (s * x + c * z) / wide];
                let (at, cell) = (self.told.at[4 * n + k].map(f64::from), self.told.cells[4 * n + k]);
                let corners = corners([at[2] + p[0] - p[1] / 3f64.sqrt(), at[3] + 2.0 * p[1] / 3f64.sqrt()]);
                let all = corners.iter().map(|c| c.1 * c.1).sum::<f64>().sqrt();
                for ([i, j], w) in corners.into_iter().filter(|c| c.1 > 0.0) {
                    let by = aside([cell[0].wrapping_add(i), cell[1].wrapping_add(j)], k as u32);
                    let on = [at[0] + p[0] + by[0], at[1] + p[1] + by[1]];
                    let there = |on: [f64; 2]| {
                        let one = |v: &Wave| v.high * (TAU * (f64::from(v.number[0]) * on[0] + f64::from(v.number[1]) * on[1] + v.late)).cos();
                        waves.iter().filter(|v| v.picture == k).map(one).sum::<f64>()
                    };
                    let stands = if drawn {
                        let [a, b] = on.map(|v| v * SIDE as f64);
                        let (u, v) = (a - a.floor(), b - b.floor());
                        let point = |i: f64, j: f64| there([(a.floor() + i) / SIDE as f64, (b.floor() + j) / SIDE as f64]);
                        (1.0 - v) * ((1.0 - u) * point(0.0, 0.0) + u * point(1.0, 0.0)) + v * ((1.0 - u) * point(0.0, 1.0) + u * point(1.0, 1.0))
                    } else {
                        there(on)
                    };
                    high += much.sqrt() * w / all * stands;
                }
            }
        }
        high
    }
}
/// One wave of a picture: how many times it comes across it, along x and z; how high, m; how far on it is, a share of a turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wave {
    pub picture: usize,
    pub number: [i32; 2],
    pub high: f64,
    late: f64,
}
/// The three corners of the net's triangle a place lies in, from its cell, and how much each of their pictures is read there (sea.wgsl `seaCorners_`).
fn corners(net: [f64; 2]) -> [([i32; 2], f64); 3] {
    let [i, j] = net.map(f64::floor);
    let (u, v, at) = (net[0] - i, net[1] - j, [i as i32, j as i32]);
    let over = u + v > 1.0;
    let first = if over { ([at[0] + 1, at[1] + 1], u + v - 1.0) } else { (at, 1.0 - u - v) };
    let [a, b] = if over { [1.0 - v, 1.0 - u] } else { [u, v] };
    [first, ([at[0] + 1, at[1]], a), ([at[0], at[1] + 1], b)].map(|(c, w)| (c, (w - APART).max(0.0)))
}
/// How far a corner's picture reaches short of the others': the more, the fewer are read at a place, and the closer one gives way to the next.
const APART: f64 = 0.25;
/// The wind that always blows (`to`, a unit; m/s) with a storm's: the way it blows to, how fast.
fn stormed(to: V3, speed: f64, storm: V3) -> (V3, f64) {
    let all: V3 = core::array::from_fn(|k| to[k] * speed + storm[k]);
    let much = dot3(all, all).sqrt();
    if much > 0.1 { (unit(all), much) } else { (to, much) }
}
/// How much room a wind has over a sea so wide, so much of it a storm's: the more, the more its sea is as young as one.
fn room_of(wide: f64, storms: f64) -> f64 {
    let young = base::sums::smooth(0.1, 0.6, storms);
    (wide.ln() + (wide.min(STORMS).ln() - wide.ln()) * young).exp()
}
/// How hard its air pushes, the Earth's 1: by its weight, whose root goes with the wind that raises as much.
fn pushes(place: &Placed) -> f64 {
    let env = &place.mapped.facts.env;
    let heavy = env.atmosphere.pressure * 1e5 * rules::environment::mean_molar_mass(&env.atmosphere) / 1000.0 / (8.314 * (rules::environment::surface_temperature(env) + 273.15).max(60.0));
    (heavy / 1.2).sqrt()
}
/// Its windiest belt over the sea: how far north or south of its equator (the sine), how fast it blows, m/s.
fn windiest(place: &Placed) -> (f64, f64) {
    let blows = |s: f64, a: f64| {
        let c = (1.0 - s * s).sqrt();
        crate::weather::wind_over_sea(&place.numbers, [c * a.cos(), s, c * a.sin()], 0.0).speed
    };
    let of = |k: i32| {
        let s = f64::from(k) / 20.0;
        (s, (0..6).map(|a| blows(s, f64::from(a) + 0.3) + blows(-s, f64::from(a) + 0.3)).sum::<f64>() / 12.0)
    };
    (0..20).map(of).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0.7, 8.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: V3 = [0.0, 1.0, 0.0];
    fn sea(wind: f64, room: f64) -> Waves {
        let swell = Swell { to: [1.0, 0.0, 0.0], long: 150.0, high: 0.0 };
        let raising = Raising { wind, to: unit([1.0, 0.0, 0.4]), storm: [0.0; 3], sea: room, lake: 1000.0, on_lake: 0.0, swell };
        Waves::told_outright(raising, Body { radius: 6.371e6, pull: 9.81, push: 1.0, seed: 7 }, &Chart::default(), UP, 100.0)
    }

    /// As high as a wind raises the open sea, once it has blown long enough: 0.21 U²/g (Pierson and Moskowitz 1964).
    #[test]
    fn a_sea_is_as_high_as_its_wind_raises_it() {
        for wind in [5.0, 10.0, 20.0] {
            let w = sea(wind, 1e7);
            let spread = w.strongest(usize::MAX).iter().map(|v| v.high * v.high / 2.0).sum::<f64>().sqrt();
            let rule = 0.21 * wind * wind / 9.81 / 4.0;
            assert!((spread / rule - 1.0).abs() < 0.1, "{wind} m/s: {spread:.3} m, not {rule:.3}");
        }
    }
    /// A storm raises the sea, and turns it its own way; but no higher than it has blown far enough for: 7 to 10 m at 30 m/s, where such a wind over an ocean for days gives 19.
    #[test]
    fn a_storm_raises_the_sea() {
        let (to, speed) = stormed([1.0, 0.0, 0.0], 8.0, [0.0, 0.0, -29.0]);
        assert!((speed - 30.1).abs() < 0.1 && to[2] < -0.9, "{to:?} {speed}");
        let high = |wind: f64, storms: f64| Raised::by(wind, room_of(1e7, storms), 9.81).high;
        assert!((7.0..10.0).contains(&high(speed, 29.0 / speed)), "{} m", high(speed, 29.0 / speed));
        assert!((high(8.0, 0.0) - 0.21 * 64.0 / 9.81).abs() < 0.01 && high(12.0, 0.4) > 1.5 * high(8.0, 0.0));
        assert!(room_of(2e4, 1.0) < 2.001e4, "a bay is no wider for it");
        assert_eq!(whitened(45.0), whitened(60.0));
    }
    /// With little room behind it a wind raises less: a pond under a lake under a sea, each shorter and lower.
    #[test]
    fn the_less_room_the_lower_and_the_shorter() {
        let of = |room: f64| Raised::by(8.0 * sheltered(room), room, 9.81);
        let all = [100.0, 2_000.0, 50_000.0, 1e7].map(of);
        assert!(all.windows(2).all(|w| w[0].long < 0.7 * w[1].long && w[0].high < 0.6 * w[1].high), "{all:?}");
        let light = Raised::by(8.0, 1e7, 0.4 * 9.81);
        assert!(light.high > 2.4 * all[3].high && light.long > 2.4 * all[3].long, "less pull, higher and longer");
    }
    /// A crest stands where it does whatever the chart the eye has, laid anew each 1,500 m, and whoever looks.
    #[test]
    fn a_crest_stands_where_it_does_for_all() {
        let gate = Chart::default();
        let body = Body { radius: 6.371e6, pull: 9.81, push: 1.0, seed: 7 };
        let raising = *sea(9.0, 1e6).raising().expect("told");
        let [a, b] = [[2_000.0, 500.0], [2_900.0, -300.0]].map(|at| gate.way(at, body.radius));
        let anew = Chart { turn: gate.frame(b), at_gate: false };
        let (one, other) = (Waves::told_outright(raising, body, &gate, a, 33.0), Waves::told_outright(raising, body, &anew, b, 33.0));
        let (w, v) = (one.strongest(usize::MAX), other.strongest(usize::MAX));
        for k in 0..40 {
            let at = [2_400.0 + 13.0 * f64::from(k), 100.0 - 7.0 * f64::from(k)];
            let way = gate.way(at, body.radius);
            let from = |chart: &Chart, eye: V3| {
                let (p, e) = (chart.flat(way, body.radius), chart.flat(eye, body.radius));
                [p[0] - e[0], p[1] - e[1]]
            };
            let (p, q) = (one.high(&w, from(&gate, a), false), other.high(&v, from(&anew, b), false));
            assert!((p - q).abs() < 0.02, "{at:?}: {p} and {q}");
        }
    }
    /// No white under the wind that breaks the first crests; more by a stronger one, from longer waves.
    #[test]
    fn a_sea_whitens_with_its_wind() {
        assert_eq!(sea(3.0, 1e7).told.white, [0.0; 4]);
        let [light, fresh, gale] = [6.0, 11.0, 20.0].map(|wind| sea(wind, 1e7).told.white);
        assert!((fresh[3] - 0.0136).abs() < 0.001 && light[3] < 0.2 * fresh[3] && gale[3] > 6.0 * fresh[3], "{light:?} {fresh:?} {gale:?}");
        assert!(light[2] > light[1] && fresh[1] > fresh[2] && gale[0] > gale[2], "{light:?} {fresh:?} {gale:?}");
        assert!((fresh[..3].iter().sum::<f32>() / fresh[3] - 1.0).abs() < 0.01);
        assert!((past(1.0) - 0.158655).abs() < 1e-5 && (past(-1.0) - 0.841345).abs() < 1e-5);
    }
    /// The card's own numbers (seaWaves.wgsl) are these.
    #[test]
    fn the_pictures_are_as_wide_as_their_reader_has_them() {
        let text = include_str!("../../rules/seaWaves.wgsl");
        let of = |name: &str| -> Vec<f64> {
            let line = text.lines().find(|l| l.starts_with(&format!("const {name}:"))).and_then(|l| l.rsplit('(').next()).expect("its line");
            line.trim_end_matches(");").split(',').map(|n| n.trim().parse().expect("a number")).collect()
        };
        assert_eq!((of("SEA_WIDES_"), of("SEA_ENDS_")), (WIDES.to_vec(), ENDS[..4].to_vec()));
        assert!(text.contains(&format!("const SEA_APART_: f32 = {APART};")) && text.contains(&format!("min(1.0, {HELD} * spread")));
    }
}
