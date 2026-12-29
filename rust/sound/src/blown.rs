//! What the wind blows through, voice by voice, each side of the ear by its own cover. A voice is its numbers (`Nature`), by name: a file holds them,
//! a proposition's or one saved over these (`own.rs`).
//! A plant sounds in two ways (Fégeant 1999, Bolin 2009, whose numbers the web game's `lib/ambience/plants.ts` was made from): its leaves touch, thousands of small knocks and scrapes, in bunches as a branch trembles and an eddy sweeps the crown; and the air sheds whirls
//! off its needles, twigs and stems, whose pitch is 0.2 times the wind's speed over their thickness, so it climbs with each gust. Sand, a rock's edge and a
//! gully are told in the same numbers.
use rules::environment::Season;

use crate::beds::{DISTS, Of, Patch, Ring, Water, side_of};
use crate::dsp::{Biquad, Kind, Noise, smooth};
use crate::mixer::STREAMS;
use crate::turbulence::{Eddies, torn};

/// What the wind has to play on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Through {
    Needles,
    BroadLeaves,
    /// A leafless wood's twigs.
    BareTwigs,
    /// Leathery leaves that never fall: a rainforest's, an olive's.
    HardLeaves,
    Reeds,
    /// Dry grass in tufts: a steppe's, a savanna's.
    StiffGrass,
    /// Soft green grass.
    Meadow,
    Heather,
    /// Grains blown along the ground, from some 6 m/s on.
    Sand,
    /// Bare rock's edges, whistling; a gully's hollow, moaning at its own notes.
    Edges,
    Gully,
}
impl Through {
    /// As a file names it.
    pub fn name(self) -> &'static str {
        match self {
            Through::Needles => "needles",
            Through::BroadLeaves => "broad leaves",
            Through::BareTwigs => "bare twigs",
            Through::HardLeaves => "hard leaves",
            Through::Reeds => "reeds",
            Through::StiffGrass => "stiff grass",
            Through::Meadow => "soft grass",
            Through::Heather => "heather",
            Through::Sand => "blown sand",
            Through::Edges => "rock edges",
            Through::Gully => "a gully",
        }
    }
    /// Broad leaves fall for the winter: their twigs are left.
    pub fn in_season(self, season: Option<Season>) -> Through {
        if self == Through::BroadLeaves && season == Some(Season::Winter) { Through::BareTwigs } else { self }
    }
}
pub const ALL: [Through; 11] = [
    Through::Needles,
    Through::BroadLeaves,
    Through::BareTwigs,
    Through::HardLeaves,
    Through::Reeds,
    Through::StiffGrass,
    Through::Meadow,
    Through::Heather,
    Through::Sand,
    Through::Edges,
    Through::Gully,
];

use Through::{BroadLeaves, Edges, Gully, HardLeaves, Heather, Meadow, Needles, Reeds, Sand, StiffGrass};
/// What each of the land's covers gives the wind (`covers::COVERS`, in its order); none: nothing but the ground.
pub const OF_COVERS: [Option<Through>; 32] = [
    None,
    Some(Edges),
    Some(Heather),
    Some(Needles),
    Some(BroadLeaves),
    Some(Meadow),
    Some(StiffGrass),
    Some(StiffGrass),
    Some(HardLeaves),
    Some(Sand),
    Some(Gully),
    Some(Meadow),
    Some(Edges),
    Some(Edges),
    None,
    Some(Sand),
    Some(Sand),
    None,
    Some(Sand),
    Some(StiffGrass),
    Some(HardLeaves),
    Some(HardLeaves),
    Some(Heather),
    Some(Needles),
    Some(Reeds),
    Some(BroadLeaves),
    Some(Meadow),
    Some(HardLeaves),
    Some(StiffGrass),
    Some(BroadLeaves),
    Some(Edges),
    Some(BroadLeaves),
];
/// What a tree is heard by that stands on land of such a voice: a wood's is its own; where grass, heather, reeds or stone speak, what grows alone there.
pub fn of_a_tree(t: Through) -> Through {
    match t {
        Needles | BroadLeaves | Through::BareTwigs | HardLeaves => t,
        StiffGrass | Sand => HardLeaves,
        Heather | Edges | Gully => Needles,
        Reeds | Meadow => BroadLeaves,
    }
}
/// What there is of it at a place, its cover's own voice and how much, 0 to 1.
pub fn at(p: &Patch) -> Option<(Through, f32)> {
    let Of::Cover(c) = p.of else { return None };
    let t = OF_COVERS.get(usize::from(c)).copied().flatten()?;
    // (The ground's own: as much of it as there is a meadow's grass, and none under water: a beach's sea blows no sand.)
    let much = if matches!(t, Sand | Edges | Gully) { if p.water == Water::Dry { 0.3 } else { 0.0 } } else { p.trees + 0.3 * p.grass };
    Some((t, much))
}
/// How much of what is there is heard. Grass lies low under the ear, and its hiss with it: on a plain as recorded what lies over 4 kHz is some 20 dB under the wind's body. As loud as reeds
/// it was a hiss over all.
pub fn heard(t: Through, much: f32, p: &Patch) -> f32 {
    match t {
        StiffGrass | Meadow => p.trees + 0.1 * (much - p.trees),
        Heather => p.trees + 0.2 * (much - p.trees),
        _ => much,
    }
}
/// The one voice of most of the land near; none where nothing speaks.
pub fn most(r: &Ring) -> Option<Through> {
    let mut sums = [0.0f32; ALL.len()];
    for (p, far) in r.all() {
        if let Some((t, much)) = at(p) {
            sums[ALL.iter().position(|o| *o == t).unwrap_or(0)] += much * (-far / 60.0).exp();
        }
    }
    let k = (0..ALL.len()).max_by(|a, b| sums[*a].total_cmp(&sums[*b]))?;
    (sums[k] > 0.0).then_some(ALL[k])
}

