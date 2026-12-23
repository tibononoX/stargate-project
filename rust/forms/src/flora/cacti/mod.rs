//! The low cacti (the plant maker's slice 2, docs/plant-maker-plan/04-cacti.md, "The kinds"): a world's own kinds of barrel, globes, cholla and
//! prickly pear, as many as its deserts' place calls for, four at most, no two of one form; their genes set by the place first (its cold, its rain,
//! its pull), then drawn by each kind's own seed within its form's ranges (one table, `RANGES`); each made at its true size in metres, in full and at
//! its middle level, as the flora's plants are (`plant_of`): its skin painted as a ribbed cactus's (mat 35: a crest at each whole uv.x) or a pad's
//! (mat 36: uv in metres), its spines a pale fringe on its crests and joints (cut-out twig cards in its spines' colour), its flowers and fruit on bud
//! cards by its year. Barrels are made leaning to +z, the sun's side, pads facing ±x, east and west: the game turns them.
use std::collections::VecDeque;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use base::stream::Stream;
use base::sums::{cbrt, cos, exp, length, log, pow, round, sin, sqrt};

use super::parts::card;
use super::shrubs::{GROWN, STANDS};
use super::year::{BLOOMS, Blooms, Look, LookNow, look_now};
use super::{Level, Mesh, Plant, STRIDE, Uv, V3, add, cross, dot, mat, mul, plant_of, sub, unit};
use crate::pigment::{Colours, green_of};
use crate::place::{TreePlace, TreeWorld, clamp, lerp, within};
use crate::species::seed_in;
use crate::things::Ball;
use crate::year::Habit;

mod chollas;
mod shapes;
pub use chollas::{CHOLLA_MOST, Cholla, HABITS};
pub(super) use shapes::side_of;
pub use shapes::tubercles_on;
use shapes::*;

/// The plant maker's salts for the low cacti (docs/plant-maker-plan/01: the cacti's are 6020 to 6039, the column's 6020 to 6029, `ribbed`): the
/// world's kinds and its spines; a kind's sizes, its shape, its spines, its colours, its flowers; its model's own draws.
const WORLD: u32 = 6030;
const SIZES: u32 = 6031;
const SHAPE: u32 = 6032;
const SPINES: u32 = 6033;
const COLOURS: u32 = 6034;
const FLOWERS: u32 = 6035;
const MODEL: u32 = 6036;
/// A kind's own seed: `seed_in` its world's by this salt, then by its form's place.
const NTH: u32 = 6037;

/// The most low kinds a world has (plan 08, "Budgets").
pub const MOST: usize = 4;
/// Triangles a kind's model at most, in full and at its middle level (plan 08: some 0.7 MB of specks a kind, its model small).
pub const FULL_MOST: usize = 1500;
pub const MID_MOST: usize = 400;
/// A prickly pear's: its pads are many.
pub const PADS_MOST: [usize; 2] = [2300, 900];
/// What a model is laid out to, under those, so a seed's draws never pass them.
const FULL_AIM: f64 = 1440.0;
const MID_AIM: f64 = 390.0;
/// The coldest hours of a desert's year under its coldest season's mean, °C (~: clear nights, a cold snap; Tucson's January 11 °C, its
/// usual yearly low −3).
pub const FROST: f64 = 13.0;
/// How far a barrel's tip turns from due south, one standard deviation: 77 % of them within 15° of it (F175). The model leans to +z exactly; the
/// game turns each one by its own share of this.
pub const LEAN_SPREAD: f64 = 12.5 * PI / 180.0;
/// The golden angle (Vogel's, 137.5°).
pub const GOLDEN: f64 = 2.399_963_229_728_653;
/// Every bud a flower or a fruit: a bud's own number is under 0.449 (`Level::own`).
const FULL: f64 = 0.45;

