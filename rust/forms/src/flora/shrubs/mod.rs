//! The bushes (the plant maker's slice 6, docs/plant-maker-plan/09-bushes.md): a world's own kinds, eight at most, each of one of nineteen forms, as its
//! eight sorts of places call for (`Home`: mild woods' edges, cold lands, wet ground, savannas, deserts, summer-dry hills, heaths, jungle floors): a
//! tall one and a low one a place, no two of a form. A kind's genes are drawn by its own seed within its form's ranges (one table, `table::RANGES`),
//! its leaf, its bark, its greens and its year by its place and its world, as the trees' are. Its model is at its true size in metres, stems from its
//! foot and sprays of its own leaf (`shapes`), painted by the trees' painter from its row of their list.
use base::stream::Stream;
use base::sums::{cos, exp, log, pow, round};
use std::f64::consts::TAU;

use super::year::{BARE_TWIGS, Look, LookNow};
use super::{Plant, STRIDE, V3, mat, mix, mul, plant_of};
use crate::age::look_of;
use crate::bark::{Bark, BarkSort};
use crate::leaf::{Leaf, LeafPlace, NeedleMake, Needles, Spray};
use crate::pigment::{Colours, green_of};
use crate::place::{Mark, TreePlace, TreeWorld, clamp, lerp, within};
use crate::species::seed_in;
use crate::things::Ball;
use crate::year::{Asks, Habit, LeafYear, YearHere};

mod shapes;
mod table;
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

/// The most kinds a world has (plan 09, "Cost and cap").
pub const MOST: usize = 8;
/// Triangles a kind's model at most, in full and at its middle level.
pub const FULL_MOST: usize = 2200;
pub const MID_MOST: usize = 800;

/// A bush's form (plan 09, "What a shrub is", "The kinds").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// After the hazel: many straight stems from one stool.
    Stool,
    /// After the hawthorn and the blackthorn: a dense round head, thorns.
    Hedge,
    /// After the bramble and the wild rose: canes arched back to the ground.
    Canes,
    /// After the holly: one short trunk, leaves kept, dark and shining, red fruit.
    Holly,
    /// After the dogwood and the grey willow: a wide clump of many stems, its twigs coloured in winter.
    Thicket,
    /// After the bilberry: a low patch of small leaves that turn, dark fruit.
    Bilberry,
    /// After the heather: a low patch of upright needled shoots, each ending in flowers.
    Heather,
    /// After the lavender: a low grey tuft, its spikes over it.
    Lavender,
    /// After the dwarf willow and the creeping juniper: a mat on the ground, no higher than a hand.
    Mat,
    /// After the savanna's thorns: a cage of bare thorny twigs, small leaves, wide at its top.
    ThornBush,
    /// After the sagebrush and the saltbush: a small rounded shrub, silver grey.
    GreyShrub,
    /// After the hedgehog broom: a spiny dome, low and tight.
    Cushion,
    /// After the maquis's and the chaparral's: a dense mound of small hard leaves.
    Mound,
    /// After the mallees: bare smooth stems from one swelling, leaves at their tops.
    Mallee,
    /// After the brooms: green whips almost without leaves.
    Broom,
    /// After the gorse: a dark green heap of spines, yellow with flowers.
    Gorse,
    /// After the tree heath: feathery plumes on upright stems, white with bells.
    TreeHeath,
    /// After the jungle floor's *Piper* and *Psychotria*: few stems, large level leaves in one layer.
    Understorey,
    /// A spruce or a fir at its tree line: a needled mat and a few leaders over it, bare on one side.
    Krummholz,
}
impl Form {
    pub fn name(self) -> &'static str {
        FORMS[self as usize].0
    }
    pub fn ranges(self) -> &'static Ranges {
        &RANGES[self as usize]
    }
}

