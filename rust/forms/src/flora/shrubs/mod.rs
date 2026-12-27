//! The bushes (the plant maker's slice 6, docs/plant-maker-plan/09-bushes.md): a world's own kinds, eight at most, each of one of forty forms, as
//! its eight sorts of places call for (`Home`: mild woods' edges, cold lands, wet ground, savannas, deserts, summer-dry hills, heaths, jungle floors): a
//! tall one and a low one a place, no two of a form. A kind's genes are drawn by its own seed within its form's ranges (one table, `table::RANGES`),
//! its leaf, its bark, its greens and its year by its place and its world, as the trees' are. Each kind is four plants (`STANDS`: young, grown, grown as
//! its place marks it, old), each grown bud by bud from its foot (`grow::shrub`) and dressed (`dress`) at its true size in metres, painted by the trees'
//! painter from its row of their list.
use base::stream::Stream;
use base::sums::{cos, exp, length, log, pow, round};
use std::f64::consts::TAU;

use super::year::{BARE_TWIGS, Look, LookNow};
use super::{Plant, STRIDE, V3, mat, mix, mul, plant_of};
use crate::age::look_of;
use crate::bark::{Bark, BarkSort};
use crate::grow::shrub::{self, Bush};
use crate::leaf::{Leaf, LeafPlace, NeedleMake, Needles, Spray};
use crate::pigment::{Colours, green_of};
use crate::place::{Mark, TreePlace, TreeWorld, clamp, lerp, within};
use crate::species::seed_in;
use crate::things::Ball;
use crate::year::{Asks, Habit, LeafYear, YearHere};

mod dress;
mod homes;
mod table;
pub use homes::{Grounds, HOMES, Home};
pub use table::{FORMS, RANGES};

/// The plant maker's salts for the bushes (docs/plant-maker-plan/01: 6100 to 6119): the world's choice of forms; a kind's sizes, its leaf, its bark, its
/// greens, its flowers and twigs, how its stems stand.
const WORLD: u32 = 6100;
const SIZES: u32 = 6101;
const LEAF: u32 = 6102;
const RIND: u32 = 6103;
const GREENS: u32 = 6104;
const HUES: u32 = 6105;
const MODEL: u32 = 6106;
/// A kind's own seed: `seed_in` its world's by this salt, then by its form's place.
const NTH: u32 = 6107;
const SPREAD: u32 = 6108;

/// The most kinds a world has (plan 09, "Cost and cap").
pub const MOST: usize = 8;
/// Triangles a kind's model at most, in full and at its middle level.
pub const FULL_MOST: usize = 4000;
pub const MID_MOST: usize = 1000;
/// How many plants a kind is: one lying is one of them, by its own chance.
pub const STANDS: usize = 4;
/// The one its pictures are painted from, as high as its kind: grown.
pub const GROWN: usize = 1;