/// A low cactus's form (plan 04, "The kinds").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LowForm {
    /// The barrel: one short ribbed tube, leaning to the sun.
    Barrel,
    /// A mound of heads: *Mammillaria*'s tubercles on the golden angle, or a hedgehog's ribs.
    Globes,
    /// A cholla: short joints branched again and again into a crown, its old wood bare, dropped joints round its foot; five ways of growing (`HABITS`).
    Cholla,
    /// A prickly pear: pads, each from the upper rim of another.
    Pads,
}
/// The four, by name, as a viewer asks for them.
pub const LOW_FORMS: [(&str, LowForm); 4] = [("barrel", LowForm::Barrel), ("globes", LowForm::Globes), ("cholla", LowForm::Cholla), ("pads", LowForm::Pads)];
impl LowForm {
    pub fn name(self) -> &'static str {
        LOW_FORMS[self as usize].0
    }
    pub fn ranges(self) -> &'static Ranges {
        &RANGES[self as usize]
    }
}

/// A table of the four forms' ranges, in `LOW_FORMS`' order: the code's (`RANGES`), or as the Ascended Editor saved them (`world::saved`).
pub type Lows = [Ranges; 4];

/// The spines' colours a world may give: yellow, red, white, grey, black.
pub const SPINE_COLOURS: [V3; 5] = [[0.86, 0.76, 0.42], [0.62, 0.27, 0.18], [0.9, 0.88, 0.82], [0.62, 0.6, 0.56], [0.2, 0.17, 0.15]];
const YELLOW: usize = 0;
const RED: usize = 1;
const WHITE: usize = 2;
const GREY: usize = 3;
const BLACK: usize = 4;

/// A form's ranges (plan 04, "The kinds", "Genes"): its model's height, m, under the Earth's pull (its stands drawn from half of it to a fifth over,
/// within it); a part's size, m (a barrel's width, a head's, a joint's length, a pad's); how many parts (a barrel's 1, heads, the most joints or pads);
/// its shape (an old barrel's length over its width, a head's height over its width, a joint's thickness over its length, a pad's width over its
/// length); its girth a rib, m, and its ribs (none: no ribs); its spines' cover (0 green, stars on its crests; 0.7 a white or golden fuzz); its lean,
/// radians; its kinds' coldest hours, °C, the hardiest's and the tenderest's; the straw in its green under the Sun; which of a world's flowers'
/// colours its flowers take (the cups', the globes'); its spines' colours, liked first to last; its fruit's colour; the moment of its year it
/// flowers in (0 its spring's equinox), its fruit the next, so much of it kept the one after.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ranges {
    pub tall: [f64; 2],
    pub part: [f64; 2],
    pub parts: [f64; 2],
    pub shape: [f64; 2],
    pub rib_every: [f64; 2],
    pub ribs: [u32; 2],
    pub spines: [f64; 2],
    pub lean: [f64; 2],
    pub cold: [f64; 2],
    pub straw: [f64; 2],
    pub blooms: &'static [usize],
    pub likes: [usize; 5],
    pub fruit: V3,
    pub flowers: usize,
    pub kept: f64,
}
/// The table (F169 to F178): barrels 0.3 to 3 m, young ones a little taller than wide, old ones 2 to 6 times, 13 to 28 ribs, *F. wislizeni*'s −10 °C, its yellow fruit
/// kept all winter; *Mammillaria* heads 5 to 20 cm in mounds of 3 to 100, a hedgehog's 4 to 26 ribs; chollas 0.3 to 4 m, joints of 6 to 30 cm, as
/// their way of growing has them within these (`chollas::HABITS`, whose fruit's colour is theirs); prickly pears of 15 to 30 cm pads, *O. fragilis*'s −29 °C, purple-red fruit.
pub const RANGES: Lows = [
    Ranges {
        tall: [0.35, 3.0],
        part: [0.25, 0.8],
        parts: [1.0, 1.0],
        shape: [1.3, 5.95],
        rib_every: [0.06, 0.1],
        ribs: [13, 28],
        spines: [0.25, 0.6],
        lean: [0.12, 0.4],
        cold: [-10.0, -4.0],
        straw: [0.18, 0.32],
        blooms: &[0, 1],
        likes: [RED, YELLOW, GREY, WHITE, BLACK],
        fruit: [0.86, 0.74, 0.22],
        flowers: 1,
        kept: 0.3,
    },
    Ranges {
        tall: [0.03, 0.6],
        part: [0.05, 0.2],
        parts: [3.0, 100.0],
        shape: [0.8, 2.5],
        rib_every: [0.02, 0.04],
        ribs: [4, 26],
        spines: [0.25, 0.7],
        lean: [0.0, 0.0],
        cold: [-8.0, -2.0],
        straw: [0.15, 0.3],
        blooms: &[1],
        likes: [WHITE, YELLOW, GREY, RED, BLACK],
        fruit: [0.78, 0.14, 0.16],
        flowers: 0,
        kept: 0.2,
    },
    Ranges {
        tall: [0.3, 4.0],
        part: [0.06, 0.3],
        parts: [60.0, 300.0],
        shape: [0.04, 0.5],
        rib_every: [0.0, 0.0],
        ribs: [0, 0],
        spines: [0.1, 0.7],
        lean: [0.0, 0.0],
        cold: [-24.0, -6.0],
        straw: [0.22, 0.38],
        blooms: &[1, 0],
        likes: [WHITE, YELLOW, GREY, RED, BLACK],
        fruit: [0.72, 0.76, 0.3],
        flowers: 0,
        kept: 0.3,
    },
    Ranges {
        tall: [0.3, 3.5],
        part: [0.15, 0.3],
        parts: [14.0, 90.0],
        shape: [0.6, 0.85],
        rib_every: [0.0, 0.0],
        ribs: [0, 0],
        spines: [0.0, 0.3],
        lean: [0.0, 0.0],
        cold: [-29.0, -6.0],
        straw: [0.25, 0.4],
        blooms: &[0],
        likes: [YELLOW, WHITE, GREY, RED, BLACK],
        fruit: [0.6, 0.12, 0.28],
        flowers: 1,
        kept: 0.15,
    },
];

