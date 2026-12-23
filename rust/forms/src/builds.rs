// The builds that are not a broad crown's: a conifer's (a spire in rings of boughs, a pine, a column of scales) and a tuft's (a palm, a tree fern, a forked
// tree of sword leaves), each with its numbers (SEEDED_TREES_PLAN, part 08).
use base::stream::Stream;
use base::sums::{pow, round};
use serde::{Deserialize, Serialize};

use crate::leaf::{NeedleMake, Needles};
use crate::place::{Mark, TreePlace, clamp, lerp, within};
use crate::species::{Form, Sort};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FrondMake {
    Feather,
    Lace,
    Fan,
    Sword,
}
/// A tuft: what its leaves are; how many, how long, m, the new ones' lift over level and the old ones', radians; how far each arches over; how far its leaflets
/// droop (0 level, 1 hanging), how long they are against it (a sword's width, a fan's breadth); how many dead ones hang under it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Frond {
    pub make: FrondMake,
    pub many: f64,
    pub long: f64,
    pub up: f64,
    pub low: f64,
    pub arch: f64,
    pub droop: f64,
    pub wide: f64,
    pub skirt: f64,
}
impl Frond {
    /// How far from its stem it reaches.
    pub fn reach(&self) -> f64 {
        self.long * if self.make == FrondMake::Sword { 0.85 } else { 0.55f64.max(0.92 - 0.28 * self.arch) }
    }
}
/// A palm's stem: how far its top leans off its foot, a share of its height; how much its foot is swollen.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plume {
    pub lean: f64,
    pub swell: f64,
}
/// A forked tree: how many times it has divided, where the first time (a share of its height), in how many each time; how wide its forks open, radians; each
/// length against the one before.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Forked {
    pub forks: f64,
    pub first: f64,
    pub split: f64,
    pub spread: f64,
    pub shorter: f64,
}
const NO_FORK: Forked = Forked { forks: 0.0, first: 1.0, split: 2.0, spread: 0.0, shorter: 1.0 };

