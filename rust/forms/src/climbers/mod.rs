//! What climbs a world's trees and hangs from them (the plant maker's slice 8, docs/plant-maker-plan/11-vines-and-lianas.md): lianas, twiners, ivy, big
//! leaves flat on a trunk, beards of lichen, hanging moss, perched rosettes, shelves of fungus, aerial roots. A world has one kind of each form, made from
//! its seed within its form's ranges (`RANGES`); each of its trees' species carries those its place takes, three at most, laid with its wood
//! (`lay.rs`). None unless it is told (`Matter::climbers`): today's trees have none.
//!
//! Every tree of a species and an age is one model: each rope, each string of leaves carries a number of its own, and a tree standing shows those over
//! its own draw (draw/shaders/climbers.wgsl), so that no two are laden alike and most of a wood carries little.
use base::sums::pow;
use serde::{Deserialize, Serialize};

use base::stream::Stream;

use crate::bark::mix;
use crate::grow::{V3, mul};
use crate::pigment::{Colours, green_of};
use crate::place::{TreePlace, TreeWorld, clamp, lerp, within};
use crate::year::Habit;

pub mod creep;
pub(crate) mod lay;

/// The salts of its draws: 6140 to 6159 (`world/tests/salts.rs`).
const GENES: u32 = 6140;
const GREENS: u32 = 6141;
const LOADS: u32 = 6142;
const OWN: u32 = 6143;
pub(crate) const LAID: u32 = 6144;
/// Whether an ivy sheds its leaves.
const SHEDS: u32 = 6153;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Form {
    Liana,
    Twiner,
    Ivy,
    Shingles,
    Beard,
    Moss,
    Nest,
    Shelf,
    Cords,
}
pub const FORMS: [Form; 9] = [Form::Liana, Form::Twiner, Form::Ivy, Form::Shingles, Form::Beard, Form::Moss, Form::Nest, Form::Shelf, Form::Cords];
impl Form {
    pub fn name(self) -> &'static str {
        ["liana", "twiner", "ivy", "shingle climber", "beard lichen", "hanging moss", "perched rosette", "shelf fungus", "aerial roots"][self as usize]
    }
    pub fn ranges(self) -> &'static Ranges {
        &RANGES[self as usize]
    }
    /// Its own ways on a trunk or under its boughs, with no leaf of its own: a beard, moss, a shelf, roots.
    pub fn leafless(self) -> bool {
        matches!(self, Form::Beard | Form::Moss | Form::Shelf | Form::Cords)
    }
}

/// A leaf's shape, as its shader cuts it (draw/shaders/climbers.wgsl): several a card, but `Sail`, a card each, and `Strap`, a rosette's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Leaf {
    Lobed,
    Heart,
    Oval,
    Sail,
    Strap,
}
/// How a rope is through: round, a ribbon that waves (a monkey ladder), strands twisted together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Section {
    Round,
    Ribbon,
    Cable,
}

