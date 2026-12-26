// A species' leaves, from its place and its world: how long, how wide, toothed, lobed or made of leaflets, how thick, how many over each square metre of ground,
// how steep they stand and how they hang (SEEDED_TREES_PLAN, part 06, its figures and where they come from).
use base::stream::Stream;
use base::sums::{log, pow, round};
use serde::{Deserialize, Serialize};

use crate::place::{clamp, lerp, within};

/// A place and its world, as leaves feel them: °C (its mean, its hottest), its rain over what the air could dry up, its wind, m/s; its air's density, its gravity
/// and the light plants can use (ours 1); how tall the tree, m; whether it keeps its leaves.
pub struct LeafPlace {
    pub mean: f64,
    pub hottest: f64,
    pub moist: f64,
    pub wind: f64,
    pub air: f64,
    pub gravity: f64,
    pub light: f64,
    pub tall: f64,
    pub kept: bool,
}
/// What grows there on the whole: its usual leaf, m long, its width over that; how many species in a hundred have teeth, lobes, leaflets; grams a square metre;
/// square metres of leaf over each of ground; how steep they stand on top, degrees; how far their ends sink, a share of their length.
struct Ways {
    long: f64,
    ratio: f64,
    toothed: f64,
    lobed: f64,
    compound: f64,
    mass: f64,
    area: f64,
    tilt: f64,
    sink: f64,
}
impl LeafPlace {
    fn ways(&self) -> Ways {
        let p = self;
        let wet = within(p.moist * 1100.0, 150.0, lerp(1100.0, 3500.0, clamp((p.mean - 8.0) / 14.0)));
        let blown = pow(1f64.max(p.air * pow(p.wind / 4.0, 2.0)), -1.0 / 6.0);
        let long = 8.0 * pow(wet / 1100.0, 0.55) * within(0.45 + 0.055 * p.mean, 0.35, 1.35) * pow(p.gravity, -0.2) * blown * pow(p.light, -0.12);
        let ratio = within(0.62 - 0.008 * p.mean, 0.36, 0.65) * within(p.moist / 0.65, 0.3, 1.0);
        // What a night's frost, a hot dry noon, and the tree's own height allow.
        let mut most = 1930.0 / p.tall;
        if p.kept && p.mean < 12.0 {
            most = most.min((8.0 * p.air) / ratio);
        }
        if p.moist < 0.5 && p.hottest > 28.0 {
            most = most.min((3.5 * p.wind * pow(0f64.max(46.0 - p.hottest) / 8.0, 3.0)) / pow(p.light, 2.0) / ratio);
        }
        let long = within(long, if p.tall < 100.0 { 200.0 / (104.0 - p.tall) - 2.0 } else { 18.0 }, 1.5f64.max(most));
        let smooth = 41.0
            + 2.84 * (p.mean - 13.0)
            + if p.mean >= 16.0 {
                0.0
            } else if p.kept {
                15.0
            } else {
                -12.0
            };
        let dry = if p.moist < 0.65 && p.mean > 18.0 { 0.08 } else { 0.0 };
        let thick = if p.kept { 130.0 } else { 80.0 };
        let rained = pow(1f64.min(p.moist / if p.kept { 2.0 } else { 1.1 }), 0.8);
        Ways {
            long: long / 100.0,
            ratio,
            toothed: within(100.0 - smooth, 0.0, 100.0),
            lobed: if p.kept { 3.0 } else { 100.0 * 0.03f64.max(0.22 - 0.009 * p.mean) },
            compound: 100.0 * within(0.03 + 0.0095 * p.mean + dry, 0.03, 0.5),
            mass: thick * pow(2.0, 0.642 * (pow(40.0 * p.light, 0.324) - 3.3)) * lerp(1.25, 1.0, clamp(p.moist / 0.65)),
            area: 0.5f64.max((6.0 * rained * within((p.mean + 10.0) / 19.0, 0.2, 1.0)).min(6.0 + 2.0 * log(p.light))),
            tilt: 75f64.min(25.0 + 25.0 * p.light + 20.0 * clamp((0.65 - p.moist) / 0.5)),
            sink: (0.12 * p.gravity * long) / 8.0,
        }
    }
}