/// The sorts of places bushes grow in, each its covers' (world/src/numbers/bushes.rs `covers`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Home {
    Mild,
    Cold,
    Wet,
    Savanna,
    Desert,
    DrySummer,
    Heath,
    Jungle,
}
pub const HOMES: [Home; 8] = [Home::Mild, Home::Cold, Home::Wet, Home::Savanna, Home::Desert, Home::DrySummer, Home::Heath, Home::Jungle];
impl Home {
    /// The tall forms it calls for, and the low ones.
    pub fn forms(self) -> [&'static [Form]; 2] {
        match self {
            Home::Mild => [&[Form::Stool, Form::Hedge, Form::Canes, Form::Holly], &[Form::Bilberry]],
            Home::Cold => [&[Form::Thicket], &[Form::Bilberry, Form::Mat, Form::Heather]],
            Home::Wet => [&[Form::Thicket, Form::Stool], &[Form::Heather, Form::Bilberry]],
            Home::Savanna => [&[Form::ThornBush], &[]],
            Home::Desert => [&[Form::GreyShrub], &[Form::Cushion]],
            Home::DrySummer => [&[Form::Mound, Form::Mallee, Form::Broom, Form::TreeHeath], &[Form::Lavender, Form::Cushion]],
            Home::Heath => [&[Form::Gorse, Form::Broom, Form::TreeHeath], &[Form::Heather]],
            Home::Jungle => [&[Form::Understorey], &[]],
        }
    }
    /// Which of the two it has first: a heath and a cold land are their low ones'.
    fn first(self) -> usize {
        usize::from(matches!(self, Home::Cold | Home::Heath))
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
/// How it bears its flowers: what heads (`flora::mat`), how many on its model, how long each, m; the colours they come in; when of its year they are at
/// their most (0 its spring's equinox), how many are open then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flowers {
    pub head: f64,
    pub many: u32,
    pub long: f64,
    pub hues: &'static [V3],
    pub at: f64,
    pub share: f64,
}
/// A form's ranges: its height, m; its width over that; its stems; how far out their feet stand, a share of its half width; how far its outline falls
/// from its middle to its rim (0 as high, 1 to the ground); how far its stems arch over their straight way, of its height; how far up them no leaf
/// grows; its side shoots a stem and how long, of its height; its stems' thickness at their foot, of its height; its dead ones, a share; its sprays,
/// how many and how long, of its height; its leaf; whether it always keeps it; how level its leaves lie; how much straw and how much silver in its
/// green; its thorns, m; its winter twigs' colours; its flowers; its fruit's share; how thick it stands (0 to 1 of its places' cells), how much of
/// that under trees; the room it takes round it, of its height (none: a low one, on the small cells); leaders over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ranges {
    pub tall: [f64; 2],
    pub wide: [f64; 2],
    pub stems: [f64; 2],
    pub foot: f64,
    pub drop: [f64; 2],
    pub arch: f64,
    pub bare: [f64; 2],
    pub shoots: u32,
    pub shoot: f64,
    pub thick: f64,
    pub dead: [f64; 2],
    pub sprays: u32,
    pub spray: f64,
    pub blade: Blade,
    pub keeps: bool,
    pub level: f64,
    pub straw: [f64; 2],
    pub silver: [f64; 2],
    pub thorn: f64,
    pub twigs: &'static [V3],
    pub flowers: Flowers,
    pub fruit: f64,
    pub stands: f64,
    pub shade: f64,
    pub room: Option<f64>,
    pub leaders: u32,
}
/// A table of the forms' ranges, in `FORMS`' order: the code's (`RANGES`), or as the Ascended Editor saved them.
pub type Shrubs = [Ranges; FORMS.len()];

/// Where a world's bushes may grow: each sort of place it has, by its number in `HOMES`, and how much of its land that is.
pub type Grounds = [Option<(TreePlace, f64)>; HOMES.len()];

/// A kind of a world's bushes: its genes; what its model is (its height, m; how many times smaller it is drawn for a model a metre high; its stands'
/// sizes, least and how much more; its ball for a model a metre high); its leaf and how a card bears it, its bark, its colours, its year.
#[derive(Clone, Debug, PartialEq)]
pub struct Shrub {
    pub form: Form,
    /// The places it grows in, a bit each by its number in `HOMES`.
    pub homes: u8,
    pub seed: u32,
    pub high: f64,
    pub wide: f64,
    pub stems: u32,
    pub drop: f64,
    pub bare: f64,
    pub dead: f64,
    pub leaf: Leaf,
    pub spray: Spray,
    pub bark: Bark,
    pub colours: Colours,
    pub habit: Habit,
    pub year: LeafYear,
    pub twig: V3,
    pub bloom: V3,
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
    there.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    // (Each its form, its places' bits, the place it is drawn for.)
    let mut chosen: Vec<(Form, u8, usize)> = Vec::with_capacity(MOST);
    for turn in 0..2 {
        for (i, _) in &there {
            let home = HOMES[*i];
            let which = (home.first() + turn) % 2;
            let forms = home.forms()[which];
            if forms.is_empty() {
                continue;
            }
            let from = (draws[*i][which] * forms.len() as f64) as usize % forms.len();
            let by = |k: usize| forms[(from + k) % forms.len()];
            let has = |f: Form| chosen.iter().position(|c| c.0 == f);
            let new = (0..forms.len()).map(by).find(|f| has(*f).is_none());
            if let Some(f) = new.filter(|_| chosen.len() < MOST) {
                chosen.push((f, 1 << i, *i));
            } else if let Some(k) = (0..forms.len()).find_map(|k| has(by(k))) {
                chosen[k].1 |= 1 << i;
            }
        }
    }
    chosen.sort_unstable_by_key(|c| c.0 as usize);
    let own = seed_in(seed, NTH);
    let made = |(form, homes, i): (Form, u8, usize)| grounds[i].map(|(place, _)| Shrub::drawn((form, homes), seed_in(own, form as u32), &place, world, &table[form as usize]));
    chosen.into_iter().filter_map(made).collect()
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