/// What a form's kinds are drawn within. `girth`: its thickest stem's radius, m; `many`: ropes, stems, rosettes, shelves on the most laden tree; `high`:
/// how far up its host's trunk it goes, a share (a coat); `long`: a card's, a strand's, a blade's length, m; `cover`: how much of its host's crown, of
/// its trunk's skin or of its boughs it covers there; `load`: how many of its place's trees carry any; its leaves' shapes; its sections.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ranges {
    pub girth: [f64; 2],
    pub many: [f64; 2],
    pub high: [f64; 2],
    pub long: [f64; 2],
    pub cover: [f64; 2],
    pub load: [f64; 2],
    pub leaves: &'static [Leaf],
    pub sections: &'static [Section],
}
const NO: [f64; 2] = [0.0; 2];
/// A table of the nine forms' ranges, in `FORMS`' order: the code's (`RANGES`), or as the Ascended Editor saved them (`world::saved`).
pub type Climbing = [Ranges; 9];
/// (Plan 11's tables: Barro Colorado's girths, 1 to 20 ropes a laden tree, some 6; the shares of trees that carry any; beards of 10 to 40 cm, to some m in
/// warm swamps; ivy on 0.05 to 0.9 of a mild wood's trunks.)
pub const RANGES: Climbing = [
    Ranges { girth: [0.03, 0.08], many: [5.0, 11.0], high: NO, long: [0.6, 1.0], cover: [0.35, 1.0], load: [0.3, 0.6], leaves: &[Leaf::Heart, Leaf::Oval], sections: &[Section::Round, Section::Round, Section::Ribbon, Section::Cable] },
    Ranges { girth: [0.01, 0.024], many: [1.0, 3.0], high: [0.6, 0.95], long: [0.4, 0.65], cover: [0.45, 0.9], load: [0.08, 0.25], leaves: &[Leaf::Heart, Leaf::Oval, Leaf::Lobed], sections: &[Section::Round] },
    Ranges { girth: [0.012, 0.03], many: [3.0, 6.0], high: [0.45, 1.0], long: [0.34, 0.5], cover: [0.6, 1.0], load: [0.08, 0.7], leaves: &[Leaf::Lobed, Leaf::Lobed, Leaf::Heart], sections: &[Section::Round] },
    Ranges { girth: [0.01, 0.025], many: [2.0, 4.0], high: [0.35, 0.9], long: [0.3, 0.75], cover: [0.5, 0.95], load: [0.2, 0.5], leaves: &[Leaf::Sail], sections: &[Section::Round] },
    Ranges { girth: NO, many: NO, high: NO, long: [0.12, 0.4], cover: [0.35, 0.9], load: [0.5, 1.0], leaves: &[], sections: &[] },
    Ranges { girth: NO, many: NO, high: NO, long: [0.9, 3.0], cover: [0.5, 1.0], load: [0.4, 0.9], leaves: &[], sections: &[] },
    Ranges { girth: NO, many: [4.0, 9.0], high: NO, long: [0.5, 1.2], cover: [0.6, 1.0], load: [0.3, 0.7], leaves: &[Leaf::Strap], sections: &[] },
    Ranges { girth: NO, many: [6.0, 15.0], high: [0.25, 0.6], long: [0.12, 0.36], cover: NO, load: [0.25, 0.7], leaves: &[], sections: &[] },
    Ranges { girth: [0.01, 0.026], many: [10.0, 24.0], high: NO, long: NO, cover: NO, load: [0.25, 0.6], leaves: &[], sections: &[Section::Round] },
];
/// 92 climbers of 100 twine the right way (anticlockwise seen from above), the hand fixed by the species.
const RIGHT: f64 = 0.92;

/// One kind that climbs or hangs: its numbers within its form's (`Ranges`); `hand`: 1 twining the right way, -1 the other; `falls`: its leaves go
/// with its host's; its leaves' two tones (a beard's, a shelf's own), its wood's.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Climber {
    pub form: Form,
    pub seed: u32,
    pub girth: f64,
    pub many: f64,
    pub high: f64,
    pub long: f64,
    pub cover: f64,
    pub load: f64,
    pub leaf: Leaf,
    pub section: Section,
    pub hand: f64,
    pub falls: bool,
    pub cols: [V3; 2],
    pub wood: V3,
}
/// What a species' trees carry, the most seen first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Climbers {
    pub all: [Option<Climber>; 3],
}
impl Climbers {
    /// How tender what a host carries is, by its tenderest: 0 bears any winter, 1 an ivy's or a twiner's, 2 a liana's, 3 a big leaf's (`Climber::bears`).
    pub fn tender(&self, host: Habit) -> u8 {
        let of = |c: &Climber| match c.bears(host) {
            b if b < -30.0 => 0,
            b if b < 0.0 => 1,
            b if b < 5.0 => 2,
            _ => 3,
        };
        self.all.iter().flatten().map(of).max().unwrap_or(0)
    }
}
/// What stands there to be climbed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
    Broad,
    Giant,
    /// A needled tree: no liana, no ivy of note.
    Needles,
    /// One of a wood in the clouds, or of a temperate rainforest: hung with moss.
    Mossy,
    /// One whose foot stands in a warm swamp.
    Swamp,
}

/// A world's shelves' and beards' own colours: pale to horsehair brown; a shelf's grey to rust.
const BEARDS: [V3; 4] = [[0.56, 0.6, 0.46], [0.63, 0.66, 0.55], [0.42, 0.45, 0.3], [0.22, 0.19, 0.14]];
const MOSSES: [V3; 3] = [[0.47, 0.5, 0.4], [0.38, 0.43, 0.24], [0.3, 0.36, 0.16]];
const SHELVES: [V3; 4] = [[0.42, 0.34, 0.26], [0.6, 0.38, 0.16], [0.35, 0.33, 0.31], [0.66, 0.56, 0.4]];

