//! A world's own stones (the plant maker's slice 5, docs/plant-maker-plan/06-stones.md): kinds, sixteen at most, each a rock, the way it came where it
//! lies, and how it is worn there; as its bedrock, its crust and its grounds call for them, their genes drawn by each kind's own seed within its
//! rock's ranges (`families.rs`) and its way's (`WAYS`). Their pieces are cut in `ways.rs`, their models made in `whole.rs`.
use base::stream::Stream;
use base::sums::{cos, exp, sin, smooth, sqrt};
use core::f64::consts::PI;
use rules::environment::Rock;

use super::families::{Breaks, Family, Ranges, Rocks};
use super::laws::{Law, Lot, PAINTED, UNDER, UNDER_MOST, floor_of, lots};
use super::looks::{Worn, worn_by};
use super::{V3, whole};
use crate::species::seed_in;
use crate::things::Ball;

/// The plant maker's salts for the stones (docs/plant-maker-plan/01: 6080 to 6099): the world's rocks; a kind's axes and edges, its sizes, its paint; a
/// form's own; which foreign rock; a river's and a shore's pebbles.
const WORLD: u32 = 6080;
const SHAPE: u32 = 6081;
const SIZES: u32 = 6082;
const PAINT: u32 = 6083;
/// A kind's own seed: `seed_in` its world's by this salt, then by its way's, its rock's and its place's.
const NTH: u32 = 6084;
pub(super) const FORM: u32 = 6085;
const PEBBLES: u32 = 6086;

/// The most kinds a world has, the most forms a kind and a world.
pub const MOST: usize = 16;
pub const FORMS_MOST: usize = 6;
pub const ALL_FORMS: usize = 80;
/// The least that stands out of its ground of a stone 1 m across, m.
pub(super) const SHOWN: f64 = 0.07;

/// How it came where it lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Way {
    /// The bedrock itself where it shows.
    InPlace,
    /// From a cliff or a steep slope over it.
    Fallen,
    /// By a river.
    River,
    /// By the sea.
    Shore,
    /// By ice long gone, alone, of a rock from elsewhere.
    Ice,
    /// Left and polished by the wind.
    Wind,
    /// Split and heaved by frost.
    Frost,
    /// Thrown by a fresh crater.
    Crater,
    /// Thrown long ago, worn since.
    OldCrater,
    /// Out of the soil there.
    Field,
    /// Broken off a lava, or thrown by its vent.
    Lava,
    /// Ice left standing where a glacier broke: in place, taller than wide (docs/rust-plan/20, part 15, I5).
    Tower,
    /// Ice the sun has cut, where there is no air: thin, sharp, leaning.
    Blade,
    /// What broke off those.
    Block,
    /// What is left standing of a wall of rock, a way through it (docs/rust-plan/27-caves.md, C10).
    Arch,
    /// A wall of it that no way has come through yet, hollow under its brow.
    Shelter,
}
pub const WAYS: [(&str, Way); 16] = [
    ("in place", Way::InPlace),
    ("fallen", Way::Fallen),
    ("river", Way::River),
    ("shore", Way::Shore),
    ("ice", Way::Ice),
    ("wind", Way::Wind),
    ("frost", Way::Frost),
    ("crater", Way::Crater),
    ("old crater", Way::OldCrater),
    ("field", Way::Field),
    ("lava", Way::Lava),
    ("tower", Way::Tower),
    ("blade", Way::Blade),
    ("block", Way::Block),
    ("arch", Way::Arch),
    ("shelter", Way::Shelter),
];
impl Way {
    pub fn name(self) -> &'static str {
        WAYS[self as usize].0
    }
    /// Of its very ground, never moved: it goes on down into it.
    pub fn rooted(self) -> bool {
        matches!(self, Way::InPlace | Way::Tower | Way::Blade) || self.stands()
    }
    /// Whether it is what is left of a wall of rock (`arches.rs`).
    pub fn stands(self) -> bool {
        matches!(self, Way::Arch | Way::Shelter)
    }
    /// Whether that one of its forms is a heap: every third, of broken ice two in three (one by one its blocks left the foot of a wall bare: a cell of the
    /// ground, 5.6 m wide, holds but one thing).
    pub fn heaped(self, nth: usize) -> bool {
        match self {
            Way::Fallen | Way::Lava | Way::Crater => nth % 3 == 2,
            Way::Block => !nth.is_multiple_of(3),
            _ => false,
        }
    }
}