/// How much taller a world's pull lets a cactus stand: g^(−1/3), within the trees' reach (`Mark::reach`).
pub fn pull(gravity: f64) -> f64 {
    within(cbrt(1.0 / gravity.max(0.01)), 0.7, 1.35)
}

/// A low kind: its genes, then what its model is (its height, m, and its width; how many times smaller it is drawn for a model a metre high; its
/// stands' sizes, m, least and how much more, as `things::sized`; the room it keeps, times its size, as `things::room`; its ball for a model a metre
/// high, as `things::balls`), its year and which of its world's flowers' colours its flowers take.
#[derive(Clone, Debug, PartialEq)]
pub struct LowCactus {
    pub form: LowForm,
    pub seed: u32,
    /// Its model's height, m, and its widest across it.
    pub tall: f64,
    pub wide: f64,
    /// A part's size, m (a barrel's width, a head's, a joint's length, a pad's length) and its shape (`Ranges::shape`); a barrel's length along
    /// its axis, m; or a cholla's or a pad's height laid out to.
    pub part: f64,
    pub shape: f64,
    pub long: f64,
    /// Its parts: a barrel's 1, its heads, the most joints or pads it grows.
    pub parts: u32,
    /// Its ribs (a *Mammillaria*'s, a cholla's, a pad's none) and how deep, of the radius.
    pub ribs: u32,
    pub deep: f64,
    /// Its spines' cover, 0 to 0.7, and their colour.
    pub spines: f64,
    pub spine: V3,
    /// Its skin, under its star.
    pub skin: V3,
    /// How far it leans to the sun's side, radians.
    pub lean: f64,
    /// Its flowers' own colour (its world's, where given: `bloom`), its fruit's.
    pub flower: V3,
    pub fruit: V3,
    /// The coldest hours it lives through, °C.
    pub cold: f64,
    pub scale: f64,
    pub sized: [f64; 2],
    pub room: f64,
    pub ball: Ball,
    pub year: [Look; 4],
    pub bloom: Option<usize>,
    /// A cholla's way of growing.
    pub cholla: Option<Cholla>,
}

