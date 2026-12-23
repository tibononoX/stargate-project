//! The bamboos', the mushrooms', the small plants', the stones' and the climbers' numbers as the Ascended Editor saves them (docs/ascended-editor-plan,
//! A7 to A9, A11, A12; `world::saved`): one table a family, each number's key, where it lies in its form's ranges, its row (its bar's ends and step),
//! read out and laid back by the same line. Their colours, their outlines, their leaves' shapes and their years are their own, never saved.
use ::forms::climbers::Ranges as Climbs;
use ::forms::flora::culms::{BAMBOO_FORMS, BambooForm, Range as Bamboo};
use ::forms::flora::fungi::{self, Ranges as Mushroom};
use ::forms::flora::herbs::{self, Head, Ranges as Herb};
use ::forms::rocks::families::{Breaks, FAMILIES as ROCKS, RANGES, Ranges as Rock};

use crate::saved::Row;

/// The bamboos by name, as their files are, in `BAMBOO_FORMS`' order.
pub const BAMBOO_NAMES: [&str; 5] = ["thicket", "giant", "thorned", "grove", "mountain"];
/// The climbers by name, in `climbers::FORMS`' order (their `name`s: held to them by a test).
pub const CLIMBER_NAMES: [&str; 9] = ["liana", "twiner", "ivy", "shingle climber", "beard lichen", "hanging moss", "perched rosette", "shelf fungus", "aerial roots"];
macro_rules! names {
    ($name:ident, $from:expr, $n:expr) => {
        pub const $name: [&str; $n] = {
            let mut names = [""; $n];
            let mut k = 0;
            while k < $n {
                names[k] = $from[k].0;
                k += 1;
            }
            names
        };
    };
}
names!(MUSHROOM_NAMES, fungi::FORMS, 7);
names!(HERB_NAMES, herbs::FORMS, 36);
names!(ROCK_NAMES, ROCKS, 9);

/// A number as a form's ranges keep it: a range or one, a count or not.
trait Figure: Sized {
    fn told(&self) -> Vec<f64>;
    /// None where the figures are not as many as it has, finite, lowest first, a count under 0.
    fn laid(v: &[f64]) -> Option<Self>;
}
impl Figure for f64 {
    fn told(&self) -> Vec<f64> {
        vec![*self]
    }
    fn laid(v: &[f64]) -> Option<f64> {
        (v.len() == 1 && v[0].is_finite()).then(|| v[0])
    }
}
impl Figure for u32 {
    fn told(&self) -> Vec<f64> {
        vec![f64::from(*self)]
    }
    fn laid(v: &[f64]) -> Option<u32> {
        f64::laid(v).filter(|x| *x >= 0.0).map(|x| x.round() as u32)
    }
}
impl<T: Figure + Copy> Figure for [T; 2] {
    fn told(&self) -> Vec<f64> {
        self.iter().flat_map(Figure::told).collect()
    }
    fn laid(v: &[f64]) -> Option<[T; 2]> {
        (v.len() == 2 && v[0] <= v[1]).then(|| Some([T::laid(&v[..1])?, T::laid(&v[1..])?]))?
    }
}

/// A family's table: its rows; a form's numbers by name; the same form with one of them told by name (none: not one of its, or not as it has it).
macro_rules! table {
    ($rows:ident, $numbers:ident, $with:ident, $of:ty; $($kind:ident $key:literal ($($field:tt)+) $name:literal $help:literal $ends:tt $step:literal $unit:literal;)+) => {
        pub const $rows: &[Row] = &[$(Row::$kind($key, $name, $help, $ends, $step, $unit)),+];
        pub fn $numbers(f: &$of) -> Vec<(&'static str, Vec<f64>)> {
            vec![$(($key, Figure::told(&f.$($field)+))),+]
        }
        pub fn $with(f: &$of, name: &str, v: &[f64]) -> Option<$of> {
            let mut f = *f;
            match name {
                $($key => f.$($field)+ = Figure::laid(v)?,)+
                _ => return None,
            }
            Some(f)
        }
    };
}