impl Climber {
    /// A form by its name, drawn by a seed for a place of a world: on every tree of it (the Nature Viewer).
    pub fn of(form: Form, seed: u32, place: &TreePlace, world: &TreeWorld) -> Climber {
        Climber::of_in(form, seed, place, world, form.ranges())
    }
    /// The same, its form's ranges told (as the Ascended Editor saved them).
    pub fn of_in(form: Form, seed: u32, place: &TreePlace, world: &TreeWorld, ranges: &Ranges) -> Climber {
        Climber { load: 1.0, ..Climber::drawn(form, seed, place, world, ranges) }
    }
    /// Whether its leaves fall on such a host: with its host's, so on an evergreen one never.
    pub fn sheds(&self, host: Habit) -> bool {
        self.falls && host != Habit::Keeps
    }
    /// The coldest season it has all its leaves in on such a host, °C, none of it left where it is 2 colder (an ivy is found under no winter of −2 °C); what sheds them,
    /// a lichen, a moss or a fungus bears any. Never 0.
    pub fn bears(&self, host: Habit) -> f64 {
        match self.form {
            _ if self.sheds(host) => -60.0,
            Form::Ivy => -0.1,
            Form::Twiner => -1.0,
            Form::Liana => 3.0,
            Form::Shingles | Form::Nest | Form::Cords => 7.0,
            _ => -60.0,
        }
    }
    fn drawn(form: Form, seed: u32, place: &TreePlace, w: &TreeWorld, f: &Ranges) -> Climber {
        // (Each form's draws its own, whichever others its world has.)
        let own = seed.wrapping_mul(31).wrapping_add(form as u32);
        let mut s = Stream::new(own, GENES);
        let [thick, many, high, long, cover, load] = [f.girth, f.many, f.high, f.long, f.cover, f.load].map(|r| s.between(r[0], r[1]));
        // (A weaker pull hangs its beards longer.)
        let long = if matches!(form, Form::Beard | Form::Moss) { within(long * pow(w.gravity.max(0.05), -0.25), f.long[0], f.long[1]) } else { long };
        let leaf = s.pick(f.leaves).copied().unwrap_or(Leaf::Oval);
        let section = s.pick(f.sections).copied().unwrap_or(Section::Round);
        let hand = if s.share() < RIGHT { 1.0 } else { -1.0 };
        // (Evergreen where its rain never fails; with its host's leaves where one season is dry or its winter cold. An ivy green all year, or where winters are
        // cold one of those that go crimson and bare, as the Virginia creeper and the Boston ivy do.)
        let season = dry_season(place);
        let falls = !form.leafless() && !matches!(form, Form::Ivy | Form::Nest | Form::Shingles) && s.share() < clamp(0.9 * season + if place.coldest() < 6.0 { 0.7 } else { 0.0 });
        let falls = falls || form == Form::Ivy && place.coldest() < 5.0 && Stream::new(own, SHEDS).share() < 0.55;
        // (None keeps its leaves where the winter would kill it.)
        let falls = falls || matches!(form, Form::Ivy | Form::Twiner | Form::Liana) && place.coldest() < -0.5;
        let mut g = Stream::new(own, GREENS);
        let hue = g.share();
        let straw = lerp(0.02, 0.2, hue) + if falls { 0.08 } else { 0.0 };
        let skin = |from: &[V3], g: &mut Stream| {
            let c = g.pick(from).copied().unwrap_or([0.5; 3]);
            let to = 0.85 + 0.3 * g.share();
            [mul(c, to), mul(c, 0.72 * to)]
        };
        let cols = match form {
            Form::Beard => skin(&BEARDS, &mut g),
            // (A plant, however grey: in its world's own pigment, as its leaves are; a lichen and a fungus are of their own.)
            Form::Moss => {
                let own = skin(&MOSSES, &mut g);
                Colours::of(own, w, place, Habit::Keeps, &mut g).cols
            }
            Form::Shelf => skin(&SHELVES, &mut g),
            // (Its leaves darker than its host's: thick, in the shade.)
            _ => Colours::of([mul(green_of(straw), 0.9), mul(green_of(0.4 * straw), 0.72)], w, place, Habit::Keeps, &mut g).cols,
        };
        let bark = mix([0.36, 0.3, 0.24], [0.46, 0.42, 0.36], g.share());
        let wood = if form == Form::Cords { mix(bark, [0.5, 0.42, 0.3], 0.6) } else { bark };
        Climber { form, seed: own, girth: thick, many, high, long, cover, load, leaf, section, hand, falls, cols, wood }
    }
}
/// How much of its year is dry against the rest: 0 the same rain all year, 1 none in one season.
fn dry_season(p: &TreePlace) -> f64 {
    let mean = p.rain.iter().sum::<f64>() / 4.0;
    clamp(1.0 - p.rain.iter().fold(f64::INFINITY, |least, r| least.min(*r)) / mean.max(0.05))
}

