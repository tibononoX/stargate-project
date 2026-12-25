//! What a wood, a shore and termites leave on the ground (docs/plant-maker-plan/19-what-is-left.md): a world's own old stumps, snapped or rotted, of
//! its own trees; the driftwood of them on its shores; the mounds of those the wind tore up, each beside its pit; its termites' mounds, by how
//! those of its savanna build (`mounds`; docs/plant-maker-plan/25-termite-mounds.md). No stump is sawn: nobody lives there who could have cut it. Each is four of its kind, so that two side by side are
//! not one twice, made at their true size in metres as the flora's plants are (`plant_of`); painted by draw/shaders/remains.wgsl.
use base::stream::Stream;
use base::sums::{cos, exp, power, round, sin};

use super::year::{Look, LookNow, look_now};
use super::{Plant, V3, plant_of};
use crate::place::{TreePlace, TreeWorld, clamp, lerp, within};
use crate::species::seed_in;
use crate::things::Ball;

mod mounds;
mod shapes;

/// The plant maker's salts for what is left (docs/plant-maker-plan/01: 6160 to 6179): which termites; a kind's sizes; its colours; its models.
const WORLD: u32 = 6160;
const SIZES: u32 = 6161;
const COLOURS: u32 = 6162;
const MODEL: u32 = 6163;
/// A kind's own seed: `seed_in` its world's by this salt, then by its form's place.
const NTH: u32 = 6164;

/// How many of a kind are made.
pub const EACH: usize = 4;
/// Triangles one has at most, in full and at its middle level.
pub const MOST: [usize; 2] = [3200, 1400];

/// What is left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// What stands of a tree the wind snapped, or the years rotted.
    Stump,
    /// A trunk the sea brought back: no bark, silver, worn round.
    Drift,
    /// The earth a tree's roots tore up as it fell, beside the pit it left.
    Uprooted,
    /// A termites' mound.
    Nest,
    /// One of those that build small, in the grass.
    SmallNest,
}
pub const FORMS: [(&str, Form); 5] =
    [("stump", Form::Stump), ("driftwood", Form::Drift), ("uprooted mound", Form::Uprooted), ("termite mound", Form::Nest), ("small termite mound", Form::SmallNest)];

/// How termites build, each after a real one's (docs/plant-maker-plan/25-termite-mounds.md): five build big, two small.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Nest {
    /// A wide hollow cone, a blunt spire out of it, leaning to the noon sun.
    Spire,
    /// Thin walls out from a core, each ending in a blunt turret, gullies between them.
    Cathedral,
    /// Blunt columns grown together, bulb on bulb.
    Columns,
    /// A thin wall that shows its edge to the noon sun: its faces east and west.
    Blade,
    /// A wide low swell with open shafts, one of them a chimney.
    Shafts,
    /// Low, round and lumpy, in the grass.
    Dome,
    /// Mushrooms of mud: a small post under a cap that sheds the rain, or one over another.
    Capped,
}
pub const NESTS: [(&str, Nest); 7] = [
    ("spire", Nest::Spire),
    ("cathedral", Nest::Cathedral),
    ("columns", Nest::Columns),
    ("blade", Nest::Blade),
    ("open shafts", Nest::Shafts),
    ("dome", Nest::Dome),
    ("mushrooms", Nest::Capped),
];
impl Nest {
    /// Whether it is one of the small ones.
    pub fn small(self) -> bool {
        matches!(self, Nest::Dome | Nest::Capped)
    }
    /// How likely a savanna's termites are to build so, by its rain over what its air could dry up: rain wears a thin wall down, a cap sheds it; shafts
    /// stand open where little falls in; a blade stands where the ground floods for a season.
    fn fits(self, moist: f64) -> f64 {
        let dry = clamp(1.3 - moist);
        match self {
            Nest::Spire => 0.7 + 0.4 * dry,
            Nest::Cathedral => 1.1 - 0.4 * dry,
            Nest::Columns => 0.8,
            Nest::Blade => 0.15 + 0.5 * (1.0 - dry),
            Nest::Shafts => 0.2 + 0.6 * dry,
            Nest::Dome => 0.8,
            // (A savanna is dry by its nature: none gets the rain its air could take. The wetter half of them.)
            Nest::Capped => 1.2 * clamp(2.5 * (moist - 0.45)),
        }
    }
    /// How high one of middling size stands, m, at the Earth's weight.
    fn high(self) -> [f64; 2] {
        match self {
            Nest::Spire => [2.0, 3.2],
            Nest::Cathedral => [2.6, 4.2],
            Nest::Columns => [2.2, 3.6],
            Nest::Blade => [1.8, 3.0],
            Nest::Shafts => [1.0, 1.8],
            Nest::Dome => [0.4, 0.9],
            Nest::Capped => [0.35, 0.6],
        }
    }
    /// How far from its middle it stops a walker, of its height.
    fn stops(self) -> f64 {
        match self {
            Nest::Spire | Nest::Capped => 0.25,
            Nest::Cathedral => 0.22,
            Nest::Columns => 0.28,
            Nest::Blade => 0.2,
            Nest::Shafts => 0.5,
            Nest::Dome => 0.5,
        }
    }
}