/// Needles, in place of blades: along shoots, each standing off it (a spruce's); in brushes at the ends of its shoots (a pine's); in little rosettes along them (a
/// larch's); or scales pressed to cords that fork flat (a cypress's).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NeedleMake {
    Comb,
    Tuft,
    Knot,
    Cord,
}
/// How long one is in life, m; how close they stand (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Needles {
    pub make: NeedleMake,
    pub needle: f64,
    pub thick: f64,
}
/// Its leaf as a species has it: its width over its length; widest low (under 1) or high; lobes and how deep, teeth and a long tip (0 to 1); leaflets a side, or
/// none; its length in life, m; how thick (g/m²), how many over the ground, how steep on top, how far it hangs (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Leaf {
    pub long: f64,
    pub ratio: f64,
    pub belly: f64,
    pub lobes: f64,
    pub deep: f64,
    pub teeth: f64,
    pub tip: f64,
    pub leaflets: f64,
    pub mass: f64,
    pub area: f64,
    pub tilt: f64,
    pub hang: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needles: Option<Needles>,
}
impl Leaf {
    /// How smooth a skin of wax its leaves have, 0 to 1 (draw/shaders/gloss.wgsl): those kept for years, the more the thicker they are and where the rain must run off
    /// them (a drip's tip); hardly one that falls each year; no needle.
    pub fn waxed(&self, kept: bool) -> f64 {
        match (&self.needles, kept) {
            (Some(_), _) => 0.0,
            (None, false) => 0.12,
            (None, true) => (0.3 + 0.45 * ((self.mass - 70.0) / 110.0).clamp(0.0, 1.0) + 0.3 * self.tip).min(1.0),
        }
    }
    /// A species' own leaf within its place's ways, by its free draws.
    pub fn of(p: &LeafPlace, r: &mut Stream) -> Leaf {
        let w = p.ways();
        let [size, wide, edge, cut, kind, belly, hang]: [f64; 7] = std::array::from_fn(|_| r.share());
        let compound = kind * 100.0 < w.compound;
        let lobed = !compound && cut * 100.0 < w.lobed;
        // (Species of one place differ by half to double; a made-up leaf is several times the blade it is made of.)
        let made = if compound {
            2.4
        } else if lobed {
            1.25
        } else {
            1.0
        };
        let whole = within(w.ratio * (0.75 + 0.5 * wide) * if lobed { 1.2 } else { 1.0 }, 0.12, 0.85);
        let hangs = if p.kept && p.moist < 0.5 { 0.5 * hang } else { 0.12 * hang };
        Leaf {
            long: w.long * pow(2.0, 1.5 * (size - 0.5)) * made,
            ratio: if compound { 0.5 + 0.2 * wide } else { whole },
            belly: 0.8 + 0.5 * belly,
            lobes: if lobed { 3.0 + round(2.0 * wide) } else { 0.0 },
            deep: if lobed { 0.35 + 0.3 * edge } else { 0.0 },
            teeth: if !compound && !lobed && edge * 100.0 < w.toothed { 0.1 + 0.12 * cut } else { 0.0 },
            tip: if p.mean > 20.0 && p.moist > 1.3 && !compound { 0.5 + 0.5 * hang } else { 0.0 },
            leaflets: if compound { 4.0 + round(5.0 * cut) } else { 0.0 },
            mass: w.mass,
            area: w.area,
            tilt: w.tilt,
            hang: clamp(w.sink + hangs),
            needles: None,
        }
    }
}

/// How a card bears its leaves: so many pairs along its twig and one at its end, each so long (a share of the card), the card so wide (half, a share).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spray {
    pub pairs: f64,
    pub each: f64,
    pub half: f64,
}
/// The angle a leaf leaves its twig at, radians.
const OFF: f64 = 0.94;
impl NeedleMake {
    /// The angle a side shoot of needles leaves its twig at, radians.
    fn shoot(self) -> f64 {
        match self {
            NeedleMake::Comb => 0.8,
            NeedleMake::Tuft => 0.7,
            NeedleMake::Knot => 0.85,
            NeedleMake::Cord => 0.75,
        }
    }
}
impl Needles {
    /// How far they stand out from their shoot, a share of the card: half the width of what is drawn.
    fn width(&self, card: f64) -> f64 {
        match self.make {
            NeedleMake::Cord => 0.026,
            NeedleMake::Tuft => within((1.9 * self.needle) / card, 0.13, 0.36),
            _ => within(1.25 * self.needle, 0.017, 0.16) / card,
        }
    }
}
impl Leaf {
    /// A card for a leaf `drawn` m long, the card near `card` m: more pairs where leaves are small, so each stays itself.
    pub fn spray(&self, drawn: f64, card: f64) -> Spray {
        if let Some(n) = &self.needles {
            // (Side shoots in pairs: `each` their length; a needle drawn twice as long as in life and more, or they would be nothing but stalks.)
            let (each, pairs) = match n.make {
                NeedleMake::Comb => (0.31, 9.0),
                NeedleMake::Tuft => (0.34, 2.0),
                NeedleMake::Knot => (0.3, 6.0),
                NeedleMake::Cord => (0.46, 8.0),
            };
            let wide = n.width(card);
            let half = if n.make == NeedleMake::Tuft { 0.62f64.min(0.42 + 0.6 * wide) } else { 0.5f64.min(each * base::sums::sin(n.make.shoot()) + wide) };
            return Spray { pairs, each, half };
        }
        let each = within(drawn / card, 0.13, 0.46);
        // (Feet so far apart that neighbours lie over each other a little, each still its own.)
        let room = each * within(self.ratio, 0.22, 0.7) * 0.82;
        let pairs = round(within((1.0 - each - 0.1) / room, 2.0, 9.0));
        Spray { pairs, each, half: each * (base::sums::sin(OFF + 0.12) + 0.5 * self.ratio * base::sums::cos(OFF)) }
    }
    /// The numbers the trees' shader reads, three of four; a conifer's their own: the last says which.
    pub fn numbers(&self, o: &Spray, card: f64) -> [f64; 12] {
        match &self.needles {
            Some(n) => {
                let (long, which) = match n.make {
                    NeedleMake::Comb => (46.0, 1.0),
                    NeedleMake::Tuft => (40.0, 2.0),
                    NeedleMake::Knot => (60.0, 3.0),
                    NeedleMake::Cord => (30.0, 4.0),
                };
                [o.pairs, o.each, n.width(card), o.half, n.make.shoot(), n.thick, long, 0.0, 0.0, 0.0, 0.0, which]
            }
            None => [o.pairs, o.each, self.ratio / 2.0, o.half, self.lobes, self.deep, self.teeth, self.tip, self.leaflets, self.belly, 0.1, 0.0],
        }
    }
    /// How much leaf a card one metre long bears, m².
    pub fn on(&self, o: &Spray) -> f64 {
        match &self.needles {
            Some(n) => 2.0 * o.half * if n.make == NeedleMake::Cord { 0.5 } else { 0.4 } * (0.6 + 0.4 * n.thick),
            None => (2.0 * o.half * 0.8).min((2.0 * o.pairs + 1.0) * pow(o.each, 2.0) * self.ratio * if self.leaflets > 0.0 { 0.5 } else { 0.7 } * (1.0 - 0.5 * self.deep)),
        }
    }
}