/// What a world's trees of one kind carry, by the place they stand in: none where it is too cold, too dry or too open; beards alone in the cold; ivy and
/// twiners in mild woods; lianas, big leaves, rosettes and roots where it is always warm. `seed`: the world's own, so that a form is the same on every
/// kind of its trees; `kind`: the tree's kind, which tells them apart in what they carry.
pub fn climbers(seed: u32, its: (&TreePlace, &TreeWorld), host: Host, kind: u32) -> Option<Climbers> {
    climbers_in(seed, its, host, kind, &RANGES)
}
/// The same, its forms' ranges told (`table`: the code's, or as the Ascended Editor saved them).
pub fn climbers_in(seed: u32, (place, world): (&TreePlace, &TreeWorld), host: Host, kind: u32, table: &Climbing) -> Option<Climbers> {
    let (mean, cold, moist) = (place.mean(), place.coldest(), place.moist());
    if moist < 0.7 || place.open > 0.75 {
        return None;
    }
    let mut own = Stream::new(seed, OWN);
    // (Its world's own: how laden its woods are; what it has of the forms not every world has.)
    let [laden, twines, roots, big]: [f64; 4] = std::array::from_fn(|_| own.share());
    let laden = lerp(0.5, 1.5, laden);
    let mut its = Stream::new(seed.wrapping_add(977u32.wrapping_mul(kind + 1)), LOADS);
    let turn = its.share();
    let season = dry_season(place);
    let wet = clamp((moist - 0.7) / 0.8);
    let mut all: Vec<(Form, f64)> = Vec::with_capacity(6);
    let (tropical, mild) = (mean >= 18.0 && cold >= 9.0, mean > 5.0 && cold > -3.0);
    match host {
        Host::Swamp if mean > 12.0 => all.push((Form::Moss, laden * wet)),
        Host::Swamp => all.push((Form::Beard, 0.6 * laden * wet)),
        // (By its winter, not its mean: perched plants and hanging moss go up a mountain as far as it never freezes; aerial roots not so far.)
        Host::Mossy if cold > 6.0 => {
            let second = if cold <= 9.0 { (Form::Beard, 0.6 * wet) } else { (if roots < 0.6 { Form::Cords } else { Form::Shingles }, laden * wet) };
            all.extend([(Form::Nest, 1.2 * laden), second, (Form::Moss, 0.6 * laden * wet)]);
        }
        Host::Mossy => all.extend([(Form::Beard, 1.2 * wet), (Form::Shelf, 0.8), (Form::Ivy, if mild { 0.4 * laden } else { 0.0 })]),
        Host::Needles => all.extend([(Form::Beard, clamp(1.2 * wet) * if mean < 9.0 { 1.0 } else { 0.4 }), (Form::Shelf, 0.6 * wet)]),
        Host::Broad | Host::Giant if tropical => {
            // (The most where one season is dry.)
            all.push((Form::Liana, laden * (0.8 + 0.6 * season) * clamp((moist - 0.7) / 0.3) * if host == Host::Giant { 1.2 } else { 1.0 }));
            let climb = (Form::Shingles, laden * wet);
            let hang = (Form::Cords, laden * wet);
            let first = if turn < 0.5 { climb } else { hang };
            all.push(if roots < 0.6 { first } else { climb });
            all.push(if big < 0.75 || host == Host::Giant { (Form::Nest, laden * wet) } else { (Form::Shelf, 0.7) });
        }
        Host::Broad | Host::Giant if mild => {
            all.push((Form::Ivy, laden * wet));
            if twines < 0.6 && turn < 0.6 {
                all.push((Form::Twiner, laden));
            }
            all.push((Form::Shelf, 0.8 * wet));
        }
        Host::Broad | Host::Giant => all.extend([(Form::Beard, 0.7 * wet), (Form::Shelf, 0.8 * wet)]),
    }
    let mut c = Climbers::default();
    let some = all.into_iter().filter(|a| a.1 > 0.08).take(3);
    for (slot, (form, by)) in c.all.iter_mut().zip(some) {
        let k = Climber::drawn(form, seed, place, world, &table[form as usize]);
        *slot = Some(Climber { load: clamp(k.load * by), ..k });
    }
    c.all[0].is_some().then_some(c)
}
/// The angle a twiner climbs at round a support so thick (its diameter, m), from the level: steeper on a thin one (71° on the mean at 1 cm, 53 at 4:
/// plan 11, [F219]); never flatter than 50.
pub fn twining(support: f64) -> f64 {
    within(71.0 - 580.0 * (support - 0.01), 50.0, 75.0).to_radians()
}