table! { BAMBOO_ROWS, bamboo_numbers, bamboo_with, Bamboo;
    range "tall" (tall) "Height" "How tall it grows, m, the least to the most a seed draws (its world's pull and rain shift it)." [1.0, 40.0] 0.5 "m";
    range "girth" (girth) "Culms' width" "How wide its culms are at their foot, cm: from its height, never past these." [0.5, 40.0] 0.5 "cm";
    range "stout" (stout) "Stoutness" "How stout its culms are for their height, against a real bamboo's 1." [0.3, 2.0] 0.05 "";
    one "culms" (culms) "Culms" "How many culms a grown clump has (fewer young, more old)." [3.0, 9.0] 1.0 "";
    range "foot" (foot) "Clump's radius" "How far from its middle its culms come up, m (none: a grove)." [0.0, 4.0] 0.1 "m";
    range "apart" (apart) "Culms apart" "How far apart a grove's single culms stand, m (none: a clump)." [0.0, 4.0] 0.1 "m";
    range "joints" (joints) "Internodes" "How many internodes a culm has, foot to tip." [10.0, 100.0] 1.0 "";
    range "peak" (peak) "Longest at" "Where along a culm its longest internode is: 0 its foot, 1 its tip." [0.2, 0.7] 0.01 "";
    range "short" (short) "Short at its foot" "How many of its lowest internodes are short." [0.0, 12.0] 1.0 "";
    range "line" (line) "Branches from" "How high up it starts to branch, a share of its height." [0.0, 0.9] 0.05 "";
    range "arch" (arch) "Arch" "How far its culms arch over, a share of their height." [0.0, 0.8] 0.01 "";
    range "ridge" (ridge) "Nodes" "How swollen its nodes are." [0.0, 1.0] 0.05 "";
    range "groove" (groove) "Groove" "How deep the groove is over each branch." [0.0, 1.0] 0.05 "";
    range "ring" (ring) "Wax ring" "How white the ring of wax is under each node." [0.0, 1.0] 0.05 "";
    range "hairs" (hairs) "Hairy band" "How pale and hairy the band at each node is." [0.0, 1.0] 0.05 "";
    range "kept" (kept) "Sheaths kept" "How far up its culms it keeps its dry sheaths." [0.0, 1.0] 0.05 "";
    range "leaf" (leaf) "Leaf" "Its leaf's length, m." [0.02, 0.6] 0.01 "m";
    range "narrow" (narrow) "Leaf's width" "Its leaf's width against its length." [0.05, 0.4] 0.01 "";
    one "lean" (own.lean) "Lean" "How far its rim's culms lean out, radians." [0.0, 0.6] 0.01 "rad";
    one "branches" (own.branches) "Branches" "How many branches a culm bears." [0.0, 30.0] 1.0 "";
    one "reach" (own.reach) "Branches' reach" "How long its longest branch is, a share of its culm." [0.02, 0.4] 0.01 "";
    one "droop" (own.droop) "Branches' droop" "How far its branches droop." [0.0, 2.0] 0.1 "";
    one "sprays" (own.sprays) "Sprays" "How many sprays of leaves a culm bears, in full." [10.0, 300.0] 10.0 "";
    one "hang" (own.hang) "Leaves' hang" "How far its leaves hang: 0 out, 1 nearly straight down." [0.0, 1.5] 0.1 "";
    one "cold" (cold) "Cold" "The coldest season it bears, °C on the mean." [-30.0, 20.0] 1.0 "°C";
    one "warm" (warm) "Warmest year" "The warmest year it likes, °C on the mean: fewer worlds past it." [5.0, 40.0] 1.0 "°C";
    one "wet" (wet) "Rain" "The least rain it likes, against what the air dries: fewer worlds under it." [0.0, 2.0] 0.05 "";
    one "odds" (odds) "Odds" "How likely a world's seed draws it among the five." [0.0, 1.0] 0.05 "";
}

table! { MUSHROOM_ROWS, mushroom_numbers, mushroom_with, Mushroom;
    range "cap" (cap) "Cap" "A grown cap's width, m: the wetter its ground, the wider. Never over a hand, 25 cm." [0.01, 0.25] 0.01 "m";
    range "high" (high) "Stem" "Its stem's height, against its cap's width." [0.5, 3.0] 0.05 "";
    range "thick" (thick) "Stem's width" "Its stem's width, against its cap's." [0.03, 0.6] 0.005 "";
    range "boss" (boss) "Boss" "How high the bump on its cap's top is, of the cap's half width." [0.0, 0.4] 0.01 "";
    range "many" (many) "Together" "How many stand together." [1.0, 20.0] 1.0 "";
    range "spread" (spread) "Spread" "How far they spread, in caps' widths." [1.0, 6.0] 0.1 "";
    one "steady" (steady) "All year" "How many of them stand all year where there is no winter, a share." [0.0, 1.0] 0.05 "";
}