/// A world's own low cacti where its deserts are such a place: as many forms as the place calls for (its cold first: a form only where its
/// hardiest lives through the coldest hours; then its warmth and rain), `room` at most and never over four, no two of a form; none where it is too
/// cold for every form.
pub fn low_cacti(seed: u32, place: &TreePlace, world: &TreeWorld, room: usize) -> Vec<LowCactus> {
    low_cacti_in(seed, place, world, room, &RANGES)
}
/// The same, its forms' ranges from `table` (as saved, `world::saved`).
pub fn low_cacti_in(seed: u32, place: &TreePlace, world: &TreeWorld, room: usize, table: &Lows) -> Vec<LowCactus> {
    let frost = place.coldest() - FROST;
    let mut w = Stream::new(seed, WORLD);
    let draws: [f64; 4] = core::array::from_fn(|_| w.share());
    let (dry, warm) = (clamp(1.0 - place.moist() / 0.6), clamp((place.mean() - 5.0) / 20.0));
    // (How well each form fits the place: barrels where warm and dry, globes small and many anywhere, chollas warm, pads hardiest and in the less dry.)
    let fit = [(0.3 + 0.7 * warm) * (0.5 + 0.5 * dry), 0.7 + 0.3 * dry, (0.2 + 0.8 * warm) * (0.4 + 0.6 * dry), 0.6 + 0.4 * (1.0 - dry)];
    let can: Vec<usize> = (0..4).filter(|k| table[*k].cold[0] <= frost).collect();
    let mut chosen: Vec<usize> = can.iter().copied().filter(|k| draws[*k] < 0.35 + 0.5 * fit[*k]).collect();
    if chosen.is_empty()
        && let Some(best) = can.iter().copied().fold(None, |best: Option<usize>, k| if best.is_none_or(|b| fit[k] > fit[b]) { Some(k) } else { best })
    {
        chosen.push(best);
    }
    chosen.sort_by(|a, b| fit[*b].total_cmp(&fit[*a]).then(a.cmp(b)));
    chosen.truncate(room.min(MOST));
    chosen.sort_unstable();
    chosen.into_iter().map(|k| LowCactus::drawn((LOW_FORMS[k].1, None), (seed_in(seed_in(seed, NTH), k as u32), seed), place, world, &table[k])).collect()
}

/// The world's two spines' colours, by its seed.
fn spines_of(world: u32) -> [usize; 2] {
    let mut w = Stream::new(world, SPINES);
    let first = ((w.share() * 5.0) as usize).min(4);
    [first, (first + 1 + ((w.share() * 4.0) as usize).min(3)) % 5]
}

impl LowCactus {
    /// A kind of a form asked for by name, whatever the place (the Nature Viewer's): drawn as a world's kind of it is, its seed its own; where the
    /// place is too cold for it, as hardy as its form allows.
    pub fn of(form: LowForm, seed: u32, place: &TreePlace, world: &TreeWorld) -> LowCactus {
        LowCactus::of_in(form, seed, place, world, form.ranges())
    }
    /// The same, its form's ranges `ranges` (as saved, `world::saved`).
    pub fn of_in(form: LowForm, seed: u32, place: &TreePlace, world: &TreeWorld, ranges: &Ranges) -> LowCactus {
        LowCactus::drawn((form, None), (seed, seed), place, world, ranges)
    }
    /// A cholla of a way of growing asked for by name (`HABITS`), whatever the place.
    pub fn cholla_of(way: usize, seed: u32, place: &TreePlace, world: &TreeWorld, ranges: &Ranges) -> LowCactus {
        LowCactus::drawn((LowForm::Cholla, Some(way)), (seed, seed), place, world, ranges)
    }