/// A bush's form (plan 09, "What a shrub is", "The kinds").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// After the hazel: many straight stems from one stool.
    Stool,
    /// After the hawthorn and the blackthorn: a dense round head, thorns.
    Hedge,
    /// After the bramble: canes arched over, their tips back on the ground.
    Canes,
    /// After the dog rose: high arching stems, red hips along them.
    Briar,
    /// After the elder: a few stems arched outward, broad leaves of leaflets, flat plates of flowers.
    Elder,
    /// After the holly: one short trunk, leaves kept, dark and shining, red fruit.
    Holly,
    /// After the rhododendron: long leaves kept, in rosettes at its shoots' ends, a round head of flowers in each.
    Rosebay,
    /// After the grey willow and the green alder: a wide clump of many stems.
    Thicket,
    /// After the red-osier dogwood: a thicket of runners, its twigs coloured in winter.
    Osier,
    /// After the mountain pine: stems lying out from its foot, then up, brushes of needles.
    DwarfPine,
    /// After the common juniper: a column or a spire of needles down to the ground.
    Juniper,
    /// After the dwarf birch: a low open shrub, small round leaves.
    DwarfBirch,
    /// After the bilberry: a low patch of small leaves that turn, dark fruit.
    Bilberry,
    /// After the heather: a low patch of upright needled shoots, each ending in flowers.
    Heather,
    /// After the dwarf willow and the creeping juniper: a mat on the ground, no higher than a hand.
    Mat,
    /// A spruce or a fir at its tree line: a needled mat blown to its lee.
    Krummholz,
    /// After the savanna's thorns: a cage of bare thorny twigs, small leaves.
    ThornBush,
    /// After the umbrella thorn as a bush: a few stems, all its leaves in one flat top.
    Umbrella,
    /// After the raisin bushes: many slender stems, no thorn, soft leaves.
    Raisin,
    /// After the sagebrush and the saltbush: a small rounded shrub, silver grey.
    GreyShrub,
    /// After the creosote bush: slender stems in a vase, open, tiny shining leaves at their ends.
    Creosote,
    /// After the ocotillo: unbranched thorny wands, a flower's flame at each one's tip.
    Wands,
    /// After the saxaul: a gnarled foot, thin green shoots without leaves, hanging.
    Saxaul,
    /// After the tamarisk: long wands of scales, feathery, pink with flowers.
    Tamarisk,
    /// After the hedgehog broom: a spiny dome, low and tight.
    Cushion,
    /// After the maquis's and the chaparral's: a dense mound of small hard leaves.
    Mound,
    /// After the mallees: bare smooth stems from one swelling, leaves at their tops.
    Mallee,
    /// After the manzanita: crooked red smooth limbs, upright grey-green leaves.
    Manzanita,
    /// After the sugarbush: stout stems, leaves pointing up, a great head at each one's end.
    Sugarbush,
    /// After the brooms: green whips almost without leaves.
    Broom,
    /// After the rock roses: a low round shrub, wide papery flowers.
    RockRose,
    /// After the rosemary: upright needled shoots, blue flowers along them.
    Rosemary,
    /// After the lavender: a low grey tuft, its spikes over it.
    Lavender,
    /// After the gorse: a dark green heap of spines, yellow with flowers.
    Gorse,
    /// After the tree heath: feathery plumes on upright stems, white with bells.
    TreeHeath,
    /// After the shrubby veronicas: a neat dome of small leaves packed in rows.
    Hebe,
    /// After the jungle floor's *Piper* and *Psychotria*: few stems, large level leaves in one layer.
    Understorey,
    /// After the melastomes: large leaves in pairs, purple flowers.
    Melastome,
    /// After the *Cordyline* and the *Dracaena*: a few canes, a tuft of long leaves on each.
    Tufts,
    /// After the hibiscus: a dense leafy shrub of the jungle's edges, wide flowers.
    Hibiscus,
}
impl Form {
    pub fn name(self) -> &'static str {
        FORMS[self as usize].0
    }
    pub fn ranges(self) -> &'static Ranges {
        &RANGES[self as usize]
    }
    /// How much of it stands in thickets, one plant spread by its runners, its suckers or its boughs that root, least and most: none for what grows from one foot.
    fn gathers(self) -> [f64; 2] {
        match self {
            Form::Osier => [0.7, 0.95],
            Form::Thicket => [0.6, 0.9],
            Form::Canes | Form::DwarfPine => [0.5, 0.9],
            Form::Rosebay | Form::Krummholz => [0.4, 0.8],
            Form::Hedge => [0.3, 0.7],
            Form::Understorey => [0.2, 0.5],
            _ => [0.0; 2],
        }
    }
}