table! { HERB_ROWS, herb_numbers, herb_with, Herb;
    range "tall" (tall) "Height" "How high it grows, m: the wetter its ground, the higher." [0.02, 6.0] 0.01 "m";
    range "wide" (wide) "Patch" "How wide its patch is, against its height." [0.2, 12.0] 0.01 "";
    range "many" (many) "Clumps" "How many clumps, domes, stalks or fronds are in it." [1.0, 400.0] 1.0 "";
    range "leaves" (leaves) "Leaves" "How many leaves each has." [0.0, 50.0] 1.0 "";
    range "leaf" (leaf) "Leaf" "How long a leaf is, against its height (a dome's width)." [0.05, 4.0] 0.01 "";
    range "slim" (slim) "Leaf's width" "Half a leaf's width, against its length." [0.005, 0.6] 0.001 "";
    one "lift young" (lift[0]) "Young leaves" "How steeply its youngest leaves rise, radians." [-0.5, 1.6] 0.01 "rad";
    one "lift old" (lift[1]) "Old leaves" "How steeply its oldest leaves rise, radians." [-0.5, 1.6] 0.01 "rad";
    one "droop" (droop) "Droop" "How much its leaves droop to their tips." [0.0, 2.0] 0.05 "";
    range "stems" (stems) "Stems" "How many stems each clump has." [0.0, 20.0] 1.0 "";
    range "pairs" (cut.pairs) "Cut" "How many pairs of lobes a leaf is cut in (none: whole)." [0.0, 50.0] 1.0 "";
    range "deep" (cut.deep) "Cut's depth" "How deep a leaf is cut, to its rib at 1." [0.0, 1.0] 0.05 "";
    range "flowers" (flowers.size) "Flowers" "How big a flower or a head is, m." [0.0, 1.0] 0.001 "m";
    range "flowers many" (flowers.many) "On a stem" "How many flowers a stem bears." [1.0, 8.0] 0.1 "";
    one "flowers at" (flowers.at) "In flower at" "When it flowers: 0 its spring's equinox, 0.25 its summer's solstice." [0.0, 1.0] 0.01 "";
    one "flowers share" (flowers.share) "In flower" "How many of its stems flower at once, a share." [0.0, 1.0] 0.05 "";
    range "straw" (straw) "Straw" "The straw in its green under the Sun." [0.0, 0.6] 0.01 "";
    range "silver" (silver) "Silver" "The silver in its green." [0.0, 0.8] 0.01 "";
    one "stands" (stands) "How thick" "How thick it stands where it grows, a share of its places." [0.0, 1.0] 0.05 "";
}

table! { ROCK_ROWS, rock_numbers, rock_with, Rock;
    range "wide" (wide) "Width" "A broken piece's width, against its length." [0.2, 1.0] 0.01 "";
    range "thick" (thick) "Thickness" "A broken piece's thickness, against its length." [0.05, 1.0] 0.01 "";
    range "askew" (askew) "Askew" "How far off square its cracks run, radians." [0.0, 0.6] 0.01 "rad";
    range "bed" (bed) "Beds" "How thick its beds are, of a block's length (none: none to see)." [0.0, 0.5] 0.01 "";
    one "rim" (rim) "Soft rim" "How wide the soft rim of a broken edge is." [0.0, 0.1] 0.001 "";
    range "chips" (chips) "Edges off" "How many of its edges broke off." [0.0, 12.0] 1.0 "";
    range "corners" (corners) "Corners off" "How many of its corners broke off." [0.0, 12.0] 1.0 "";
    one "rough" (rough) "Rough" "How uneven weather leaves it." [0.0, 0.2] 0.005 "";
    one "rounds" (rounds) "Wears round" "How fast it wears round." [0.0, 1.0] 0.05 "";
    one "flecks" (grain[0]) "Crystals" "How flecked with crystals it is." [0.0, 2.0] 0.05 "";
    one "pits" (grain[1]) "Pits" "How pitted it is." [0.0, 2.0] 0.05 "";
    one "patches" (grain[2]) "Patches" "How uneven its broad patches are." [0.0, 2.0] 0.05 "";
    one "rust" (grain[3]) "Rust" "How much it rusts, where the air has oxygen." [0.0, 1.5] 0.05 "";
    range "beds apart" (beds[0]) "Lines apart" "How far apart its beds, or the cracks it splits along, are painted, m." [0.01, 1.0] 0.005 "m";
    range "beds unlike" (beds[1]) "Lines unlike" "How unlike one another those are." [0.0, 0.5] 0.01 "";
    range "beds dark" (beds[2]) "Lines' dark" "How dark the line between two is." [0.0, 1.0] 0.05 "";
    one "bands" (bands) "Bands" "How strong its straight bands are." [0.0, 1.0] 0.05 "";
    one "sheen" (sheen) "Sheen" "How much it shines." [0.0, 1.0] 0.05 "";
}