/// Where stones of a way lie, as its places are on the mean: the year's mean, °C, and half its swing; its rain over what keeps a soil moist (its dry
/// edge); how much of the land they are.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub mean: f64,
    pub half: f64,
    pub wets: f64,
    pub share: f64,
}
impl Place {
    /// How much of its year is where frost splits rock the most, from -3 to -8 °C ([F197]).
    pub fn splitting(&self) -> f64 {
        (0..48).filter(|i| (-8.0..=-3.0).contains(&(self.mean + self.half * cos(2.0 * PI * (f64::from(*i) + 0.5) / 48.0)))).count() as f64 / 48.0
    }
    fn frosty(&self) -> f64 {
        smooth(0.04, 0.2, self.splitting())
    }
    /// How dry and warm it is, where a dark varnish grows.
    fn varnished(&self) -> f64 {
        smooth(0.9, 0.35, self.wets) * smooth(2.0, 14.0, self.mean)
    }
}
/// What a world's stones are made from: its bedrock, the rocks its crust can make, whether its air has the oxygen that reddens rock; the ways there
/// are, each with its place.
#[derive(Clone, Debug, PartialEq)]
pub struct Grounds {
    pub rock: Rock,
    pub makes: Vec<Rock>,
    pub oxygen: bool,
    pub ways: Vec<(Way, Place)>,
}

/// How a lying stone is turned: any way; all alike, as the beds they are part of; its dip up its slope, a river's; its length down its slope; any way, upright
/// however its ground falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turned {
    Any = 0,
    Alike = 1,
    UpSlope = 2,
    DownSlope = 3,
    Upright = 4,
}
/// What is painted on it: its colour as written, its own or how its world's rock is tinted (`of_world`); its rock's sheen; then
/// its skin: how much varnish it has to the sky, salt at its foot, streaks down its sides, flutes on its tops, scratches along its length, how polished;
/// how much paler its fresh breaks are; its lichens' two colours and how much of its cover's it bears of them, of moss.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub colour: V3,
    pub of_world: bool,
    pub sheen: f64,
    pub varnish: f64,
    pub salt: f64,
    pub streaks: f64,
    pub flutes: f64,
    pub scratches: f64,
    pub polish: f64,
    pub fresh: f64,
    pub lichens: [V3; 2],
    pub lichen: f64,
    pub moss: f64,
}

/// A kind of a world's stones. `wide`, `thick`: its other two lengths for its longest; `askew`, `bed`, `rim`, `chips`, `corners`, `rough`: as its rock breaks
/// (`families::Ranges`); `wear`: how many times weather goes over it; `facets`: how many sides ice or wind ground flat; `sides`: a column's; `buried`: how
/// much of its height is under its ground; `dip`: how far it is tipped, radians; `lean`: how far aslant each comes to rest on top of that.
#[derive(Clone, Debug, PartialEq)]
pub struct Stone {
    pub family: Family,
    pub way: Way,
    /// Which of its grounds' ways it is made for, by their place in `Grounds::ways`.
    pub of: usize,
    pub seed: u32,
    pub wide: f64,
    pub thick: f64,
    pub askew: f64,
    pub bed: f64,
    pub rim: f64,
    pub chips: u32,
    pub corners: u32,
    pub wear: u32,
    pub rough: f64,
    pub facets: u32,
    pub sides: u32,
    pub buried: [f64; 2],
    pub dip: [f64; 2],
    pub turned: Turned,
    pub lean: f64,
    pub forms: usize,
    /// Its models' ball, a stone 1 m across: all its forms'.
    pub ball: Ball,
    /// How many, by size; from which size to which, m; what of it lies on the small cells and on the big ones.
    pub law: Law,
    pub sized: [f64; 2],
    pub lots: [Option<Lot>; 2],
    /// Those too small to be things, which its ground is painted with (docs/rust-plan/20, small stones): the share of the ground under its large ones, its
    /// middle ones, its small ones (`laws::UNDER`), where its way has all it may; how round, 0 (as it broke) to 1.
    pub under: [f64; 3],
    pub round: f64,
    pub paint: Paint,
    /// Which of its rock's pictures it wears: a world's own by its world's seed, not by its kind's.
    pub wears: Worn,
}
/// How far from a big one's middle nothing else stands, times its size; from what stands taller than wide, its size its height.
const ROOM: f64 = 0.55;
const ROOM_TALL: f64 = 0.28;