/// What a form bears for leaves: its place's own leaf, kept within its lengths, m, and its width over it; needles, how long, m, how close; none, its
/// green whips in their place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Blade {
    Own { long: [f64; 2], ratio: [f64; 2], whole: bool },
    Needles { make: NeedleMake, needle: [f64; 2], thick: f64 },
    Whips,
}
/// How its leaves lie on its shoots: fanned round them, turned to the light; in one near level plane; along them, hugging them (needles, scales); in a
/// rosette at their ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lay {
    Fanned,
    Level,
    Along,
    Whorled,
}
/// Where it bears its flowers: on its shoots' ends; along its wood; hung from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where {
    Ends,
    Along,
    Hung,
}
/// How it bears its flowers: what heads (`flora::mat`), where, how many on its model, how long each, m; the colours they come in; when of its year they
/// are at their most (0 its spring's equinox), how many are open then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flowers {
    pub head: f64,
    pub on: Where,
    pub many: u32,
    pub long: f64,
    pub hues: &'static [V3],
    pub at: f64,
    pub share: f64,
}
/// How its place marks its third plant: nothing but its own chance; blown and shorn to its lee, by how much; bitten level at a share of its height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Marked {
    No,
    Blown(f64),
    Bitten(f64),
}
/// How a form grows (`grow::shrub::Bush`, whose numbers these are, a range where its kinds differ): its outline; the share of its height no shoot leaves
/// under; its stems, how far out their feet stand, how far they lean, its middle's and its rim's, and how much more their tips turn, degrees; how long
/// they go, times its height (0: to its outline), how much of that before they fork; how its shoots leave, degrees, in pairs or alone; how much its
/// leaders have, how its shoots turn up, how they wander, how often they fork, how many of them end each year (in a flower, mostly), how dark one may
/// be; how fine its joints are; its years.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grows {
    pub outline: [f64; 4],
    pub base: [f64; 2],
    pub stems: [f64; 2],
    pub feet: f64,
    pub lean: [f64; 2],
    pub bend: f64,
    pub long: f64,
    pub reach: f64,
    pub angle: f64,
    pub pairs: bool,
    pub lead: f64,
    pub rise: f64,
    pub wander: f64,
    pub orders: u32,
    pub forks: f64,
    pub shed: f64,
    pub fine: f64,
    pub years: u32,
}
/// A form's ranges: its height, m; its width over that; how it grows; its stems' thickness at their foot (its radius, of its height); its dead ones, a
/// share; its leaves' cards, how many on its grown one and how long, of its height; how they lie, on how many of a shoot's last joints; its leaf;
/// whether it always keeps it; how much straw and how much silver in its green; its thorns, m; its winter twigs' colours, how much of that its stems'
/// bark has; its flowers; its fruit's share, its colours (none: its place's, dark and red); how thick it stands (0 to 1 of its places' cells), how much
/// of that under trees; the room it takes round it, of its height (none: a low one, on the small cells); how its place marks it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ranges {
    pub tall: [f64; 2],
    pub wide: [f64; 2],
    pub grows: Grows,
    pub thick: f64,
    pub dead: [f64; 2],
    pub leaves: u32,
    pub spray: f64,
    pub lay: Lay,
    pub leafy: u32,
    pub blade: Blade,
    pub keeps: bool,
    pub straw: [f64; 2],
    pub silver: [f64; 2],
    pub thorn: f64,
    pub twigs: &'static [V3],
    pub rind: f64,
    pub flowers: Flowers,
    pub fruit: f64,
    pub berries: &'static [V3],
    pub stands: f64,
    pub shade: f64,
    pub room: Option<f64>,
    pub marked: Marked,
}
/// A table of the forms' ranges, in `FORMS`' order: the code's (`RANGES`), or as the Ascended Editor saved them.
pub type Shrubs = [Ranges; FORMS.len()];

/// A kind of a world's bushes: its genes (`high`: its grown one's height, m); its leaf and how a card bears it, its bark, its colours, its year; what its
/// models are: their height, what brings that to a metre (`scale`), its stands' sizes, least and how much more, its ball for a model a metre high and its
/// leaves' mean colour, once made (`Made`).
#[derive(Clone, Debug, PartialEq)]
pub struct Shrub {
    pub form: Form,
    /// The places it grows in, a bit each by its number in `HOMES`.
    pub homes: u16,
    pub seed: u32,
    pub high: f64,
    pub wide: f64,
    pub stems: u32,
    pub base: f64,
    pub dead: f64,
    pub leaf: Leaf,
    pub spray: Spray,
    pub bark: Bark,
    pub colours: Colours,
    pub habit: Habit,
    pub year: LeafYear,
    pub twig: V3,
    pub bloom: V3,
    /// How steady its place's year is (`TreePlace::steady`): some of its flowers are always open there.
    pub steady: f64,
    pub fruit: V3,
    pub ranges: Ranges,
    pub tall: f64,
    pub scale: f64,
    pub sized: [f64; 2],
    pub ball: Ball,
    pub mean: V3,
}