/// Leaves in a tuft, on a stem or on each of its forks: a palm, a tree fern, a forked tree; its size, m.
pub struct Tuft {
    pub form: Form,
    pub frond: Frond,
    pub plume: Plume,
    pub forked: Forked,
    pub tall: f64,
    pub foot: f64,
    pub stems: u32,
    pub wide: f64,
}
impl Tuft {
    /// None: that sort has none.
    pub fn of(seed: u32, p: &TreePlace, mark: &Mark, open: f64, sort: Sort) -> Option<Tuft> {
        let mut r = Stream::new(seed, 25);
        r.share();
        let draws: [f64; 9] = std::array::from_fn(|_| r.share());
        let wet = clamp(0.66 * p.moist().sqrt());
        match sort {
            Sort::Fern => Some(Tuft::fern(mark, draws)),
            Sort::Forked => Some(Tuft::forked(mark, wet, draws)),
            Sort::Palm => Some(Tuft::palm(mark, wet, open, draws)),
            _ => None,
        }
    }
    fn fern(mark: &Mark, [size, a, b, c, d, e, f, g, h]: [f64; 9]) -> Tuft {
        let tall = lerp(1.8, 7.5, pow(size, 1.4)) * mark.height;
        let frond = Frond {
            make: FrondMake::Lace,
            many: round(lerp(15.0, 27.0, a)),
            long: lerp(1.9, 3.5, b) * mark.reach,
            up: lerp(0.65, 1.0, c),
            low: lerp(-0.25, 0.1, d),
            arch: lerp(0.8, 1.35, e),
            droop: lerp(0.05, 0.2, f),
            wide: lerp(0.27, 0.35, g),
            skirt: round(11.0 * h * h),
        };
        let plume = Plume { lean: 0.12 * a, swell: lerp(0.4, 1.1, b) };
        Tuft { form: Form::Fern, frond, plume, forked: NO_FORK, tall, foot: lerp(0.08, 0.14, c) * mark.stout, stems: 1, wide: 2.0 * frond.reach() }
    }
    fn forked(mark: &Mark, wet: f64, [size, a, b, c, d, e, f, g, h]: [f64; 9]) -> Tuft {
        let tall = lerp(3.5, 11.0, size) * (0.75 + 0.35 * wet) * mark.height;
        let forked =
            Forked { forks: 2.0 + round(1.6 * a), first: lerp(0.28, 0.52, b), split: if c < 0.6 { 2.0 } else { 3.0 }, spread: lerp(0.42, 0.75, d), shorter: lerp(0.7, 0.88, e) };
        let frond = Frond {
            make: FrondMake::Sword,
            many: round(lerp(24.0, 42.0, f)),
            long: lerp(0.45, 1.15, g) * mark.reach,
            up: 1.4,
            low: lerp(-0.7, 0.2, h),
            arch: lerp(0.15, 1.1, a),
            droop: 0.0,
            wide: lerp(0.055, 0.11, b),
            skirt: round(12.0 * c * c * (1.0 - wet)),
        };
        let wide = 2.0 * (tall * (1.0 - forked.first) * 0.55 * mark.reach + frond.reach());
        Tuft { form: Form::Forked, frond, plume: Plume { lean: 0.0, swell: 0.0 }, forked, tall, foot: lerp(0.016, 0.032, e) * tall * mark.stout, stems: 1, wide }
    }
    /// A close wet wood's slim, many of them low, some several from one foot; an open land's stout, leaning, skirted.
    fn palm(mark: &Mark, wet: f64, open: f64, [size, a, b, c, d, e, f, g, h]: [f64; 9]) -> Tuft {
        let tall = lerp(4.5, 24.0, pow(size, 1.25)) * (0.62 + 0.42 * wet) * mark.height;
        let fans = a < lerp(0.6, 0.25, clamp(2.0 * wet - 0.7));
        let clumps = !fans && b < 0.35 * (1.0 - open);
        let frond = if fans {
            Frond {
                make: FrondMake::Fan,
                many: round(lerp(20.0, 38.0, c)),
                long: lerp(0.9, 1.7, d) * mark.reach,
                up: 1.4,
                low: lerp(-1.0, -0.3, e),
                arch: lerp(0.2, 0.7, f),
                droop: lerp(0.15, 0.75, g),
                wide: lerp(0.6, 0.85, h),
                skirt: round(18.0 * clamp(1.4 * b - 0.35) * (1.0 - 0.6 * wet)),
            }
        } else {
            Frond {
                make: FrondMake::Feather,
                many: round(lerp(13.0, 28.0, c)),
                long: lerp(2.3, 4.6, d) * mark.reach * within(pow(tall / 13.0, 0.35), 0.75, 1.2) * if clumps { 0.75 } else { 1.0 },
                up: 1.4,
                low: lerp(-0.95, -0.1, e),
                arch: lerp(0.65, 1.55, f),
                droop: lerp(0.1, 0.95, g),
                wide: lerp(0.15, 0.25, h),
                skirt: round(if open == 0.0 { 3.0 } else { 10.0 } * b * b),
            }
        };
        let plume = Plume { lean: (0.02 + 0.3 * h * h) * (0.35 + 0.65 * open), swell: lerp(0.0, 0.9, g * g) };
        let slim = if clumps { 0.6 } else { 1.0 };
        let foot = lerp(0.07, 0.2, 0.35 * open + 0.65 * f) * within(pow(tall / 14.0, 0.45), 0.6, 1.3) * mark.stout * slim;
        let stems = if clumps { 3 + round(3.0 * e) as u32 } else { 1 };
        Tuft { form: Form::Palm, frond, plume, forked: NO_FORK, tall, foot, stems, wide: 2.0 * frond.reach() }
    }
}