/// The wood of a world's trees: a grown trunk's radius at its foot, m; its bark's colour, and its wood's under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wood {
    pub thick: f64,
    pub bark: V3,
    pub under: V3,
}
/// What they are left on: the place termites build in (none: no savanna); its trees' wood (none: no tree); its earth's colour, its moss's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub savanna: Option<TreePlace>,
    pub wood: Option<Wood>,
    pub earth: V3,
    pub green: V3,
}

/// One of a world's kinds of what is left: which, how its termites build; how thick its wood, how high its mound, m; its colours; its least size and
/// how much more, m, its model's scale to it; its ball, its colour from afar.
#[derive(Clone, Debug, PartialEq)]
pub struct Remains {
    pub form: Form,
    pub nest: Option<Nest>,
    pub seed: u32,
    pub thick: f64,
    pub high: f64,
    pub bark: V3,
    pub wood: V3,
    pub earth: V3,
    pub green: V3,
    pub sized: [f64; 2],
    pub scale: f64,
    pub ball: Ball,
    pub mean: V3,
}

/// What a world has of them: a kind of each its ground calls for.
pub fn remains(seed: u32, ground: &Ground, world: &TreeWorld) -> Vec<Remains> {
    FORMS.into_iter().filter(|(_, f)| if f.nest() { ground.savanna.is_some() } else { ground.wood.is_some() }).map(|(_, f)| Remains::of(f, None, seed_in(seed_in(seed, NTH), f as u32), ground, world)).collect()
}
impl Form {
    pub fn name(self) -> &'static str {
        FORMS[self as usize].0
    }
    /// Whether termites built it.
    pub fn nest(self) -> bool {
        matches!(self, Form::Nest | Form::SmallNest)
    }
    /// How big it is, m: its least, how much more at its most (as the rules leave it room: `things::sized`).
    pub fn sized(self) -> [f64; 2] {
        match self {
            Form::Stump => [0.55, 0.8],
            Form::Drift => [0.4, 0.8],
            Form::Uprooted => [0.5, 0.7],
            Form::Nest => [1.0, 2.5],
            Form::SmallNest => [0.65, 0.7],
        }
    }
}
/// Dead wood gone grey in the light, and in salt and sun.
const GREY: V3 = [0.47, 0.44, 0.4];
const SILVER: V3 = [0.66, 0.64, 0.6];