/// A world's own bushes, eight at most, no two of a form: the first each of its places calls for, then their second while there is room, the widest
/// places first; a place whose forms its world already has takes that one too.
pub fn shrubs(seed: u32, grounds: &Grounds, world: &TreeWorld) -> Vec<Shrub> {
    shrubs_in(seed, grounds, world, &RANGES)
}
/// The same, its forms' ranges from `table`.
pub fn shrubs_in(seed: u32, grounds: &Grounds, world: &TreeWorld, table: &Shrubs) -> Vec<Shrub> {
    let mut w = Stream::new(seed, WORLD);
    let draws: [[f64; 2]; HOMES.len()] = core::array::from_fn(|_| [w.share(), w.share()]);
    let mut there: Vec<(usize, f64)> = grounds.iter().enumerate().filter_map(|(i, g)| g.map(|(_, area)| (i, area))).collect();
    // (The widest first; those that take their likes' bushes after all others, so that none of these goes without.)
    there.sort_by(|a, b| HOMES[a.0].kin().cmp(&HOMES[b.0].kin()).then(b.1.total_cmp(&a.1)).then(a.0.cmp(&b.0)));
    // (Each its form, its places' bits, the place it is drawn for.)
    let mut chosen: Vec<(Form, u16, usize)> = Vec::with_capacity(MOST);
    for turn in 0..2 {
        for (i, _) in &there {
            let home = HOMES[*i];
            let which = (home.first() + turn) % 2;
            let Some((place, _)) = &grounds[*i] else { continue };
            let forms: Vec<Form> = home.forms()[which].iter().copied().filter(|f| home.bears(*f, place)).collect();
            if forms.is_empty() {
                continue;
            }
            let from = (draws[*i][which] * forms.len() as f64) as usize % forms.len();
            let by = |k: usize| forms[(from + k) % forms.len()];
            let has = |f: Form| chosen.iter().position(|c| c.0 == f);
            let new = (0..forms.len()).map(by).find(|f| has(*f).is_none());
            // (A place that is another's kin takes one of those its world has already, if it bears it.)
            let kin = home.kin() && forms.iter().any(|f| has(*f).is_some());
            if let Some(f) = new.filter(|_| chosen.len() < MOST && !kin) {
                chosen.push((f, 1 << i, *i));
            } else if let Some(k) = (0..forms.len()).find_map(|k| has(by(k))) {
                chosen[k].1 |= 1 << i;
            }
        }
    }
    chosen.sort_unstable_by_key(|c| c.0 as usize);
    let own = seed_in(seed, NTH);
    let made = |(form, homes, i): (Form, u16, usize)| grounds[i].map(|(place, _)| Shrub::drawn((form, homes), seed_in(own, form as u32), &place, world, &table[form as usize]));
    chosen.into_iter().filter_map(made).collect()
}

/// A kind's plants made (`STANDS`): each in full and at its middle level; the ball round them all for a model a metre high; their leaves' mean colour.
pub struct Made {
    pub plants: Vec<Plant>,
    pub ball: Ball,
    pub mean: V3,
}

const SILVER: V3 = [0.6, 0.62, 0.55];
const BLACK_FRUIT: V3 = [0.07, 0.06, 0.12];
const RED_FRUIT: V3 = [0.62, 0.07, 0.05];
const HOT_FRUIT: [V3; 3] = [[0.85, 0.5, 0.08], [0.8, 0.75, 0.6], [0.3, 0.2, 0.55]];

impl Shrub {
    /// A kind of a form asked for by name, whatever the place (the Nature Viewer's): drawn as a world's kind of it is, its seed its own.
    pub fn of(form: Form, seed: u32, place: &TreePlace, world: &TreeWorld) -> Shrub {
        Shrub::of_in(form, seed, place, world, form.ranges())
    }
    /// The same, its form's ranges `ranges`.
    pub fn of_in(form: Form, seed: u32, place: &TreePlace, world: &TreeWorld, ranges: &Ranges) -> Shrub {
        Shrub::drawn((form, 0), seed, place, world, ranges)
    }