/// A straight stem in rings of boughs: between two rings, m; how many boughs in one; how many small ones between two rings, for each of theirs; how its boughs
/// leave the stem at its foot and at its top, radians over level; how much they sag by the metre; how far their ends turn up; its outline (1 a straight cone,
/// less a fuller one, more a thin spike); how far its twigs hang (0 flat to either side, 1 straight down); how ragged it is (0 a drawn cone, 1 a storm's leavings).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spire {
    pub gap: f64,
    pub many: f64,
    pub between: f64,
    pub low: f64,
    pub high: f64,
    pub sag: f64,
    pub tips: f64,
    pub taper: f64,
    pub hang: f64,
    pub ragged: f64,
}
/// A conifer's: its needles; how high its kind stands there, m; a spire's width over that; how flat its top is; a pine's bare stem, a share of its height, how
/// wide its crown against its height, whether its leader wins to the end.
pub struct Conifer {
    pub sort: Sort,
    pub needles: Needles,
    pub tall: f64,
    pub slim: f64,
    pub flat: f64,
    pub bare: f64,
    pub wide: f64,
    pub led: bool,
    pub spire: Spire,
}
impl Conifer {
    /// A larch is a spire that sheds.
    pub fn sheds(&self) -> bool {
        self.sort == Sort::Larch
    }
    pub fn spire(&self) -> bool {
        matches!(self.sort, Sort::Spire | Sort::Larch)
    }
    pub fn of(seed: u32, p: &TreePlace, mark: &Mark, gravity: f64, open: f64, sort: Sort) -> Option<Conifer> {
        if !matches!(sort, Sort::Spire | Sort::Larch | Sort::Pine | Sort::Cypress) {
            return None;
        }
        let mut r = Stream::new(seed, 24);
        r.share();
        let [_, size, slim, long, close, a, b, c, d, e, f, g]: [f64; 12] = std::array::from_fn(|_| r.share());
        let mean = p.mean();
        let snow = clamp((3.0 - p.coldest()) / 12.0);
        let wind = clamp((p.wind - 2.5) / 5.5);
        let wet = clamp(0.66 * p.moist().sqrt());
        let warm = clamp((mean + 2.0) / 25.0);
        let (spire, sheds) = (matches!(sort, Sort::Spire | Sort::Larch), sort == Sort::Larch);
        let needles = match sort {
            Sort::Larch => Needles { make: NeedleMake::Knot, needle: lerp(0.02, 0.035, long), thick: lerp(0.3, 0.6, close) },
            Sort::Spire => Needles { make: NeedleMake::Comb, needle: lerp(0.011, 0.028, long), thick: lerp(0.55, 1.0, close) },
            Sort::Cypress => Needles { make: NeedleMake::Cord, needle: 0.003, thick: 1.0 },
            _ => Needles { make: NeedleMake::Tuft, needle: lerp(0.04, 0.09, long) * lerp(0.8, 1.9, clamp((mean - 8.0) / 14.0) * close), thick: lerp(0.4, 0.9, close) },
        };
        let grown = lerp(7.0, 34.0, pow(wet, 0.7) * (0.55 + 0.45 * warm));
        let tall = grown * lerp(0.78, 1.28, size) * (1.0 - 0.35 * wind) * (1.0 - 0.25 * open) * mark.height;
        Some(Conifer {
            sort,
            needles,
            tall,
            slim: if spire { lerp(0.2, 0.4, slim) * lerp(1.0, 0.68, snow) * (1.0 + 0.35 * open) } else { 0.0 },
            bare: lerp(0.28, 0.58, slim) * (1.0 - 0.45 * open),
            wide: lerp(0.3, 0.52, a) * (1.0 + 0.5 * open),
            led: b < 0.4,
            flat: if sort == Sort::Pine && mean > 9.0 && f < 0.25 + 0.4 * open { lerp(0.35, 0.85, g) } else { 0.0 },
            spire: Spire {
                gap: lerp(0.5, 1.05, b) * within(pow(tall / 22.0, 0.5), 0.6, 1.25) * if sheds { 1.1 } else { 1.0 },
                many: round(lerp(3.6, 6.4, c)),
                between: if sheds { 0.1 } else { clamp(1.1 * d - 0.25) },
                low: lerp(-0.3, 0.12, e),
                high: lerp(0.5, 0.95, g),
                sag: lerp(0.04, 0.17, f) * pow(gravity, 0.5),
                tips: lerp(0.15, 0.7, c),
                taper: lerp(0.72, 1.12, d),
                hang: clamp(lerp(0.0, 1.0, b) * (1.0 - 0.7 * snow) + if sheds { 0.15 } else { 0.0 }),
                ragged: clamp(0.04 + 0.16 * a + 0.22 * wind),
            },
        })
    }
}
impl Frond {
    /// The numbers the trees' shader reads of a tuft's leaves: which, how many leaflets to a frond's length, how broad each is in its own room; the last says
    /// they are such.
    pub fn numbers(&self) -> [f64; 12] {
        let (which, many) = match self.make {
            FrondMake::Feather => (1.0, 70f64.min(24f64.max(self.long / 0.06))),
            FrondMake::Lace => (2.0, 24.0),
            FrondMake::Fan => (3.0, 20.0),
            FrondMake::Sword => (4.0, 70f64.min(24f64.max(self.long / 0.06))),
        };
        let broad = if self.make == FrondMake::Feather { 0.62 } else { 0.9 };
        [which, many, broad, if self.make == FrondMake::Lace { 0.6 } else { 1.6 }, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 5.0]
    }
}