const GREY_LICHEN: V3 = [0.63, 0.66, 0.56];
const MAP_LICHEN: V3 = [0.62, 0.64, 0.3];
const RUST_LICHEN: V3 = [0.66, 0.5, 0.24];
const LIME_LICHEN: V3 = [0.76, 0.76, 0.71];
const ORANGE_LICHEN: V3 = [0.8, 0.47, 0.14];

/// How high its ball's middle is over its foot, of a stone 1 m long that stands so high out of its ground.
fn middle_of(way: Way, stands: f64) -> f64 {
    match way {
        Way::InPlace | Way::Arch | Way::Shelter => 0.3,
        Way::Tower | Way::Blade => 0.46,
        _ => (0.5 * stands).clamp(0.05, 0.45),
    }
}
/// The thinnest bed a rock is laid in, of a block's length.
const THINNEST: f64 = 0.04;
impl Stone {
    pub fn name(&self) -> String {
        format!("{} {}", self.way.name(), self.family.name())
    }
    /// One of a rock and a way, whatever the world: `its_own`, the world's bedrock, so that it is painted as its land is.
    pub fn of(seed: u32, kind: (Family, Way), place: &Place, its: (bool, bool)) -> Stone {
        Stone::of_in(seed, kind, place, its, kind.0.ranges())
    }
    /// The same, its rock's ranges told (as the Ascended Editor saved them).
    pub fn of_in(seed: u32, (family, way): (Family, Way), place: &Place, (its_own, oxygen): (bool, bool), g: &Ranges) -> Stone {
        let mut r = Stream::new(seed, SHAPE);
        let mut pick = |[a, b]: [f64; 2]| a + (b - a) * r.share();
        let (frosty, wet) = (place.frosty(), smooth(0.7, 1.6, place.wets) * smooth(0.0, 10.0, place.mean));
        // (Its axes: its rock's as it breaks, bounded by the way it came: a river's discs and blades, a shore's flatter ones, an erratic's length.)
        let (wide, thick) = axes_of(way, g, &mut pick);
        // (How round: a rock that wears slowly less.)
        let rounds = 0.45 + 0.55 * g.rounds;
        let wear = match way {
            Way::InPlace => rounds * pick([2.0, 4.0]) * (1.0 + 0.8 * wet) * (1.0 - 0.6 * frosty),
            Way::Fallen | Way::Frost | Way::Crater | Way::Tower | Way::Blade | Way::Block => 0.0,
            Way::River => 5.0 + 3.0 * rounds,
            Way::Shore => 7.0 + 3.0 * rounds,
            Way::Ice => 2.0 + 2.0 * rounds,
            Way::Wind => 1.0,
            Way::OldCrater => pick([4.0, 7.0]),
            Way::Field => rounds * (pick([2.5, 5.0]) + 4.0 * wet) * (1.0 - 0.95 * frosty),
            Way::Lava => pick([0.0, 1.4]),
            Way::Arch | Way::Shelter => pick([2.0, 3.0]),
        };
        let wear = base::sums::round(wear) as u32;
        // (Each on one of its faces, settled into its ground; a river's dipped, the frost's stood up on end. Its forms from the deepest to the shallowest,
        // `ways::laid_out`: "way more rocks needs to be a bit burried", the owner, 2026-12-24. What fell or was thrown lately lies the shallowest, what has
        // been in its soil or in an old crater the deepest, over half of it under. Six forms a kind, each its mirror image too, `sim::met::laid`; of a
        // shore's, all alike but in size, four. By threes where some are heaps, `ways::laid_out`: their share stays.)
        let (buried, dip, turned, lean, forms) = match way {
            Way::InPlace => ([0.3, 0.3], [0.0, 0.0], Turned::Alike, 0.0, 6),
            // (The sun's blades all one way, as the bedrock.)
            Way::Tower | Way::Blade => ([0.3, 0.3], [0.0, 0.0], if way == Way::Tower { Turned::Upright } else { Turned::Alike }, 0.0, 4),
            Way::Arch | Way::Shelter => ([0.3, 0.3], [0.0, 0.0], Turned::Upright, 0.0, 3),
            Way::Fallen => ([0.2, 0.55], [0.0, 0.14], Turned::DownSlope, 0.12, 6),
            Way::River => ([0.38, 0.62], [0.26, 0.61], Turned::UpSlope, 0.0, 6),
            Way::Shore => ([0.38, 0.62], [0.0, 0.0], Turned::Any, 0.05, 4),
            Way::Ice => ([0.38, 0.66], [0.0, 0.12], Turned::Any, 0.08, 6),
            Way::Wind => ([0.38, 0.62], [0.0, 0.0], Turned::Any, 0.04, 6),
            Way::Frost => ([0.25, 0.55], [0.6, 1.35], Turned::Any, 0.1, 6),
            Way::Crater => ([0.22, 0.55], [0.0, 0.25], Turned::Any, 0.14, 6),
            Way::OldCrater => ([0.35, 0.72], [0.0, 0.1], Turned::Any, 0.08, 6),
            Way::Field => ([0.26, 0.7], [0.0, 0.2], Turned::Any, 0.12, 6),
            Way::Lava => ([0.2, 0.55], [0.0, 0.2], Turned::Any, 0.14, 6),
            Way::Block => ([0.06, 0.28], [0.0, 0.25], Turned::Any, 0.14, 6),
        };
        // (None worn round lies shallower than 0.38: wide at its middle, it turned in under itself at its foot and looked set down on its ground, not in it; the
        // owner, 2026-12-26: "some seem to be floating".)
        // (A thin plate lies flatter: leaning as a block does, one end of it stood clear of its ground.)
        let (dip, lean) = if dip[1] > 0.5 { (dip, lean) } else { (dip.map(|d: f64| d.min(0.6 * thick)), f64::min(lean, 0.3 * thick)) };
        let facets = match way {
            Way::Ice => base::sums::round(pick([1.5, 3.4])) as u32,
            Way::Wind => base::sums::round(pick([0.6, 3.4])).max(1.0) as u32,
            _ => 0,
        };
        let sides = base::sums::round(pick([3.6, 4.6]) + pick([0.0, 3.4])).clamp(3.0, 8.0) as u32;
        let (askew, bed, chips, corners) = (pick(g.askew), pick(g.bed), pick(g.chips) as u32, pick(g.corners) as u32);
        // (A rock in beds has some, however thin its ranges say: they are laid one on another till it is high enough.)
        let bed = if matches!(g.breaks, Breaks::Beds | Breaks::Plates) { bed.max(THINNEST) } else { bed };
        // (How high one of 1 m stands out of its ground: an ellipsoid so dipped, so buried. Its ball's middle is half as high.)
        let mean = (dip[0] + dip[1]) / 2.0;
        let tall = sqrt(sin(mean) * sin(mean) + thick * cos(mean) * thick * cos(mean));
        // (A thin plate less deep: enough of it left to be seen.)
        let most = (1.0 - SHOWN / tall).max(0.12);
        let buried = if way.rooted() { buried } else { [f64::min(buried[0], most), f64::min(buried[1], most)] };
        let stands = tall * (1.0 - (buried[0] + buried[1]) / 2.0);
        let high = middle_of(way, stands);
        let (law, [least, most]) = law_of(way, family, seed);
        let sized = [least.max(floor_of(stands)), most];
        Stone {
            family,
            way,
            of: 0,
            seed,
            wide,
            thick,
            askew,
            bed,
            rim: g.rim,
            chips,
            corners,
            wear,
            rough: g.rough * if matches!(way, Way::River | Way::Shore) { 0.35 } else { 1.0 },
            facets,
            sides,
            buried,
            dip,
            turned,
            lean,
            forms,
            ball: Ball { centre: [0.0, high, 0.0], radius: whole::ACROSS / 2.0 },
            law,
            sized,
            lots: lots(law, sized),
            // (A way whose smallest are far larger leaves none to the paint.)
            under: if least > PAINTED { [0.0; 3] } else { under_of(way, law, sized[0], seed) },
            round: 1.0 - exp(-f64::from(if g.breaks == Breaks::Lumps { wear.max(2) } else { wear }) / 3.0),
            paint: paint_of(seed, (family, way), place, (its_own, oxygen), g),
            wears: worn_by(seed, (family, way), (wide, wear > 0), oxygen),
        }
    }
    /// How far from a big one's middle nothing else stands, times its size.
    pub fn room(&self) -> f64 {
        if matches!(self.way, Way::Tower | Way::Blade) { ROOM_TALL } else { ROOM }
    }
    /// The form all of its kind are seen as from afar: of middling depth, so that one neither sinks nor rises much as its model gives way to its picture; no
    /// heap, every third of what fell, was thrown or came out of a vent; but broken ice, most of which is heaps.
    pub fn afar(&self) -> usize {
        if self.way == Way::Block {
            return self.forms / 2 + 1;
        }
        let middling = self.forms / 2;
        if middling % 3 == 2 { middling - 1 } else { middling }
    }
    /// How big it is a share of the way from its least to its most: by the logarithm of its size, as its seven bits keep it.
    pub fn size_at(&self, share: f64) -> f64 {
        self.sized[0] * base::sums::pow(self.sized[1] / self.sized[0], share)
    }
}