    /// Its genes by its own seed within its form's ranges `f` and its place (its world's seed for its spines); then its model made once, measured.
    fn drawn((form, way): (LowForm, Option<usize>), (own, world_seed): (u32, u32), place: &TreePlace, w: &TreeWorld, f: &Ranges) -> LowCactus {
        let g = pull(w.gravity);
        let (mut s, mut sh) = (Stream::new(own, SIZES), Stream::new(own, SHAPE));
        let dry = clamp(1.0 - place.moist() / 0.6);
        let frost = place.coldest() - FROST;
        let cholla = (form == LowForm::Cholla).then(|| Cholla::drawn(&mut sh, way, frost, g));
        // (What both its form and its way of growing allow; its way's nearest where they part.)
        let both = |of: [f64; 2], own: [f64; 2]| [of[0].clamp(own[0], own[1]), of[1].clamp(own[0], own[1])];
        // (Its part, its shape, its length or height, its parts, its ribs, its lean.)
        let (part, shape, long, parts, ribs, lean) = match form {
            LowForm::Barrel => {
                // (An old barrel's length along its axis over its width first, then its length within what both allow; its ribs by its girth.)
                let lean = sh.between(f.lean[0], f.lean[1]);
                // (More of them squat than tall: the tallest of a world's are its oldest.)
                let shape = lerp(f.shape[0], f.shape[1], pow(sh.share(), 2.0));
                let lo = (f.tall[0] / cos(lean)).max(f.part[0] * shape);
                let hi = f.tall[1].min(f.part[1] * shape);
                let long = s.between(lo, hi) * g;
                let part = long / shape;
                let ribs = (round(PI * part / sh.between(f.rib_every[0], f.rib_every[1])) as u32).clamp(f.ribs[0], f.ribs[1]);
                (part, shape, long, 1, ribs, lean)
            }
            LowForm::Globes => {
                // (Small and many, or big and few: its heads' count drawn evenly in its logarithm, their width from it.)
                let many = s.share();
                let parts = round(exp(log(f.parts[0]) + many * log(f.parts[1] / f.parts[0]))) as u32;
                let t = log(f64::from(parts) / f.parts[0]) / log(f.parts[1] / f.parts[0]);
                let part = within(lerp(f.part[1], f.part[0], t) * s.between(0.85, 1.15), f.part[0], f.part[1]) * g;
                let tubercled = sh.share() < 0.55;
                let shape = if tubercled { sh.between(f.shape[0], 1.6) } else { sh.between(1.0, f.shape[1]) };
                let every = sh.between(f.rib_every[0], f.rib_every[1]);
                let ribs = if tubercled { 0 } else { (round(PI * part / every) as u32).clamp(f.ribs[0], f.ribs[1]) };
                (part, shape, 0.0, parts, ribs, 0.0)
            }
            LowForm::Cholla | LowForm::Pads => {
                // (Laid out to under its top: its flowers stand a little over its last pads and joints. A cholla's as its way of growing has them.)
                let ways = cholla.as_ref().map(Cholla::habit);
                let (tall, part) = ways.map_or((f.tall, f.part), |h| (both(h.tall, f.tall), both(h.joint, f.part)));
                let long = s.between(tall[0], tall[1].min(0.97 * f.tall[1])) * g;
                let part = s.between(part[0], part[1]) * g;
                // (A prickly pear no more than some eight of its pads high: past that its few would stand in chains.)
                let long = if ways.is_none() { long.min(8.0 * part) } else { long };
                let high = clamp((long / g - tall[0]) / (tall[1] - tall[0]).max(1e-6));
                let parts = round(lerp(f.parts[0], f.parts[1], ways.map_or(high, |h| lerp(h.many[0], h.many[1], high)))) as u32;
                let shape = cholla.as_ref().map_or_else(|| sh.between(f.shape[0], f.shape[1]), |c| within(c.thick / part, f.shape[0], f.shape[1]));
                (part, shape, long, parts, 0, 0.0)
            }
        };
        let cholla = cholla.map(|c| Cholla { thick: shape * part, ..c });
        // (Its valleys as deep as its place is dry; spines thicker where it is cold, wool against the frost.)
        let deep = within(0.06 + 0.09 * dry + sh.between(-0.01, 0.01), 0.06, 0.15);
        let mut sp = Stream::new(own, SPINES);
        let cover = cholla.as_ref().map_or(f.spines, |c| both(c.habit().cover, f.spines));
        let spines = (sp.between(cover[0], cover[1]) + 0.12 * clamp((5.0 - place.coldest()) / 20.0)).min(0.7);
        let pair = spines_of(world_seed);
        let rank = |c: usize| f.likes.iter().position(|l| *l == c).unwrap_or(5);
        let (liked, other) = if rank(pair[0]) <= rank(pair[1]) { (pair[0], pair[1]) } else { (pair[1], pair[0]) };
        let spine = SPINE_COLOURS[if sp.share() < 0.7 { liked } else { other }];
        let spine = if cholla.is_some() { core::array::from_fn(|i| lerp(spine[i], chollas::SHEATH[i], 0.84)) } else { spine };
        // (Its green its world's under its star, as a tree's: wax where dry and bright; `Colours::of`.)
        let mut c = Stream::new(own, COLOURS);
        let straw = c.between(f.straw[0], f.straw[1]);
        let skin = Colours::of([green_of(straw), green_of(straw + 0.12)], w, place, Habit::Dry, &mut c).cols[0];
        let mut fl = Stream::new(own, FLOWERS);
        let bloom = f.blooms[((fl.share() * f.blooms.len() as f64) as usize).min(f.blooms.len() - 1)];
        let flower = BLOOMS[bloom][((fl.share() * BLOOMS[bloom].len() as f64) as usize).min(BLOOMS[bloom].len() - 1)];
        let hardy = cholla.as_ref().map_or(f.cold[0], |c| c.habit().cold.max(f.cold[0]));
        let cold = s.between(hardy, f.cold[1].min(frost).max(hardy));
        let fruit = cholla.as_ref().map_or(f.fruit, |c| c.habit().fruits);
        let mut k = LowCactus {
            form,
            seed: own,
            tall: 0.0,
            wide: 0.0,
            part,
            shape,
            long,
            parts,
            ribs,
            deep,
            spines,
            spine,
            skin,
            lean,
            flower,
            fruit,
            cold,
            scale: 1.0,
            sized: [0.0, 0.0],
            room: 0.0,
            ball: Ball { centre: [0.0; 3], radius: 0.0 },
            year: year_of(f, flower, fruit),
            bloom: Some(bloom),
            cholla,
        };
        k.measure(&k.plants(), g, f);
        k
    }