    /// How much of it stands in thickets (world/rules/bushPlaces.wgsl), by its own seed.
    pub fn gathers(&self) -> f64 {
        let [least, most] = self.form.gathers();
        lerp(least, most, Stream::new(self.seed, SPREAD).share())
    }

    fn drawn((form, homes): (Form, u16), seed: u32, place: &TreePlace, w: &TreeWorld, f: &Ranges) -> Shrub {
        let mut s = Stream::new(seed, SIZES);
        // (As high as its ground is wet and its world lets it, drawn evenly in its logarithm: g^(-1/3), as the trees' reach.)
        let wet = clamp(place.moist() / 1.5);
        let at = clamp(lerp(0.2, 0.8, wet) + 0.8 * (s.share() - 0.5));
        let high = exp(lerp(log(f.tall[0]), log(f.tall[1]), at));
        let high = within(high * within(pow(w.gravity.max(0.01), -1.0 / 3.0), 0.7, 1.35), f.tall[0], f.tall[1]);
        let mut one = |r: [f64; 2]| s.between(r[0], r[1]);
        let (wide, stems, base, dead) = (one(f.wide), round(one(f.grows.stems)) as u32, one(f.grows.base), one(f.dead));
        let (straw, silver) = (one(f.straw), one(f.silver));
        let year = YearHere::of(place);
        let habit = if f.keeps { Habit::Keeps } else { Asks::of(place).habit(s.share()) };
        let year = LeafYear::of(&year, habit, 2.0 * s.share() - 1.0);
        let leaf = leaf_of(f, (place, w), habit, seed);
        let card = f.spray * high;
        let spray = leaf.spray((2.0 * leaf.long).max(0.16 * card), card);
        let mut greens = Stream::new(seed, GREENS);
        let hue = greens.share();
        let shiny = if habit == Habit::Keeps { 0.88 } else { 1.0 };
        let grey = |c: V3| mix(c, SILVER, silver);
        let greens_of = [grey(mul(green_of(straw + 0.1 * hue), shiny)), grey(mul(green_of(0.45 * straw + 0.06 * hue), 0.92 * shiny))];
        let mut colours = Colours::of(greens_of, w, place, habit, &mut greens);
        // (Forty times a leaf's cost to shed: what is always kept holds no dead ones.)
        if f.keeps {
            colours.held = 0.0;
        }
        let mut h = Stream::new(seed, HUES);
        let mut pick = |of: &[V3]| {
            let mut one = || of[((h.share() * of.len() as f64) as usize).min(of.len() - 1)];
            let (a, b) = (one(), one());
            let (t, light) = (0.3 * h.share(), h.between(0.88, 1.12));
            let c = mix(a, b, t);
            [0, 1, 2].map(|k| within(c[k] * light, 0.02, 0.95))
        };
        let (twig, bloom) = (pick(f.twigs), pick(f.flowers.hues));
        // (Mostly black and red, red the more the colder, more colours where it is hot: F209.)
        let (red, hot) = (clamp(0.6 - 0.025 * place.mean()), 0.3 * clamp((place.mean() - 16.0) / 8.0));
        let which = h.share();
        let own = h.share();
        let fruit = if !f.berries.is_empty() {
            f.berries[(own * f.berries.len() as f64) as usize % f.berries.len()]
        } else if which < red {
            RED_FRUIT
        } else if which < red + hot {
            HOT_FRUIT[(own * 3.0) as usize % 3]
        } else {
            BLACK_FRUIT
        };
        Shrub {
            form,
            homes,
            seed,
            high,
            wide,
            stems,
            base,
            dead,
            leaf,
            spray,
            bark: bark_of(f, (place, w), (high, &colours, twig), seed),
            colours,
            habit,
            year,
            twig,
            bloom,
            steady: place.steady(),
            fruit,
            ranges: *f,
            tall: high,
            scale: 1.0 / high,
            // (Its plants differ in height already: so much less for its place.)
            sized: [0.75 * high, 0.25 * high],
            ball: Ball { centre: [0.0, 0.5, 0.0], radius: 0.5 * wide.hypot(1.0) },
            mean: [0.3, 0.36, 0.2],
        }
    }
    /// The material its sprays are drawn in: its own leaf's, or its green whips'.
    fn leaves_mat(&self) -> f64 {
        if self.ranges.blade == Blade::Whips { mat::TWIG } else { crate::mesh::mat::SPRAY }
    }