/// How wide and how thick one 1 m long is: as its rock breaks, bounded by the way it came.
fn axes_of(way: Way, g: &Ranges, pick: &mut impl FnMut([f64; 2]) -> f64) -> (f64, f64) {
    let (wide, thick) = (pick(g.wide), pick(g.thick));
    match way {
        Way::River => (pick([0.62, 0.86]), (0.6 * thick + 0.4 * pick([0.4, 0.62])).clamp(0.22, 0.62)),
        Way::Shore => (pick([0.7, 0.95]), (0.4 * thick + 0.6 * pick([0.22, 0.42])).clamp(0.16, 0.45)),
        Way::Ice => (wide.min(pick([0.58, 0.78])), thick.clamp(0.42, 0.7)),
        // (Broken off a wall or a tower: a block, no plate; what splits in beds or plates stays as thin as it is, or it is made of too many.)
        Way::Block if g.breaks == Breaks::Blocks => (wide.max(0.64), thick.clamp(0.6, 0.86)),
        Way::Wind => (wide.max(0.6), (0.85 * thick).clamp(0.25, 0.6)),
        Way::OldCrater => (wide.max(0.7), thick.clamp(0.45, 0.75)),
        Way::Lava if g.breaks == Breaks::Lumps && pick([0.0, 1.0]) < 0.4 => (pick([0.35, 0.6]), pick([0.34, 0.5])),
        _ => (wide, thick),
    }
}
/// How many of a way's stones lie, by size, and from which size to which, m (docs/plant-maker-plan/06, "How many, by size").
fn law_of(way: Way, family: Family, seed: u32) -> (Law, [f64; 2]) {
    let mut r = Stream::new(seed, SIZES);
    let mut pick = |a: f64, b: f64| a + (b - a) * r.share();
    match way {
        Way::InPlace => (Law::Middle { many: pick(14.0, 34.0), size: pick(1.6, 2.6), spread: 0.5 }, [0.9, 7.0]),
        // (Massive rock breaks into few and large, the rest into many and small: [F189].)
        Way::Fallen => {
            let massive = matches!(family.ranges().breaks, Breaks::Blocks | Breaks::Columns);
            (Law::Power { many: pick(45.0, 110.0), b: if massive { pick(1.5, 2.0) } else { pick(2.1, 2.9) } }, [0.3, 5.0])
        }
        Way::River => (Law::Middle { many: pick(900.0, 2200.0), size: pick(0.26, 0.42), spread: 0.38 }, [0.3, 1.3]),
        Way::Shore => (Law::Middle { many: pick(300.0, 900.0), size: pick(0.24, 0.36), spread: 0.26 }, [0.3, 0.8]),
        Way::Ice => (Law::Power { many: pick(1.0, 3.5), b: pick(1.0, 1.5) }, [1.0, 6.5]),
        Way::Wind => (Law::Ground { k: pick(0.04, 0.16) }, [0.3, 1.6]),
        Way::Frost => (Law::Ground { k: pick(0.05, 0.14) }, [0.3, 1.8]),
        Way::Crater => (Law::Ground { k: pick(0.12, 0.35) }, [0.3, 5.5]),
        Way::OldCrater => (Law::Ground { k: pick(0.02, 0.07) }, [0.3, 3.5]),
        Way::Field => (Law::Ground { k: pick(0.016, 0.04) }, [0.3, 3.0]),
        Way::Lava => (Law::Ground { k: pick(0.04, 0.14) }, [0.3, 3.0]),
        // (Where they stand at all, in crowds: how high, m. Of their blocks, few large, most small.)
        Way::Tower => (Law::Middle { many: pick(55.0, 110.0), size: pick(8.0, 14.0), spread: 0.55 }, [4.0, 40.0]),
        Way::Blade => (Law::Middle { many: pick(110.0, 200.0), size: pick(3.5, 7.0), spread: 0.5 }, [1.6, 18.0]),
        Way::Block => (Law::Power { many: pick(60.0, 115.0), b: pick(2.0, 2.5) }, [0.3, 6.4]),
        // (One in a square kilometre or a few, where its ground is stony: how far from foot to foot, m.)
        Way::Arch => (Law::Middle { many: pick(0.02, 0.05), size: pick(13.0, 19.0), spread: 0.35 }, [8.0, 34.0]),
        Way::Shelter => (Law::Middle { many: pick(0.04, 0.09), size: pick(10.0, 15.0), spread: 0.35 }, [7.0, 26.0]),
    }
}
/// The share of the ground under a kind's painted ones, large, middle and small, its things beginning at `floor`: by its law, and by a river's and a
/// shore's pebbles, which lie about a size of their own (theirs is a cobbles' law, and has none).
fn under_of(way: Way, law: Law, floor: f64, seed: u32) -> [f64; 3] {
    let mut r = Stream::new(seed, PEBBLES);
    let mut pick = |a: f64, b: f64| a + (b - a) * r.share();
    let pebbles = match way {
        Way::River => Some(Law::about(pick(0.03, 0.07), 0.55, pick(0.25, 0.45))),
        Way::Shore => Some(Law::about(pick(0.025, 0.055), 0.35, pick(0.2, 0.4))),
        _ => None,
    };
    let ends = [floor, UNDER[0], UNDER[1], UNDER[2]];
    core::array::from_fn(|i| core::iter::once(law).chain(pebbles).map(|l| l.covers([ends[i + 1], ends[i]])).sum::<f64>().min(UNDER_MOST))
}
fn paint_of(seed: u32, (family, way): (Family, Way), place: &Place, (its_own, oxygen): (bool, bool), g: &Ranges) -> Paint {
    let mut r = Stream::new(seed, PAINT);
    let mut near = |v: f64, by: f64| v * (1.0 + by * (2.0 * r.share() - 1.0));
    let (all, tone) = (near(1.0, 0.07), [near(1.0, 0.025), near(1.0, 0.015), near(1.0, 0.03)]);
    // (Seven of its numbers belonged to a paint no longer there: passed over, so that every stone keeps the look the owner kept.)
    for _ in 0..7 {
        near(0.0, 0.0);
    }
    let able: Vec<V3> = g.colours.iter().filter(|c| oxygen || !c.1).map(|c| c.0).collect();
    let colour = if its_own { [1.0; 3] } else { able.get((near(0.5, 1.0) * able.len() as f64) as usize).copied().unwrap_or([0.5; 3]) };
    let (varnished, big, wet) = (place.varnished(), matches!(way, Way::InPlace | Way::Ice | Way::Arch | Way::Shelter), smooth(0.8, 1.8, place.wets));
    let rolled = matches!(way, Way::River | Way::Shore);
    let broken = matches!(way, Way::Fallen | Way::Frost | Way::Crater | Way::Lava);
    if family == Family::Ice {
        // (Nothing grows on it, no varnish; how fresh it is: with no rain at all there is no air, and it is old and grey. Of its scratches, which it has none of,
        // whether it stands: draw/shaders/stones/ice.wgsl.)
        let none = Paint { colour: core::array::from_fn(|k| colour[k] * all * tone[k]), of_world: false, sheen: 0.0, varnish: 0.0, salt: 0.0, streaks: 0.0, flutes: 0.0, scratches: 0.0, polish: 0.0, fresh: 0.0, lichens: [GREY_LICHEN; 2], lichen: 0.0, moss: 0.0 };
        return Paint { fresh: if way == Way::Blade || place.wets < 0.01 { 0.0 } else { 1.0 }, scratches: f64::from(u8::from(way.rooted())), ..none };
    }
    Paint {
        colour: core::array::from_fn(|k| colour[k] * all * tone[k]),
        of_world: its_own,
        sheen: g.sheen,
        varnish: match way {
            Way::Wind => near(0.85, 0.15) * varnished.max(0.25),
            Way::InPlace | Way::Field | Way::Arch | Way::Shelter => 0.7 * varnished,
            Way::Fallen => 0.4 * varnished,
            _ => 0.0,
        },
        salt: if matches!(way, Way::Wind | Way::Field) { 0.6 * smooth(0.45, 0.15, place.wets) } else { 0.0 },
        streaks: if big { wet * if g.lime { 0.8 } else { 0.35 } } else { 0.0 },
        flutes: if g.lime && !rolled && !broken { wet * near(0.8, 0.2) } else { 0.0 },
        scratches: if way == Way::Ice { near(0.8, 0.2) } else { 0.0 },
        polish: match way {
            Way::Wind => 0.8,
            Way::River | Way::Shore => 0.55,
            _ => 0.3 * g.sheen,
        },
        fresh: if family == Family::Volcanic || g.lime { 0.45 } else { near(0.9, 0.1) },
        lichens: if g.lime { [LIME_LICHEN, ORANGE_LICHEN] } else { [if near(0.5, 1.0) < 0.5 { GREY_LICHEN } else { MAP_LICHEN }, RUST_LICHEN] },
        lichen: if rolled { 0.1 } else if broken { 0.55 } else { 1.0 },
        moss: if rolled { 0.0 } else if broken { 0.45 } else { 1.0 },
    }
}