    /// Its height and width from its model, a cholla's grown one; its scale, its stands' sizes, its room and its ball by them.
    fn measure(&mut self, plants: &[Plant], g: f64, f: &Ranges) {
        let (mut tall, mut reach) = (0f64, 0f64);
        for c in plants[GROWN.min(plants.len() - 1)].full.chunks_exact(STRIDE) {
            let (x, y, z) = (f64::from(c[0]), f64::from(c[1]), f64::from(c[2]));
            tall = tall.max(y);
            if y >= 0.0 {
                reach = reach.max(sqrt(x * x + z * z));
            }
        }
        let (lo, hi) = (f.tall[0] * g, f.tall[1] * g);
        // (Several plants a kind: its young and its old are among them, its stands' sizes nearer each other.)
        let own = if plants.len() > 1 { [0.8, 1.15] } else { [0.5, 1.2] };
        let least = lo.max(own[0] * tall).min(tall);
        (self.tall, self.wide, self.scale) = (tall, 2.0 * reach, 1.0 / tall);
        self.sized = [least, hi.min(own[1] * tall).max(least) - least];
        self.room = reach / tall;
        self.ball = ball_from(&plants.iter().map(|p| &p.full[..]).collect::<Vec<_>>(), self.scale);
    }

    /// Its name among the things.
    pub fn name(&self) -> &'static str {
        self.form.name()
    }
    /// Its model, in full and at its middle level, as a plant of the flora's is (`Kind::plant`); a cholla's grown one.
    pub fn made(&self) -> Plant {
        self.plant(GROWN)
    }
    /// How many plants it is (`STANDS`): a cholla's, as a bush's; one of the others.
    pub fn stands(&self) -> usize {
        if self.cholla.is_some() { STANDS } else { 1 }
    }
    /// All of them.
    pub fn plants(&self) -> Vec<Plant> {
        (0..self.stands()).map(|nth| self.plant(nth)).collect()
    }
    fn plant(&self, nth: usize) -> Plant {
        plant_of(|l| match self.form {
            LowForm::Barrel => barrel(self, l),
            LowForm::Globes => globes(self, l),
            LowForm::Cholla => chollas::cholla(self, nth, l),
            LowForm::Pads => pads(self, l),
        })
    }
    /// Its colour from far: its skin's; a cholla's through its coat of spines, its old wood with it.
    pub fn seen(&self) -> V3 {
        let Some(c) = &self.cholla else { return self.skin };
        let coat = 0.25 + 0.5 * self.spines / 0.7;
        core::array::from_fn(|i| lerp(lerp(self.skin[i], self.spine[i], coat), c.old[i], 0.18))
    }
    /// Its year, its flowers in its world's colour (none given: its own), as `Kind::year_in`.
    pub fn year_in(&self, blooms: Option<&Blooms>) -> [Look; 4] {
        let Some(colour) = blooms.zip(self.bloom).map(|(b, of)| b[of]) else { return self.year };
        self.year.map(|l| Look { bloom: l.bloom.map(|b| (colour, b.1)), ..l })
    }
    /// Its look at `phase` of its year.
    pub fn look(&self, phase: f64, blooms: Option<&Blooms>) -> LookNow {
        look_now(&self.year_in(blooms), phase)
    }
    /// The look its picture is painted in: its year's most in flower.
    pub fn picture_look(&self, blooms: Option<&Blooms>) -> Look {
        let year = self.year_in(blooms);
        let share = |l: &Look| l.bloom.map_or(0.0, |b| b.1);
        year.iter().fold(year[1], |best, l| if share(l) > share(&best) { *l } else { best })
    }
    /// A cholla's plant's joints (`stands`): from where to where, how thick its stem is and how far its spines stand out of it, m; none of the other forms.
    pub fn joints(&self, nth: usize) -> Vec<(V3, V3, [f64; 2])> {
        self.grown(nth).iter().map(|j| (j.a, j.b, [j.r, j.coat])).collect()
    }
    /// A prickly pear's pads: from where it grew to its tip, m, and which it grew from (none: the ground); none of the other forms.
    pub fn pads(&self) -> Vec<(V3, V3, Option<usize>)> {
        let all = if self.form == LowForm::Pads { pads_of(self) } else { Vec::new() };
        all.iter().map(|p| (p.rim(PI), p.rim(0.0), Some(p.from).filter(|f| *f != usize::MAX))).collect()
    }
    /// A *Mammillaria*'s tubercles, each head's (where its model has them, in full): their middles on the head, its foot's middle 0 and its axis y,
    /// their radii.
    pub fn tubercles(&self) -> Vec<Vec<(V3, f64)>> {
        if self.form != LowForm::Globes || self.ribs != 0 {
            return Vec::new();
        }
        let heads = heads_of(self);
        let per = budget(heads.len(), FULL_AIM, 3);
        heads.iter().filter_map(|h| tubercled(per).map(|most| tubercles_on(h.r, h.h, TUBERCLE * h.r, most))).collect()
    }
}