    /// Its name among the things.
    pub fn name(&self) -> &'static str {
        self.form.name()
    }
    /// Whether it is a low one, on the small things' cells.
    pub fn low(&self) -> bool {
        self.ranges.room.is_none()
    }
    /// How one of its plants grows (`STANDS`): its young one, half as high, few stems, none dead; its grown one; one its place has marked, or another
    /// grown; its old one, wide and open, its stems leaning out, its middle emptied, more of them dead. Then how much of its leaves it bears.
    fn stand(&self, nth: usize) -> (Bush, f64) {
        let g = &self.ranges.grows;
        let mut r = Stream::new(self.seed, MODEL ^ (nth as u32 * 0x1000));
        let own = r.between(0.88, 1.12);
        let rad = |d: f64| d.to_radians();
        let grown = Bush {
            high: self.high,
            wide: self.wide * self.high,
            outline: g.outline,
            base: self.base,
            stems: self.stems,
            feet: g.feet,
            hollow: 0.0,
            lean: g.lean.map(rad),
            bend: rad(g.bend),
            long: g.long,
            reach: g.reach,
            angle: rad(g.angle),
            pairs: g.pairs,
            lead: g.lead,
            rise: g.rise,
            wander: g.wander,
            orders: g.orders,
            forks: g.forks,
            shed: g.shed,
            fine: g.fine,
            years: g.years,
            dead: self.dead,
            thick: self.ranges.thick,
            wind: 0.0,
            cut: 1.0,
        };
        let few = |n: f64| (f64::from(self.stems) * n).ceil() as u32;
        match nth {
            0 => {
                let high = 0.58 * own * self.high;
                let young = Bush { high, wide: 0.85 * self.wide * high, stems: few(0.5), lean: grown.lean.map(|a| 0.8 * a), dead: 0.0, fine: 0.55 * g.fine, years: (g.years * 7).div_ceil(10), ..grown };
                (young, 0.6)
            }
            2 => match self.ranges.marked {
                Marked::No => (Bush { high: 0.86 * own * self.high, wide: grown.wide * own, stems: few(0.85), dead: 0.5 * self.dead, ..grown }, 0.95),
                Marked::Blown(by) => (Bush { high: 0.88 * self.high, wind: by, ..grown }, 0.95),
                Marked::Bitten(at) => (Bush { cut: at, wide: 1.05 * grown.wide, ..grown }, 0.9),
            },
            3 => {
                let old = Bush {
                    high: 0.96 * self.high,
                    wide: 1.14 * grown.wide,
                    hollow: if self.stems > 4 { 0.42 } else { 0.0 },
                    lean: grown.lean.map(|a| a + rad(6.0)),
                    dead: (2.0 * self.dead + 0.08).min(0.45),
                    shed: g.shed + 0.08,
                    base: (self.base + 0.06).min(0.7),
                    ..grown
                };
                (old, 0.8)
            }
            _ => (grown, 1.0),
        }
    }
    /// Its plants made, each in full and at its middle level, as a plant of the flora's is: its grown one just as high as its kind is.
    pub fn made(&self) -> Made {
        let mut plants: Vec<Plant> = (0..STANDS)
            .map(|nth| {
                let (bush, leafy) = self.stand(nth);
                let seed = seed_in(self.seed ^ MODEL, nth as u32);
                let t = shrub::grow(seed, &bush);
                let shut = std::cell::OnceCell::new();
                plant_of(|l| dress::Dressing { t: &t, k: self, seed, leafy, shut: &shut }.mesh(l))
            })
            .collect();
        let tall = |p: &Plant| p.full.chunks_exact(STRIDE).fold(0f64, |t, c| t.max(f64::from(c[1])));
        let k = self.high / tall(&plants[GROWN]);
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in &mut plants {
            for c in p.full.chunks_exact_mut(STRIDE).chain(p.mid.chunks_exact_mut(STRIDE)) {
                for (q, v) in c.iter_mut().take(3).enumerate() {
                    *v = (f64::from(*v) * k) as f32;
                    (lo[q], hi[q]) = (lo[q].min(f64::from(*v)), hi[q].max(f64::from(*v)));
                }
            }
            (p.crown, p.crown_size, p.centre, p.radius) = (mul(p.crown, k), mul(p.crown_size, k), mul(p.centre, k), p.radius * k);
        }
        // (One ball a kind, round every one of them, however it is turned.)
        let y = 0.5 * (lo[1].max(0.0) + hi[1]);
        let corners = plants.iter().flat_map(|p| p.full.chunks_exact(STRIDE).chain(p.mid.chunks_exact(STRIDE)));
        let radius = corners.fold(0f64, |r, c| r.max(length([f64::from(c[0]), f64::from(c[1]) - y, f64::from(c[2])])));
        let mean = mean_of(&plants[GROWN].full, self.leaves_mat());
        Made { plants, ball: Ball { centre: [0.0, y * self.scale, 0.0], radius: radius * self.scale }, mean }
    }
    /// The numbers its leaf is cut by and its bark painted by (`draw::trees`' `u_leafA` to `C`, `u_barkA` to `C`).
    pub fn painted(&self) -> ([f64; 12], [f64; 12]) {
        (self.leaf.numbers(&self.spray, self.ranges.spray * self.high), self.bark.numbers())
    }

    /// How many of its flowers are open at `phase`, a share of their most; its fruit after them, till its leaves have gone.
    fn open(&self, phase: f64) -> [f64; 2] {
        // (A smooth hump round its moment, a sixth of a year each way.)
        let hump = |at: f64, half: f64| {
            let off = ((phase - at + 0.5).rem_euclid(1.0) - 0.5).abs() / half;
            if off < 1.0 { 0.5 + 0.5 * cos(0.5 * TAU * off) } else { 0.0 }
        };
        let some = 0.3 * self.steady;
        [hump(self.ranges.flowers.at, 0.16).max(some), hump(self.ranges.flowers.at + 0.36, 0.24).max(some)]
    }
    /// Its look at `phase` of its year (0 its spring's equinox): its leaves as a tree's of its habit, its flowers and its fruit on its buds.
    pub fn look(&self, phase: f64) -> LookNow {
        let l = look_of(&self.colours, &self.year, self.habit, phase);
        let [flowers, fruit] = self.open(phase);
        let bit = |c: V3, share: f64| [c[0], c[1], c[2], share];
        LookNow {
            tone_a: l.tone[0],
            tone_b: l.tone[1],
            leaves: l.leaves,
            bloom: bit(self.bloom, self.ranges.flowers.share * flowers),
            fruit: bit(self.fruit, self.ranges.fruit * fruit),
            buds: 1.0,
        }
    }
    /// The look its pictures are painted in: all its leaves, grown, no flower (`speck` tints them).
    pub fn picture_look(&self) -> Look {
        Look { tone: [[1.0; 3]; 2], leaves: 1.0, bloom: None, fruit: None, on_buds: true }
    }
    /// How much of its outline its flowers cover when all are open: their heads' faces over its own.
    fn flowered(&self) -> f64 {
        let (f, half) = (&self.ranges.flowers, 0.5 * self.wide * self.high);
        let over = std::f64::consts::PI * half * (half + 0.6 * self.high);
        (0.45 * f64::from(f.many) * f.long * f.long / over.max(1e-4)).min(1.0)
    }
    /// Its colour far off now: its leaves in their tones, its twigs where they have fallen, its flowers over both.
    pub fn far(&self, now: &LookNow) -> V3 {
        let twigs = mix(BARE_TWIGS, self.twig, 0.5);
        let leaves: V3 = core::array::from_fn(|k| self.mean[k] * 0.5 * (now.tone_a[k] + now.tone_b[k]));
        let own = mix(twigs, leaves, if self.ranges.blade == Blade::Whips { 1.0 } else { now.leaves });
        mix(own, self.bloom, within(self.flowered() * now.bloom[3], 0.0, 0.7))
    }
}