impl Remains {
    /// A kind of a form asked for by its name, whatever the ground: its termites' way of building with it, or its place's own.
    pub fn of(form: Form, nest: Option<Nest>, seed: u32, ground: &Ground, world: &TreeWorld) -> Remains {
        let (mut w, mut s, mut c) = (Stream::new(seed, WORLD), Stream::new(seed, SIZES), Stream::new(seed, COLOURS));
        let moist = ground.savanna.map_or(1.0, |p| p.moist());
        let builders = || NESTS.iter().map(|n| n.1).filter(|n| n.small() == (form == Form::SmallNest));
        let all: f64 = builders().map(|n| n.fits(moist)).sum();
        let mut u = all * w.share();
        let own = builders().find(|n| {
            u -= n.fits(moist);
            u < 0.0
        });
        let nest = form.nest().then(|| nest.or(own).unwrap_or(Nest::Spire));
        // (Lower the more it weighs, but by little: baked mud is some fifty times as strong as it need be.)
        let high = nest.map_or(0.0, |n| s.between(n.high()[0], n.high()[1]) / within(power(world.gravity.max(0.05), 0.3), 0.6, 1.6));
        let wood = ground.wood.unwrap_or(Wood { thick: 0.25, bark: [0.36, 0.31, 0.26], under: [0.6, 0.5, 0.36] });
        let thick = match form {
            Form::Stump => within(wood.thick * s.between(0.8, 1.05), 0.13, 0.46),
            Form::Drift => within(wood.thick * s.between(0.45, 0.7), 0.07, 0.24),
            _ => within(wood.thick, 0.12, 0.5),
        };
        let (light, aged) = (c.between(0.9, 1.1), c.share());
        let tone = |v: V3, k: f64| -> V3 { core::array::from_fn(|i| within(v[i] * k, 0.02, 0.95)) };
        let grey = if form == Form::Drift { tone(SILVER, light) } else { tone(GREY, light) };
        let bare: V3 = core::array::from_fn(|i| lerp(wood.under[i], grey[i], if form == Form::Drift { 0.86 + 0.1 * aged } else { 0.45 + 0.3 * aged }));
        let sized = form.sized();
        let mut k = Remains {
            form,
            nest,
            seed,
            thick,
            high,
            bark: tone(wood.bark, 0.92),
            wood: bare,
            // (The big are built of what lies deep, the small of the darker soil at the top; both dried pale: as dark as the damp earth, they were lumps of tar
            // on orange ground, 2026-12-25.)
            earth: tone(ground.earth, light * if form == Form::SmallNest { 1.04 } else { 1.15 }),
            // (Moss is duller than the grass it is told by, and glows as leaves do.)
            green: tone(core::array::from_fn(|i| lerp(ground.green[i], ground.green.iter().sum::<f64>() / 3.0, 0.25)), 0.62),
            sized,
            scale: 1.0 / (sized[0] + 0.5 * sized[1]),
            ball: Ball { centre: [0.0; 3], radius: 0.0 },
            mean: [0.0; 3],
        };
        let all = k.plants();
        k.ball = super::cacti::ball_from(&all.iter().map(|p| &p.full[..]).collect::<Vec<_>>(), k.scale);
        k.mean = match form {
            Form::Stump => core::array::from_fn(|i| 0.55 * k.bark[i] + 0.3 * k.wood[i] + 0.15 * k.green[i]),
            Form::Drift => k.wood,
            Form::Uprooted => core::array::from_fn(|i| 0.55 * k.earth[i] + 0.45 * k.green[i]),
            Form::Nest | Form::SmallNest => k.earth,
        };
        k
    }
    pub fn name(&self) -> &'static str {
        self.nest.map_or(self.form.name(), |n| NESTS[n as usize].0)
    }
    /// Its four, each in full and at its middle level.
    pub fn plants(&self) -> Vec<Plant> {
        (0..EACH).map(|nth| self.one(nth)).collect()
    }
    fn one(&self, nth: usize) -> Plant {
        let seed = seed_in(self.seed, nth as u32);
        plant_of(|l| {
            let r = &mut Stream::new(seed, MODEL);
            let mut m = match self.form {
                Form::Stump => shapes::stump(self, nth, l, r),
                Form::Drift => shapes::drift(self, nth, l, r),
                Form::Uprooted => shapes::uprooted(self, nth, l, r),
                Form::Nest | Form::SmallNest => mounds::nest(self, self.nest.unwrap_or(Nest::Spire), nth, l, r),
            };
            m.bark = if matches!(self.form, Form::Stump | Form::Drift) { self.bark } else { self.earth };
            m
        })
    }
    /// What stops a walker, its radius at its foot for a model a metre big: a stump's trunk, a mound's body; driftwood, torn earth and a small mound are stepped over.
    pub fn foot(&self) -> Option<f64> {
        match (self.form, self.nest) {
            (Form::Stump, _) => Some(1.1 * self.thick * self.scale),
            (Form::Nest, Some(n)) => Some(n.stops() * self.high * self.scale),
            _ => None,
        }
    }
    /// Its paint's numbers, twelve and twelve (draw/shaders/remains.wgsl): its earth, its moss; its bark, its bare wood, how far its cracks lie apart.
    pub fn painted(&self) -> ([f64; 12], [f64; 12]) {
        let (e, g, b, w) = (self.earth, self.green, self.bark, self.wood);
        let nest = if self.form.nest() { 1.0 } else { 0.0 };
        ([e[0], e[1], e[2], nest, g[0], g[1], g[2], 0.0, 0.0, 0.0, 0.0, 0.0], [b[0], b[1], b[2], 0.05 + 0.08 * self.thick, w[0], w[1], w[2], 0.0, 0.0, 0.0, 0.0, 0.0])
    }
    /// The same all year.
    pub fn look(&self) -> LookNow {
        look_now(&[self.picture_look(); 4], 0.0)
    }
    pub fn picture_look(&self) -> Look {
        Look { tone: [[1.0; 3]; 2], leaves: 1.0, bloom: None, fruit: None, on_buds: false }
    }
}
/// A savanna's or a wood's earth, by its year's mean warmth and whether its air holds oxygen: rusted red where it is hot, brown where it is cool, grey where
/// nothing rusts.
pub fn earth_of(mean: f64, oxygen: bool) -> V3 {
    const COOL: V3 = [0.3, 0.235, 0.175];
    const RED: V3 = [0.45, 0.285, 0.19];
    const UNRUSTED: V3 = [0.36, 0.34, 0.31];
    let hot = 1.0 / (1.0 + exp(-(mean - 19.0) / 2.5));
    core::array::from_fn(|i| if oxygen { lerp(COOL[i], RED[i], hot) } else { UNRUSTED[i] })
}
/// A way round, by an angle.
fn round_(a: f64) -> V3 {
    [cos(a), 0.0, sin(a)]
}
/// So many of a run, no fewer than `least`, at a level.
fn at_level(mid: bool, full: u32, least: u32) -> u32 {
    if mid { (round(f64::from(full) * 0.55) as u32).max(least) } else { full }
}