/// A world's own stones, as its grounds call for them: its bedrock's on most of them; a lava's of its lava and what its vents throw; a river's of what
/// its hills are made of too; an erratic's of a rock from elsewhere, if its crust makes one; what stands on its ice, of ice. Three rocks at the most, and ice, no two kinds alike; sixteen at the
/// most, those of the least land left out.
pub fn stones(seed: u32, grounds: &Grounds) -> Vec<Stone> {
    stones_in(seed, grounds, &super::families::RANGES)
}
/// The same, its rocks' ranges told (`table`: the code's, or as the Ascended Editor saved them).
pub fn stones_in(seed: u32, grounds: &Grounds, table: &Rocks) -> Vec<Stone> {
    let mut r = Stream::new(seed, WORLD);
    let bedrock = Family::of(grounds.rock);
    let can = |f: &Family| *f != bedrock && !matches!(f, Family::Pyroclastic | Family::Ice) && f.needs().is_none_or(|n| grounds.makes.contains(&n));
    let others: Vec<Family> = super::families::FAMILIES.iter().map(|f| f.1).filter(can).collect();
    let foreign = others.get((r.share() * others.len() as f64) as usize).copied();
    // (A lava of its own, but on a basalt world: there what its vents throw.)
    let lava = if bedrock == Family::Volcanic { Family::Pyroclastic } else { Family::Volcanic };
    let has_lava = grounds.ways.iter().any(|w| w.0 == Way::Lava);
    let foreign = foreign.filter(|f| !(has_lava && *f == Family::Volcanic));
    let hardest = |a: Family, b: Family| if table[a as usize].rounds <= table[b as usize].rounds { a } else { b };
    let mut out: Vec<(f64, Stone)> = Vec::new();
    for (of, (way, place)) in grounds.ways.iter().enumerate() {
        let families: Vec<Family> = match way {
            Way::Ice => vec![foreign.unwrap_or(bedrock)],
            Way::Shore => vec![foreign.map_or(bedrock, |f| hardest(bedrock, f))],
            Way::River => core::iter::once(bedrock).chain(foreign).collect(),
            Way::Lava => vec![lava],
            Way::Tower | Way::Blade | Way::Block => vec![Family::Ice],
            _ => vec![bedrock],
        };
        for (n, family) in families.into_iter().enumerate() {
            let own = seed_in(seed_in(seed, NTH), (*way as u32) * 64 + of as u32 * 1024 + family as u32);
            let mut k = Stone { of, ..Stone::of_in(own, (family, *way), place, (family == bedrock, grounds.oxygen), &table[family as usize]) };
            k.wears = worn_by(seed, (family, *way), (k.wide, k.wear > 0), grounds.oxygen);
            // (Two of one way and one rock, no differently worn, are one: the first, wherever either lies.)
            if out.iter().any(|(_, o)| o.way == k.way && o.family == k.family && o.wear.abs_diff(k.wear) < 2) {
                continue;
            }
            out.push((place.share / (1.0 + n as f64), k));
        }
    }
    if out.len() > MOST {
        out.sort_by(|a, b| b.0.total_cmp(&a.0));
        out.truncate(MOST);
        out.sort_by_key(|(_, k)| (k.of, k.family as u32));
    }
    let mut all: Vec<Stone> = out.into_iter().map(|o| o.1).collect();
    // (Eighty forms in all at the most: those with the most give one up first.)
    while all.iter().map(|k| k.forms).sum::<usize>() > ALL_FORMS {
        let most = all.iter().map(|k| k.forms).max().unwrap_or(0);
        if let Some(k) = all.iter_mut().rev().find(|k| k.forms == most) {
            k.forms -= 1;
        }
    }
    all
}
/// Which of a world's kinds lies for a way of its grounds: its own, or the one it is one with (`stones`).
pub fn whose(all: &[Stone], grounds: &Grounds, of: usize) -> Vec<usize> {
    let own: Vec<usize> = (0..all.len()).filter(|k| all[*k].of == of).collect();
    if !own.is_empty() {
        return own;
    }
    (0..all.len()).filter(|k| all[*k].way == grounds.ways[of].0).take(1).collect()
}