/// Its leaf: its place's own, for a plant as low as it is, kept within its form's lengths; or its form's needles.
fn leaf_of(f: &Ranges, (p, w): (&TreePlace, &TreeWorld), habit: Habit, seed: u32) -> Leaf {
    let mut r = Stream::new(seed, LEAF);
    let hottest = p.warmth.iter().fold(f64::NEG_INFINITY, |most, t| most.max(*t)) + 5.0;
    let place = LeafPlace { mean: p.mean(), hottest, moist: p.moist(), wind: p.wind, air: w.density(p.mean()), gravity: w.gravity, light: w.light(), tall: 5.0, kept: habit == Habit::Keeps };
    let own = Leaf::of(&place, &mut r);
    let plain = Leaf { lobes: 0.0, deep: 0.0, teeth: 0.0, tip: 0.0, leaflets: 0.0, needles: None, ..own };
    match f.blade {
        Blade::Own { long, ratio, whole } => {
            // (Half its place's, half its own draw: a bush's leaf varies in one place as much as from one to another.)
            let long = exp(lerp(log(long[0]), log(long[1]), 0.5 * clamp(log(own.long / long[0]) / log(long[1] / long[0])) + 0.5 * r.share()));
            Leaf { long, ratio: within(own.ratio, ratio[0], ratio[1]), ..if whole { plain } else { own } }
        }
        Blade::Needles { make, needle, thick } => Leaf { long: 0.04, ratio: 0.12, needles: Some(Needles { make, needle: r.between(needle[0], needle[1]), thick }), ..plain },
        Blade::Whips => plain,
    }
}
/// Its bark: its place's, no ridge wider than its thin stems bear; whips' green, smooth; a mallee's shed to a pale one under.
fn bark_of(f: &Ranges, (p, w): (&TreePlace, &TreeWorld), (high, colours, twig): (f64, &Colours, V3), seed: u32) -> Bark {
    let own = Bark::of(p, &Mark::of(w, p), &mut Stream::new(seed, RIND));
    let thick = f.thick * high;
    let slim = Bark { wide: own.wide.min((0.8 * thick).max(0.004)), furrow: own.furrow * clamp(thick / 0.05), dashes: 0.0, moss: 0.5 * own.moss, rings: None, col: mix(own.col, twig, f.rind), ..own };
    let slim = if f.rind > 0.8 { Bark { kind: BarkSort::Smooth, furrow: 0.0, lichen: 0.2 * slim.lichen, under: mul(slim.col, 0.8), ..slim } } else { slim };
    // (A broom's stems are its whips' own green; a saxaul's trunk is wood.)
    if f.blade == Blade::Whips && f.rind < 0.8 {
        let green = mul(colours.cols[1], 0.9);
        return Bark { kind: BarkSort::Smooth, col: green, under: mul(green, 0.8), furrow: 0.0, peel: 0.0, lichen: 0.0, moss: 0.0, ..slim };
    }
    slim
}
/// The mean colour of its leaves, by their area.
fn mean_of(full: &[f32], leaf: f64) -> V3 {
    let mut sum = [0f64; 4];
    for t in full.chunks_exact(3 * STRIDE).filter(|t| round(f64::from(t[9])) == leaf) {
        let at = |k: usize, c: usize| f64::from(t[k * STRIDE + c]);
        let (u, v): (V3, V3) = (core::array::from_fn(|c| at(1, c) - at(0, c)), core::array::from_fn(|c| at(2, c) - at(0, c)));
        let area = base::sums::length(super::cross(u, v));
        for (c, s) in sum.iter_mut().take(3).enumerate() {
            *s += area * at(0, c + 6);
        }
        sum[3] += area;
    }
    if sum[3] == 0.0 { [0.3, 0.36, 0.2] } else { [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3]] }
}