/// Green all year; its flowers in their moment, its fruit the next, some kept the one after.
fn year_of(f: &Ranges, flower: V3, fruit: V3) -> [Look; 4] {
    let plain = Look { tone: [[1.0; 3]; 2], leaves: 1.0, bloom: None, fruit: None, on_buds: false };
    let mut year = [plain; 4];
    year[f.flowers].bloom = Some((flower, FULL));
    year[(f.flowers + 1) % 4].fruit = Some((fruit, FULL));
    if f.kept > 0.0 {
        year[(f.flowers + 2) % 4].fruit = Some((fruit, f.kept));
    }
    year
}

/// The ball that holds what of it is over its ground, whichever of its plants it is and however it is turned (one plant: as it stands), for a model a
/// metre high (as `things::balls` has a plant's).
pub(super) fn ball_from(plants: &[&[f32]], scale: f64) -> Ball {
    let at = |c: &[f32]| -> V3 {
        let p: [f32; 3] = core::array::from_fn(|k| (f64::from(c[k]) * scale) as f32);
        [f64::from(p[0]), f64::from(p[1]).max(0.0), f64::from(p[2])]
    };
    let several = plants.len() > 1;
    let corners = || plants.iter().flat_map(|p| p.chunks_exact(STRIDE));
    let (mut low, mut high) = ([f64::INFINITY, 0.0, f64::INFINITY], [f64::NEG_INFINITY, 0.0, f64::NEG_INFINITY]);
    for c in corners() {
        let p = at(c);
        for k in 0..3 {
            (low[k], high[k]) = (low[k].min(p[k]), high[k].max(p[k]));
        }
    }
    let middle: V3 = core::array::from_fn(|k| low[k] + (high[k] - low[k]) * 0.5);
    let centre = if several { [0.0, middle[1], 0.0] } else { middle };
    let radius = corners().map(|c| length(sub(at(c), centre))).fold(0.0, f64::max);
    Ball { centre, radius }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tubercle placed by the collision model touches none before it, and a head holds dozens.
    #[test]
    fn tubercles_never_overlap() {
        let t = tubercles_on(0.06, 0.07, TUBERCLE * 0.06, 89);
        assert!(t.len() >= 20, "{}", t.len());
        for (i, (a, ra)) in t.iter().enumerate() {
            for (b, rb) in &t[..i] {
                assert!(length(sub(*a, *b)) >= (ra + rb) * (1.0 - 1e-9));
            }
        }
    }
}