    fn drawn((form, homes): (Form, u8), seed: u32, place: &TreePlace, w: &TreeWorld, f: &Ranges) -> Shrub {
        let mut s = Stream::new(seed, SIZES);
        // (As high as its ground is wet and its world lets it, drawn evenly in its logarithm: g^(-1/3), as the trees' reach.)
        let wet = clamp(place.moist() / 1.5);
        let at = clamp(lerp(0.2, 0.8, wet) + 0.8 * (s.share() - 0.5));
        let high = exp(lerp(log(f.tall[0]), log(f.tall[1]), at));
        let high = within(high * within(pow(w.gravity.max(0.01), -1.0 / 3.0), 0.7, 1.35), f.tall[0], f.tall[1]);
        let mut one = |r: [f64; 2]| s.between(r[0], r[1]);
        let (wide, stems, drop, bare, dead) = (one(f.wide), round(one(f.stems)) as u32, one(f.drop), one(f.bare), one(f.dead));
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
        let base = [grey(mul(green_of(straw + 0.1 * hue), shiny)), grey(mul(green_of(0.45 * straw + 0.06 * hue), 0.92 * shiny))];
        let mut colours = Colours::of(base, w, place, habit, &mut greens);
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
        let fruit = if form == Form::Holly || which < red { RED_FRUIT } else if which < red + hot { HOT_FRUIT[(h.share() * 3.0) as usize % 3] } else { BLACK_FRUIT };
        let mut k = Shrub {
            form,
            homes,
            seed,
            high,
            wide,
            stems,
            drop,
            bare,
            dead,
            leaf,
            spray,
            bark: bark_of(f, (place, w), (high, &colours, twig), seed),
            colours,
            habit,
            year,
            twig,
            bloom,
            fruit,
            ranges: *f,
            tall: 0.0,
            scale: 1.0,
            sized: [0.0; 2],
            ball: Ball { centre: [0.0; 3], radius: 0.0 },
            mean: [0.0; 3],
        };
        k.measure(&k.made());
        k
    }
    /// Its height from its model, its scale, its stands' sizes (from three fifths of it up to it), its ball, its leaves' mean colour.
    fn measure(&mut self, p: &Plant) {
        self.tall = p.full.chunks_exact(STRIDE).fold(0f64, |t, c| t.max(f64::from(c[1])));
        self.scale = 1.0 / self.tall;
        self.sized = [0.6 * self.tall, 0.4 * self.tall];
        self.ball = super::cacti::ball_from(&p.full, self.scale);
        self.mean = mean_of(&p.full, self.leaves_mat());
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
    /// Its model, in full and at its middle level, as a plant of the flora's is.
    pub fn made(&self) -> Plant {
        plant_of(|l| shapes::grown(self, l))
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
        [hump(self.ranges.flowers.at, 0.16), hump(self.ranges.flowers.at + 0.36, 0.24)]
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
    /// Its colour far off now: its leaves in their tones, its twigs where they have fallen, its flowers over both.
    pub fn far(&self, now: &LookNow) -> V3 {
        let twigs = mix(BARE_TWIGS, self.twig, 0.5);
        let leaves: V3 = core::array::from_fn(|k| self.mean[k] * 0.5 * (now.tone_a[k] + now.tone_b[k]));
        let own = mix(twigs, leaves, if self.ranges.blade == Blade::Whips { 1.0 } else { now.leaves });
        mix(own, self.bloom, within(shapes::flowered(self) * now.bloom[3], 0.0, 0.7))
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
    let slim = Bark { wide: own.wide.min((0.8 * thick).max(0.004)), furrow: own.furrow * clamp(thick / 0.05), dashes: 0.0, moss: 0.5 * own.moss, rings: None, col: mix(own.col, twig, 0.35), ..own };
    if f.blade == Blade::Whips {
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