table! { CLIMBER_ROWS, climber_numbers, climber_with, Climbs;
    range "girth" (girth) "Stem" "Its thickest stem's radius, m." [0.0, 0.15] 0.001 "m";
    range "many" (many) "How many" "How many ropes, stems, rosettes or shelves are on the most laden tree." [0.0, 30.0] 1.0 "";
    range "high" (high) "How high" "How far up its tree's trunk it goes, a share." [0.0, 1.0] 0.05 "";
    range "long" (long) "Length" "How long a spray of leaves, a strand or a blade is, m." [0.0, 4.0] 0.01 "m";
    range "cover" (cover) "Cover" "How much it covers of what it grows on: the crown, the trunk or the boughs." [0.0, 1.0] 0.05 "";
    range "load" (load) "Trees with it" "How many of its place's trees carry any, a share." [0.0, 1.0] 0.01 "";
}

/// Whether a number does nothing to a form (a climber with no stem of its own, a fern's flowers): the editor leaves its row out. What each does is held by
/// `world/tests/saved_families.rs`, which moves every one of them.
pub fn moot(family: &str, thing: usize, key: &str) -> bool {
    match family {
        "bamboo" => key == "foot" && matches!(BAMBOO_FORMS[thing].1, BambooForm::Grove),
        "mushrooms" => key == "boss" && matches!(fungi::FORMS[thing].1, fungi::Form::Puffball),
        "small-plants" => herb_moot(herbs::FORMS[thing].1, thing, key),
        "stones" => match RANGES[thing].breaks {
            Breaks::Beds | Breaks::Plates => false,
            Breaks::Lumps => matches!(key, "bed" | "askew" | "chips" | "corners"),
            _ => key == "bed",
        },
        "climbers" => {
            let Some(row) = CLIMBER_ROWS.iter().position(|r| r.key == key) else { return false };
            climber_numbers(&::forms::climbers::RANGES[thing])[row].1 == [0.0, 0.0] || key == "cover" && CLIMBER_NAMES[thing] == "perched rosette"
        }
        _ => false,
    }
}
/// The same for a small plant: what its maker (`forms::flora::herbs::shapes`) never looks at.
fn herb_moot(form: herbs::Form, thing: usize, key: &str) -> bool {
    use herbs::Form as F;
    // (No flower: its "flowers" are a cattail's clubs alone.)
    if key.starts_with("flowers") && herbs::RANGES[thing].flowers.head == Head::None {
        return !(form == F::Clubs && key == "flowers");
    }
    if matches!(key, "pairs" | "deep") {
        // (Its leaves are no fronds, cut by its numbers: whorls, thick or grass's blades, skins, pads.)
        let water = matches!(form, F::Reed | F::Plume | F::Clubs | F::Mops | F::Rushes | F::Pads | F::Candles | F::Pencils | F::Knees);
        let whole = matches!(form, F::Horsetail | F::Lichen | F::Cushion | F::Moss | F::Rosette | F::Paddles | F::Hearts);
        return water || whole || matches!(form, F::Tuft | F::Tussock | F::Cotton | F::Feather);
    }
    let none: &[&str] = match form {
        F::Vase | F::Shuttlecock | F::Tongue | F::Paddles | F::Hearts => &["wide", "many", "stems"],
        F::OakFern => &["leaves", "lift young", "stems"],
        F::Bracken => &["lift young", "lift old", "droop", "stems"],
        F::Horsetail => &["slim", "lift young", "lift old", "droop", "stems"],
        F::Moss | F::Lichen => &["leaves", "slim", "lift young", "lift old", "droop", "stems", "straw", "silver"],
        F::Cushion => &["leaves", "slim", "lift young", "lift old", "droop", "stems", "flowers", "flowers many"],
        F::Creeper => &["leaves", "droop", "flowers many"],
        F::Rosette => &["wide", "many", "droop", "flowers many"],
        F::Reed => &["slim", "lift young", "lift old", "droop", "stems", "flowers many"],
        F::Plume => &["wide", "leaves", "leaf", "lift young", "lift old", "droop", "stems", "flowers many"],
        F::Clubs | F::Mops | F::Rushes => &["leaves", "leaf", "slim", "lift young", "lift old", "droop", "stems", "flowers many"],
        F::Pads => &["tall", "leaves", "slim", "lift young", "lift old", "droop", "flowers many"],
        F::Candles => &["leaf", "lift young", "lift old", "droop", "stems"],
        F::Pencils => &["leaves", "leaf", "slim", "lift young", "lift old", "droop", "stems", "straw", "silver"],
        F::Knees => &["leaves", "leaf", "lift young", "lift old", "droop", "stems", "straw", "silver"],
        F::Tuft | F::Tussock | F::Cotton | F::Feather => &["many", "lift old", "flowers many"],
        F::Hummock => &["wide", "many", "leaves", "slim", "lift young", "lift old", "stems"],
        _ => &[],
    };
    none.contains(&key)
}