/// How much of each there is on each of the four sides, nearer more; what is over the ear a part of each.
pub fn by_sides(r: &Ring, season: Option<Season>) -> [[f32; ALL.len()]; STREAMS] {
    let mut sums = [[0.0f32; ALL.len()]; STREAMS];
    let mut add = |sides: std::ops::Range<usize>, p: &Patch, k: f32| {
        if let Some((t, much)) = at(p) {
            let of = ALL.iter().position(|o| *o == t.in_season(season)).unwrap_or(0);
            sums[sides].iter_mut().for_each(|s| s[of] += much * k);
        }
    };
    add(0..STREAMS, &r.here, 1.0);
    for (k, row) in r.out.iter().enumerate() {
        let s = side_of(k);
        row.iter().zip(DISTS).for_each(|(p, far)| add(s..s + 1, p, 0.4 * (-far / 60.0).exp()));
    }
    sums
}
/// What a side speaks with: the most of it, or what it spoke with till another is well over it (at an edge it does not go to and fro).
pub fn speaks(sums: &[f32; ALL.len()], was: Option<Through>) -> Option<Through> {
    let of = |t: Through| ALL.iter().position(|o| *o == t).map_or(0.0, |k| sums[k]);
    let k = (0..ALL.len()).max_by(|a, b| sums[*a].total_cmp(&sums[*b]))?;
    match was {
        Some(w) if sums[k] < 1.4 * of(w) || sums[k] <= 0.0 => Some(w),
        _ => (sums[k] > 0.0).then_some(ALL[k]),
    }
}

/// Its leaves' touch: their band, Hz; how long each lasts, s; how much of it scrapes, 0 to 1; how many a second in a wind; how fast a branch trembles, Hz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    pub band: (f32, f32),
    pub lasts: (f32, f32),
    pub scrape: f32,
    pub many: f32,
    pub trembles: (f32, f32),
}
const STILL: Touch = Touch { band: (1000.0, 6000.0), lasts: (0.001, 0.001), scrape: 0.0, many: 0.0, trembles: (1.0, 1.0) };
/// What sheds the whirls, mm thick; how narrow their band; how loud against the leaves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sough {
    pub mm: (f32, f32),
    pub q: f32,
    pub share: f32,
}
const NO_SOUGH: Sough = Sough { mm: (1.0, 1.0), q: 1.0, share: 0.0 };
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nature {
    /// The wind it starts in, m/s.
    pub from: f32,
    pub touch: Option<Touch>,
    pub sough: Option<Sough>,
    /// What brings it to the level today's leaves have (`tests/blown.rs`).
    pub k: f32,
}
/// A number of a voice as a file has it: its name, between what it may be, whether it is two numbers, lowest first.
type Named = (&'static str, [f64; 2], bool);
const FROM: Named = ("from m/s", [0.0, 15.0], false);
const BAND: Named = ("touch Hz", [50.0, 18_000.0], true);
const LASTS: Named = ("touch ms", [0.02, 50.0], true);
const SCRAPE: Named = ("scrapes", [0.0, 1.0], false);
const MANY: Named = ("touches a second", [0.0, 40_000.0], false);
const TREMBLES: Named = ("trembles Hz", [0.1, 30.0], true);
const THICK: Named = ("whirls off mm", [0.2, 60.0], true);
const NARROW: Named = ("whirls narrow", [0.2, 40.0], false);
const SHARE: Named = ("whirls", [0.0, 60.0], false);
const LEVEL: Named = ("level", [0.0, 10.0], false);
impl Nature {
    /// Its numbers by name, as a file holds them: those of its touch, those of its whirls, where it has them.
    pub fn numbers(&self) -> Vec<(&'static str, Vec<f64>)> {
        // (A single's decimal, not its tail as a double: 0.6, not 0.6000000238.)
        let one = |v: f32| vec![v.to_string().parse().unwrap_or(f64::from(v))];
        let two = |(a, b): (f32, f32)| [one(a), one(b)].concat();
        let mut all = vec![(FROM.0, one(self.from))];
        if let Some(t) = self.touch {
            let ms = [t.lasts.0, t.lasts.1].map(|s| (1e6 * s).round() / 1000.0);
            let ms = (ms[0], ms[1]);
            all.extend([(BAND.0, two(t.band)), (LASTS.0, two(ms)), (SCRAPE.0, one(t.scrape)), (MANY.0, one(t.many)), (TREMBLES.0, two(t.trembles))]);
        }
        if let Some(s) = self.sough {
            all.extend([(THICK.0, two(s.mm)), (NARROW.0, one(s.q)), (SHARE.0, one(s.share))]);
        }
        all.push((LEVEL.0, one(self.k)));
        all
    }
    /// One of them another; none: no such number, or not one it may be.
    pub fn with(self, name: &str, v: &[f64]) -> Option<Nature> {
        let (_, ends, range) = [FROM, BAND, LASTS, SCRAPE, MANY, TREMBLES, THICK, NARROW, SHARE, LEVEL].into_iter().find(|n| n.0 == name)?;
        let fits = v.len() == if range { 2 } else { 1 } && v.iter().all(|x| (ends[0]..=ends[1]).contains(x)) && v[0] <= v[v.len() - 1];
        if !fits {
            return None;
        }
        let (a, both) = (v[0] as f32, (v[0] as f32, v[v.len() - 1] as f32));
        let (mut t, mut s) = (self.touch.unwrap_or(STILL), self.sough.unwrap_or(NO_SOUGH));
        let mut to = self;
        match name {
            n if n == FROM.0 => to.from = a,
            n if n == LEVEL.0 => to.k = a,
            n if n == BAND.0 => t.band = both,
            n if n == LASTS.0 => t.lasts = (both.0 / 1000.0, both.1 / 1000.0),
            n if n == SCRAPE.0 => t.scrape = a,
            n if n == MANY.0 => t.many = a,
            n if n == TREMBLES.0 => t.trembles = both,
            n if n == THICK.0 => s.mm = both,
            n if n == NARROW.0 => s.q = a,
            _ => s.share = a,
        }
        (to.touch, to.sough) = ((t != STILL).then_some(t), (s != NO_SOUGH).then_some(s));
        Some(to)
    }
}
/// Each voice's numbers, in `ALL`'s order.
pub type Voices = [Nature; ALL.len()];
/// As they are proposed here.
pub const VOICES: Voices = {
    let mut all = [nature(Through::Needles); ALL.len()];
    let mut k = 0;
    while k < ALL.len() {
        all[k] = nature(ALL[k]);
        k += 1;
    }
    all
};
const fn touch(band: (f32, f32), lasts: (f32, f32), scrape: f32, many: f32, trembles: (f32, f32)) -> Option<Touch> {
    Some(Touch { band, lasts, scrape, many, trembles })
}
const fn sough(mm: (f32, f32), q: f32, share: f32) -> Option<Sough> {
    Some(Sough { mm, q, share })
}
pub const fn nature(t: Through) -> Nature {
    match t {
        Through::Needles => Nature { from: 0.6, touch: touch((2600.0, 8000.0), (0.0003, 0.001), 0.8, 450.0, (0.6, 1.5)), sough: sough((1.6, 3.4), 0.45, 40.0), k: 0.037 },
        Through::BroadLeaves => Nature { from: 0.8, touch: touch((1300.0, 6500.0), (0.0004, 0.0015), 0.35, 2600.0, (3.0, 6.0)), sough: sough((1.6, 4.0), 0.45, 2.2), k: 0.51 },
        Through::BareTwigs => Nature { from: 3.0, touch: touch((900.0, 5000.0), (0.0004, 0.001), 0.1, 45.0, (1.0, 3.0)), sough: sough((2.5, 6.0), 2.2, 4.0), k: 0.395 },
        Through::HardLeaves => Nature { from: 1.5, touch: touch((750.0, 5500.0), (0.0005, 0.0018), 0.2, 1700.0, (2.0, 4.5)), sough: sough((1.8, 4.5), 0.45, 2.2), k: 0.588 },
        Through::Reeds => Nature { from: 1.2, touch: touch((900.0, 9000.0), (0.0004, 0.0014), 0.6, 2200.0, (1.0, 2.5)), sough: sough((2.0, 4.0), 1.0, 0.6), k: 0.808 },
        Through::StiffGrass => Nature { from: 1.0, touch: touch((2600.0, 12000.0), (0.0002, 0.0007), 0.5, 2200.0, (3.0, 8.0)), sough: sough((0.8, 1.6), 0.7, 0.6), k: 0.87 },
        Through::Meadow => Nature { from: 1.2, touch: touch((2500.0, 9000.0), (0.0004, 0.0012), 0.75, 1500.0, (1.5, 4.0)), sough: sough((1.2, 2.2), 0.6, 0.5), k: 0.92 },
        Through::Heather => Nature { from: 2.0, touch: touch((3000.0, 9000.0), (0.0002, 0.0008), 0.5, 600.0, (4.0, 9.0)), sough: sough((0.6, 1.2), 1.0, 1.5), k: 0.48 },
        // (Grains strike one another and the ground: finer, shorter, far more of them; a guess, by reasoning.)
        Through::Sand => Nature { from: 5.5, touch: touch((4500.0, 14000.0), (0.000_08, 0.0003), 0.9, 14_000.0, (0.3, 1.2)), sough: None, k: 0.89 },
        // (An edge some centimetres thick, a hollow some metres long: low, narrow.)
        Through::Edges => Nature { from: 3.0, touch: None, sough: sough((3.0, 7.0), 9.0, 1.0), k: 2.0 },
        Through::Gully => Nature { from: 2.0, touch: None, sough: sough((8.0, 14.0), 5.0, 1.0), k: 2.6 },
    }
}

/// The wind through one kind of thing, on one side.
#[derive(Clone, Copy, Debug)]
pub struct Blown {
    nature: Nature,
    pub speed: f32,
    /// The gust that goes by here now, times that (none told, 0: its own); as it is followed.
    pub passing: f32,
    follows: f32,
    noise: Noise,
    /// How the air comes and goes through it.
    air: Eddies,
    branches: [Branch; BRANCHES],
    /// Its leaves' touches, dying away: the quick ones, the longer.
    env: [f32; 2],
    /// How loud its whirls were as the last block ended.
    was: f32,
    knock: [Biquad; 2],
    scrape: [Biquad; 2],
    sough: [Biquad; 2],
    dulls: Biquad,
    mm: f32,
}
/// m/s at which a gale has all of it going.
const GALE: f32 = 22.0;
/// How much of its leaves are going in this wind: a branch here and there in a light air, all of them in a wind.
fn going(from: f32, v: f32) -> f32 {
    ((v - from) / 6.8).clamp(0.0, 1.0)
}
/// Hz: the whirls' pitch off something so thick, mm.
pub fn pitch(speed: f32, mm: f32) -> f32 {
    (200.0 * speed / mm).clamp(90.0, 7000.0)
}
/// Whirls have less and less over so many times their pitch.
const DULLS: f32 = 1.6;
/// So many branches tremble on a side, each by itself: all of it as one was heard to flutter.
const BRANCHES: usize = 5;
/// One's trembling: from what to what it goes, 0 to 1, how far it is on its way, how much of it a second.
#[derive(Clone, Copy, Debug, Default)]
struct Branch {
    was: f32,
    want: f32,
    on: f32,
    by: f32,
}
impl Branch {
    /// So long on, s; how much its leaves go now. Always on its way, never held and let go: held, a hiss over sand was cut and began again.
    fn on(&mut self, dt: f32, (busy, trembles): (f32, (f32, f32)), noise: &mut Noise) -> f32 {
        self.on += self.by * dt;
        if self.on >= 1.0 {
            *self = Branch { was: self.want, want: noise.share().powf(busy), on: 0.0, by: trembles.0 + (trembles.1 - trembles.0) * noise.share() };
        }
        self.was + (self.want - self.was) * self.on * self.on * (3.0 - 2.0 * self.on)
    }
}
/// How loud one touch is, of one drawn 0 to 1: most hardly heard, one in some twenty-five a leaf by itself; as strong in the mean as they were all alike.
fn touched(share: f32) -> f32 {
    0.400 * share.max(0.04).powf(-0.4)
}

impl Blown {
    pub fn new(nature: Nature, seed: u32, speed: f32, rate: f32) -> Blown {
        let n = nature;
        let mut noise = Noise::new(seed);
        let air = Eddies::new(0.12, &mut noise);
        let mm = n.sough.map_or(1.0, |s| s.mm.0 + (s.mm.1 - s.mm.0) * noise.share());
        let t = n.touch;
        let (lo, hi) = t.map_or((1000.0, 6000.0), |t| t.band);
        Blown {
            nature,
            speed,
            passing: 0.0,
            follows: 1.0,
            air,
            branches: std::array::from_fn(|_| Branch { was: noise.share(), want: noise.share(), on: noise.share(), by: 1.0 }),
            noise,
            env: [0.0; 2],
            was: 0.0,
            knock: [Biquad::new(Kind::Band, lo * 1.4, 1.2, rate), Biquad::new(Kind::Band, (lo * hi).sqrt() * 1.2, 1.0, rate)],
            scrape: [Biquad::new(Kind::High, lo, 0.7, rate), Biquad::new(Kind::Low, hi, 0.7, rate)],
            sough: [Biquad::default(); 2],
            dulls: Biquad::default(),
            mm,
        }
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let n = self.nature;
        let dt = out.len() as f32 / rate;
        // (Gusts, flurries, puffs, each in the one before; told of a gust, its own great ones are less.)
        let strays = self.air.on(dt, &mut self.noise);
        self.follows += (if self.passing > 0.0 { self.passing } else { 1.0 } - self.follows) * (8.0 * dt).min(1.0);
        let g = self.follows * torn(strays, if self.passing > 0.0 { 0.12 } else { 0.18 });
        let v = self.speed.max(0.0) * g;
        let all = going(n.from, v);
        // (Today's level is by the wind's mean speed; a gust's own rise and fall is here.)
        let loud = n.k * g * g * smooth(0.6 * n.from, 1.4 * n.from + 0.5, v) * (0.8 + 0.2 * (v / GALE).min(1.0));
        if let Some(s) = n.sough {
            for (b, wide) in self.sough.iter_mut().zip([0.9, 1.2]) {
                b.set(Kind::Band, pitch(v, wide * self.mm), s.q, rate);
            }
            // (Whirls have a size: over their pitch there is soon nothing. A band alone let noise through up to the top, and a pine hissed.)
            self.dulls.set(Kind::Low, DULLS * pitch(v, self.mm), 0.6, rate);
        }
        let t = n.touch.unwrap_or(STILL);
        let (noise, busy) = (&mut self.noise, 1.6 - all);
        let branches = self.branches.each_mut().map(|b| b.on(dt, (busy, t.trembles), noise));
        let mean = branches.iter().sum::<f32>() / BRANCHES as f32;
        let share = n.sough.map_or(0.0, |s| s.share * s.q.sqrt()) * (0.75 + 0.25 * mean) * loud;
        let (from, slope) = (self.was, (share - self.was) / out.len() as f32);
        self.was = share;
        // (Few at a time, each stands alone; many, they add up as noise does: their sum is kept level.)
        let many = t.many * (0.08 + 0.92 * all);
        let chance = (many / rate).min(0.5);
        let lasts = t.lasts.0 + (t.lasts.1 - t.lasts.0) * 0.5;
        let dies = [0.6, 1.45].map(|k| (-1.0 / (k * lasts * rate)).exp());
        let even = loud / (many * lasts).max(0.05).sqrt();
        for (k, o) in out.iter_mut().enumerate() {
            let mut y = 0.0;
            if t.many > 0.0 {
                self.env = [self.env[0] * dies[0], self.env[1] * dies[1]];
                let mut struck = [0.0; 2];
                let drawn = self.noise.share();
                if drawn < chance {
                    // (Whose leaf it is: a branch, each with its own share of the pitches.)
                    let of = (drawn / chance * BRANCHES as f32) as usize % BRANCHES;
                    let hit = touched(self.noise.share()) * branches[of];
                    self.env[of % 2] += hit;
                    struck[of % 2] = hit * self.noise.white().signum();
                }
                let grit = self.noise.white() * (self.env[0] + self.env[1]);
                let knock = self.knock[0].run(struck[0] + 0.5 * struck[1]) + self.knock[1].run(struck[1] + 0.5 * struck[0]);
                let high = self.scrape[0].run(grit);
                let scrape = self.scrape[1].run(high);
                y += (knock * (1.0 - t.scrape) * 4.0 + scrape * (0.5 + t.scrape)) * even;
            }
            if share > 0.0 || from > 0.0 {
                let x = self.noise.white() * (from + slope * k as f32);
                let whirls = self.sough[0].run(x) + self.sough[1].run(x);
                y += self.dulls.run(whirls);
            }
            *o = y;
        }
        true
    }
}
