//! The small plants (the plant maker's slice 7, docs/plant-maker-plan/10-small-plants.md): a world's own kinds, twenty-two at most, each of one of
//! forty-four forms (ferns, horsetails, flowers, tall herbs, creepers, cushions, lichens, rosettes, big leaves, what stands in water or salt, breathing
//! roots, what is like grass), as its nine sorts of places call for (`Home`): what each needs, in turn (`Home::needs`), the widest places first. A
//! kind's genes are drawn by its own seed within its form's ranges (one table, `table::RANGES`), its greens and its year by its place and its world,
//! as the trees' are; what is like grass takes the green and the straw of the grass that grows there. Its model is at its true size in metres
//! (`shapes`); a fern's frond, a herb's leaf, a flower's head cut and painted from its numbers (draw/shaders/herbs.wgsl).
use base::stream::Stream;
use base::sums::{cos, exp, log, pow, round};
use std::f64::consts::TAU;

use super::year::{Look, LookNow, mean_leaf};
use super::{Plant, STRIDE, V3, mix, mul, plant_of};
use crate::age::look_of;
use crate::pigment::{Colours, green_of};
use crate::place::{TreePlace, TreeWorld, clamp, lerp, within};
use crate::species::seed_in;
use crate::things::Ball;
use crate::year::{Asks, Habit, LeafYear, YearHere};

mod blooms;
mod bursts;
mod shapes;
mod table;
pub use blooms::{Mark, SHARES, SORTS, Sort, Tip, packed};
pub use table::{FORMS, RANGES};

/// The plant maker's salts for the small plants (docs/plant-maker-plan/01: 6120 to 6139): the world's choice of forms; a kind's sizes, its leaves' cut,
/// its greens, its flowers, how its model stands.
const WORLD: u32 = 6120;
const SIZES: u32 = 6121;
const CUT: u32 = 6122;
const GREENS: u32 = 6123;
const HUES: u32 = 6124;
const MODEL: u32 = 6125;
/// A kind's own seed: `seed_in` its world's by this salt, then by its place in what its world needs.
const NTH: u32 = 6126;
/// Whether its flowers close by night.
const CLOSES: u32 = 6127;

/// The most kinds a world has: as many as the things' numbers today's 22 had.
pub const MOST: usize = 22;
/// Triangles a kind's model at most, in full and at its middle level.
pub const FULL_MOST: usize = 1500;
pub const MID_MOST: usize = 720;

/// A small plant's form (plan 10, "What they are").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// After the male and the lady fern: a crown of arching fronds.
    Vase,
    /// After the ostrich fern: a shuttlecock of few upright fronds, narrow at their feet.
    Shuttlecock,
    /// After the hart's tongue: straps, uncut.
    Tongue,
    /// After the oak fern: single small fronds, each a triangle held level.
    OakFern,
    /// Jointed stems, a whorl of thin branches at each joint.
    Horsetail,
    /// Single tall fronds a metre apart, their wings level.
    Bracken,
    /// After the hogweed and the cold islands' megaherbs: great leaves, a stem over a man's head.
    TallHerb,
    Cup,
    Daisy,
    Globe,
    Thistle,
    Umbel,
    /// After the foxglove and the lupin: a tall spike.
    Spire,
    /// After the harebell: nodding bells.
    Bell,
    /// Grey shrubby sponges on the ground.
    Lichen,
    /// After the moss campion: tight domes, starred with flowers.
    Cushion,
    /// A wood's moss, in low soft heaps.
    Moss,
    /// After the clover and the thyme: a mat of small leaves on runners.
    Creeper,
    /// After the houseleek, the aloe and the puya: thick leaves in a spiral.
    Rosette,
    /// After the banana.
    Paddles,
    /// After the elephant's ear.
    Hearts,
    Reed,
    /// After the pampas and the kans: a great tuft, plumes over it.
    Plume,
    /// After the cattail.
    Clubs,
    /// After the papyrus.
    Mops,
    /// After the iris: swords, a few great flowers.
    Swords,
    /// Round stems in a bunch, almost leafless.
    Rushes,
    /// After the water lily.
    Pads,
    /// After the glasswort.
    Candles,
    /// Breathing roots as the mangrove's pencils.
    Pencils,
    /// And as the cypress's knees.
    Knees,
    Tuft,
    Tussock,
    Cotton,
    Feather,
    Hummock,
    /// After the Turk's cap and the daylily: funnels of six petals, turned aside.
    Lily,
    /// After the tulip and the crocus: a closed cup.
    Tulip,
    /// After the coneflower and the rudbeckia: petals hung round a raised heart.
    Coneflower,
    /// After the marigold and the peony: petals in rows.
    Marigold,
    /// Flowers with a face, a lip under it, along an arch.
    Orchid,
    /// After the larkspur and the gladiolus: such flowers all round a tall stem.
    Wand,
    /// After the meadowsweet and the astilbe: a plume of tiny flowers.
    Froth,
    /// After the torch lily and the torch ginger: a great spike in two colours.
    Torch,
}
impl Form {
    pub fn name(self) -> &'static str {
        FORMS[self as usize].0
    }
    pub fn ranges(self) -> &'static Ranges {
        &RANGES[self as usize]
    }
    /// How smooth a skin of wax its leaves have, 0 to 1, as a tree's (`Leaf::waxed`).
    pub fn waxed(self) -> f64 {
        match self {
            Form::Paddles | Form::Hearts | Form::Pads => 0.85,
            Form::Tongue => 0.7,
            Form::Rosette => 0.4,
            Form::Swords | Form::Creeper | Form::Orchid | Form::Torch => 0.3,
            Form::Vase | Form::Shuttlecock | Form::TallHerb => 0.12,
            _ => 0.0,
        }
    }
    /// Whether it is made of the grass of its place.
    pub fn grassy(self) -> bool {
        matches!(self, Form::Tuft | Form::Tussock | Form::Cotton | Form::Feather | Form::Hummock)
    }
}

/// The sorts of places small plants grow in, each its covers' (world/src/numbers/herbs.rs `covers`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Home {
    Woods,
    Meadow,
    Dry,
    Cold,
    Desert,
    Jungle,
    Wet,
    Salt,
    Mangrove,
}
pub const HOMES: [Home; 9] = [Home::Woods, Home::Meadow, Home::Dry, Home::Cold, Home::Desert, Home::Jungle, Home::Wet, Home::Salt, Home::Mangrove];
/// Which other part's plant stands in for one a world has no kind for, the likest first.
fn like(part: u8) -> &'static [u8] {
    match part {
        13 => &[25, 30, 14],
        14 => &[21, 15, 16],
        15 => &[14, 21, 16],
        16 => &[15, 14, 21],
        21 => &[15, 14, 16],
        25 => &[13, 30, 14],
        26 => &[27],
        27 => &[26],
        29 => &[14, 25],
        30 => &[25, 13],
        31 => &[20, 25],
        38 => &[39, 41],
        39 | 40 => &[38, 41],
        41 => &[39, 38],
        _ => &[],
    }
}
/// What one of a place's plants is for: the part it takes there, by the number of today's kind that had it (the rules of where things lie know them by
/// it: world/rules/herbPlaces.wgsl), and the forms that may take it.
pub type Need = (u8, &'static [Form]);
impl Home {
    /// What it needs, the first the most.
    pub fn needs(self) -> &'static [Need] {
        use Form::*;
        match self {
            Home::Woods => &[(10, &[Vase, Shuttlecock, OakFern, Tongue]), (21, &[Spire, Bell, Wand, Froth]), (20, &[Moss]), (14, &[Cup, Daisy, Tulip, Lily]), (33, &[Bracken, TallHerb]), (16, &[Umbel, Froth]), (15, &[Bell, Globe, Orchid, Lily]), (13, &[Tuft]), (19, &[Lichen]), (25, &[Tussock])],
            Home::Meadow => &[(14, &[Daisy, Cup, Tulip, Coneflower]), (16, &[Umbel, Daisy, Froth, Marigold]), (15, &[Globe, Thistle, Marigold, Lily]), (21, &[Spire, Bell, Wand, Orchid]), (20, &[Creeper]), (33, &[TallHerb, Bracken]), (13, &[Tuft]), (25, &[Tussock]), (19, &[Lichen])],
            Home::Dry => &[(25, &[Tussock]), (15, &[Thistle, Globe, Coneflower, Marigold]), (14, &[Cup, Daisy, Tulip]), (30, &[Feather]), (20, &[Rosette, Creeper]), (21, &[Spire, Torch, Wand]), (16, &[Umbel, Daisy, Coneflower]), (33, &[Bracken]), (13, &[Tuft]), (19, &[Lichen]), (10, &[Tongue])],
            Home::Cold => &[(20, &[Cushion]), (19, &[Lichen]), (14, &[Cup, Daisy, Tulip]), (29, &[Cotton]), (31, &[Hummock]), (21, &[Bell, Spire, Wand]), (15, &[Globe]), (33, &[TallHerb]), (16, &[Daisy, Umbel]), (25, &[Tussock]), (13, &[Tuft])],
            Home::Desert => &[(25, &[Tussock]), (20, &[Rosette]), (14, &[Lily, Torch]), (19, &[Lichen])],
            Home::Jungle => &[(26, &[Paddles]), (27, &[Hearts]), (10, &[Vase, Tongue]), (21, &[Torch, Orchid]), (14, &[Orchid, Lily])],
            Home::Wet => &[(38, &[Reed, Plume]), (37, &[Pads]), (41, &[Swords, Rushes]), (39, &[Clubs]), (10, &[Horsetail, Shuttlecock]), (40, &[Mops]), (42, &[Knees])],
            Home::Salt => &[(36, &[Candles])],
            Home::Mangrove => &[(42, &[Pencils, Knees])],
        }
    }
}

/// What its flowers are cut and painted as (draw/shaders/herbs.wgsl).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    None = -1,
    Cup = 0,
    Daisy = 1,
    Globe = 2,
    Bell = 3,
    Thistle = 4,
    Umbel = 5,
    Spire = 6,
    /// Its petals each a card of its own (`blooms::petals`).
    Petals = 7,
    /// A face, its lip under it (`blooms::faces`).
    Face = 8,
    Froth = 9,
    Double = 10,
    Torch = 11,
}
/// How a leaf or a frond is cut (draw/shaders/herbs.wgsl): its pairs of pinnae or lobes (0: entire); where it is widest, a share of its blade; how wide
/// its blade's foot is, of its widest; how deep it is cut, 1 to its rib; its bare stalk, a share of it; how much its pinnae are cut again.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub pairs: [f64; 2],
    pub widest: [f64; 2],
    pub foot: [f64; 2],
    pub deep: [f64; 2],
    pub stalk: [f64; 2],
    pub again: [f64; 2],
}
/// Its flowers: their heads, how wide, m (a spire's long); how many a stem; a daisy's or an umbel's rays; its heart's share of it, and its colour; the
/// colours they come in (none: any, as many of each as the Earth's floras have); when of its year they are at their most (0 its spring's equinox); how
/// many are open then; how many stand in seed after, their colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flowers {
    pub head: Head,
    pub size: [f64; 2],
    pub many: [f64; 2],
    pub rays: [f64; 2],
    pub heart: f64,
    pub yolk: V3,
    pub hues: &'static [V3],
    pub at: f64,
    pub share: f64,
    pub seeds: f64,
    pub seed: V3,
}
/// What it does at its year's bad end: keeps its leaves green, dies back to nothing, stands dead in a colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    Keeps,
    Falls(V3),
    Stands(V3),
}
/// Which law of how thick it stands it follows (world/rules/herbPlaces.wgsl): its part's, as today's; a floor's or a sward's creeping plant's; a dry
/// stony place's; a tall herb's, on deep wet ground; a bracken's;
/// a flower's that stands anywhere there is soil, a jungle's floor, a desert's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Law {
    Part = 0,
    Creeps = 1,
    Dry = 2,
    Deep = 3,
    Bracken = 4,
    Floor = 5,
}
/// A form's ranges: its height, m; its patch's width over that; how many clumps (or domes, stalks, fronds) in it; the leaves of each and how long, of its
/// height, how wide, half over their length; how its youngest and its oldest rise, radians; how much they droop; its stems a clump; its leaves' cut;
/// its flowers; its year's end; how much straw and how much silver in its green; its skin's colours, where it has one (moss, lichen, mud's roots);
/// how thick it stands, a share of its part's cells; its law; the room it takes round it, of its height (none: a small one); how wide it still is its
/// model, pixels: its picture's from there on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ranges {
    pub tall: [f64; 2],
    pub wide: [f64; 2],
    pub many: [f64; 2],
    pub leaves: [f64; 2],
    pub leaf: [f64; 2],
    pub slim: [f64; 2],
    pub lift: [f64; 2],
    pub droop: f64,
    pub stems: [f64; 2],
    pub cut: Cut,
    pub flowers: Flowers,
    pub end: End,
    pub straw: [f64; 2],
    pub silver: [f64; 2],
    pub skins: &'static [V3],
    pub stands: f64,
    pub law: Law,
    pub room: Option<f64>,
    pub reach: f64,
}
/// A table of the forms' ranges, in `FORMS`' order: the code's (`RANGES`), or as the Ascended Editor saved them.
pub type Herbs = [Ranges; FORMS.len()];

/// The grass of a place, for what is made of it: its height, m, its green, its straw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turf {
    pub tall: f64,
    pub green: V3,
    pub straw: V3,
}
/// A sort of place a world has: its climate, how much of its land it is, the grass that grows there the most.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub place: TreePlace,
    pub area: f64,
    pub turf: Option<Turf>,
}
/// Where a world's small plants may grow: each sort of place it has, by its number in `HOMES`.
pub type Grounds = [Option<Ground>; HOMES.len()];

/// A kind of a world's small plants: the part it takes; its genes; what its model is (its height, how many times smaller it is drawn for a model a metre
/// high, its stands' sizes, its ball for a model a metre high); its colours, its year.
#[derive(Clone, Debug, PartialEq)]
pub struct Herb {
    pub form: Form,
    pub part: u8,
    /// What it is in the places it grows in: each place's number in `HOMES`, the part it takes there (its own, or one its world has no kind for).
    pub takes: Vec<(usize, u8)>,
    pub seed: u32,
    pub high: f64,
    pub wide: f64,
    pub many: u32,
    pub leaves: u32,
    pub leaf: f64,
    pub slim: f64,
    pub stems: u32,
    pub lift: [f64; 2],
    /// Its leaves' cut: its pairs, where widest, its foot, how deep, its stalk, how much again.
    pub cut: [f64; 6],
    /// Its heads' width, m; how many a stem; their rays.
    pub head: [f64; 3],
    pub cols: [V3; 2],
    pub colours: Colours,
    pub habit: Habit,
    pub year: LeafYear,
    pub skin: V3,
    /// The sorts its flowers come in, the first the most of them.
    pub sorts: Vec<Sort>,
    /// How steady its place's year is (`TreePlace::steady`): some of its flowers are always open there.
    pub steady: f64,
    pub ranges: Ranges,
    pub tall: f64,
    pub scale: f64,
    pub sized: [f64; 2],
    pub ball: Ball,
    pub mean: V3,
}

/// A world's own small plants, twenty-two at most: each of its places' needs in turn, the widest places first, the first two of each the same on every
/// world, the rest in the world's own order; once there is no more room, a place takes another's kind of the same part and form, or its own likest one.
pub fn herbs(seed: u32, grounds: &Grounds, world: &TreeWorld) -> Vec<Herb> {
    herbs_in(seed, grounds, world, &RANGES)
}
/// The same, its forms' ranges from `table`.
pub fn herbs_in(seed: u32, grounds: &Grounds, world: &TreeWorld, table: &Herbs) -> Vec<Herb> {
    /// (A kind chosen: its form, its part, the place it is made for, its number among all that may be, what it takes.)
    type Chosen = (Form, u8, usize, u32, Vec<(usize, u8)>);
    let mut w = Stream::new(seed, WORLD);
    let draws: [[[f64; 2]; 12]; HOMES.len()] = core::array::from_fn(|_| core::array::from_fn(|_| [w.share(), w.share()]));
    let mut there: Vec<(usize, f64)> = grounds.iter().enumerate().filter_map(|(i, g)| g.map(|g| (i, g.area))).collect();
    there.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    // (Its needs' order: the first two, then the rest as drawn, the earlier the likelier early.)
    let order = |i: usize| -> Vec<usize> {
        let mut o: Vec<usize> = (0..HOMES[i].needs().len()).collect();
        let key = |k: &usize| if *k < 2 { *k as f64 } else { 2.0 + 0.5 * *k as f64 + 8.0 * draws[i][*k][0] };
        o.sort_by(|a, b| key(a).total_cmp(&key(b)));
        o
    };
    let orders: Vec<(usize, Vec<usize>)> = there.iter().map(|t| (t.0, order(t.0))).collect();
    let (mut chosen, mut later): (Vec<Chosen>, Vec<(usize, u8, &[Form])>) = (Vec::with_capacity(MOST), Vec::new());
    let most = orders.iter().map(|o| o.1.len()).max().unwrap_or(0);
    for turn in 0..most {
        for (i, nth) in orders.iter().filter_map(|(i, o)| Some((*i, *o.get(turn)?))) {
            let (part, forms) = HOMES[i].needs()[nth];
            let taken = |f: &Form| chosen.iter().any(|c| c.0 == *f);
            // (Another form than its part's others have; where all are had, one kind does for every place, but in what a place needs the most.)
            if chosen.len() == MOST || (turn > 0 && forms.iter().all(taken)) {
                later.push((i, part, forms));
                continue;
            }
            let from = (draws[i][nth][1] * forms.len() as f64) as usize;
            let by = |k: usize| forms[(from + k) % forms.len()];
            let form = (0..forms.len()).map(by).find(|f| !taken(f)).unwrap_or(by(0));
            chosen.push((form, part, i, (i * 12 + nth) as u32, vec![(i, part)]));
        }
    }
    let mean = |k: usize| grounds[k].map_or(0.0, |g| g.place.mean());
    for (i, part, forms) in &later {
        let off = |c: &Chosen| (mean(c.2) - mean(*i)).abs();
        let same = (0..chosen.len()).filter(|c| chosen[*c].1 == *part && forms.contains(&chosen[*c].0)).min_by(|a, b| off(&chosen[*a]).total_cmp(&off(&chosen[*b])));
        let own = |p: &u8| chosen.iter().position(|c| c.4.contains(&(*i, *p)));
        if let Some(c) = same.or_else(|| like(*part).iter().find_map(own)) {
            chosen[c].4.push((*i, *part));
        }
    }
    chosen.sort_by_key(|c| (c.1, c.2));
    let own = seed_in(seed, NTH);
    let made = |(form, part, i, nth, takes): Chosen| grounds[i].map(|g| Herb::drawn((form, part, takes), seed_in(own, nth), &g, world, &table[form as usize]));
    chosen.into_iter().filter_map(made).collect()
}

const SILVER: V3 = [0.6, 0.62, 0.55];
/// How many of the Earth's flowers are of each colour, over eight floras (F214): yellow and orange, white, red and pink, purple and violet, green, blue
/// (twice as many in mountain ones).
const HUES_OF: [(f64, &[V3]); 6] = [
    (0.31, &[[0.95, 0.83, 0.16], [0.95, 0.68, 0.14], [0.94, 0.9, 0.45], [0.94, 0.5, 0.12], [0.95, 0.74, 0.4], [0.9, 0.86, 0.24], [0.86, 0.58, 0.16]]),
    (0.26, &[[0.93, 0.92, 0.88], [0.94, 0.91, 0.8], [0.93, 0.86, 0.88], [0.86, 0.9, 0.93]]),
    (0.15, &[[0.88, 0.42, 0.58], [0.8, 0.14, 0.12], [0.93, 0.66, 0.74], [0.9, 0.34, 0.2], [0.78, 0.16, 0.36], [0.93, 0.58, 0.48], [0.5, 0.08, 0.14]]),
    (0.14, &[[0.6, 0.3, 0.68], [0.5, 0.38, 0.8], [0.72, 0.45, 0.72], [0.72, 0.22, 0.58], [0.38, 0.2, 0.56], [0.76, 0.66, 0.88]]),
    (0.05, &[[0.72, 0.8, 0.42], [0.8, 0.86, 0.66], [0.56, 0.7, 0.34]]),
    (0.05, &[[0.25, 0.38, 0.85], [0.42, 0.56, 0.9], [0.18, 0.24, 0.66], [0.5, 0.76, 0.88], [0.36, 0.42, 0.76]]),
];

impl Herb {
    /// A kind of a form asked for by name, whatever the place (the Nature Viewer's): drawn as a world's kind of it is, its seed its own.
    pub fn of(form: Form, seed: u32, ground: &Ground, world: &TreeWorld) -> Herb {
        Herb::of_in(form, seed, ground, world, form.ranges())
    }
    /// The same, its form's ranges `ranges`.
    pub fn of_in(form: Form, seed: u32, ground: &Ground, world: &TreeWorld, ranges: &Ranges) -> Herb {
        let part = HOMES.iter().flat_map(|h| h.needs()).find(|n| n.1.contains(&form)).map_or(14, |n| n.0);
        Herb::drawn((form, part, Vec::new()), seed, ground, world, ranges)
    }

    fn drawn((form, part, takes): (Form, u8, Vec<(usize, u8)>), seed: u32, g: &Ground, w: &TreeWorld, f: &Ranges) -> Herb {
        let place = &g.place;
        let mut s = Stream::new(seed, SIZES);
        // (As high as its ground is wet and its world lets it, drawn evenly in its logarithm; moss and herbs by g^(-0.1), plan 10.)
        let wet = clamp(place.moist() / 1.5);
        let at = clamp(lerp(0.25, 0.6, wet) + 0.8 * (s.share() - 0.5));
        let high = exp(lerp(log(f.tall[0]), log(f.tall[1]), at));
        // (What is of its grass, as high as it and more.)
        let high = match g.turf.filter(|_| form.grassy() && form != Form::Hummock) {
            Some(t) => lerp(high, 1.5 * t.tall, 0.5),
            None => high,
        };
        let high = within(high * within(pow(w.gravity.max(0.01), -0.1), 0.8, 1.25), f.tall[0], f.tall[1]);
        let mut one = |r: [f64; 2]| s.between(r[0], r[1]);
        let (wide, many, leaves) = (one(f.wide), round(one(f.many)) as u32, round(one(f.leaves)) as u32);
        // (A form that has leaves has one at the least, whatever its ranges are tried at: none, and nothing of it stands.)
        let leaves = leaves.max(u32::from(form.ranges().leaves[0] >= 1.0));
        let (leaf, slim, stems) = (one(f.leaf), one(f.slim), round(one(f.stems)) as u32);
        let (turn, straw, silver) = (one([-0.12, 0.12]), one(f.straw), one(f.silver));
        // (A spike no longer than what it stands on.)
        let head = [one(f.flowers.size).min(0.6 * high), one(f.flowers.many), round(one(f.flowers.rays))];
        let mut c = Stream::new(seed, CUT);
        let cut = [f.cut.pairs, f.cut.widest, f.cut.foot, f.cut.deep, f.cut.stalk, f.cut.again].map(|r| c.between(r[0], r[1]));
        let here = YearHere::of(place);
        let habit = if f.end == End::Keeps { Habit::Keeps } else { Asks::of(place).dies_back(s.share()) };
        let year = LeafYear::of(&here, habit, 2.0 * s.share() - 1.0);
        let mut greens = Stream::new(seed, GREENS);
        let hue = greens.share();
        let grey = |c: V3| mix(c, SILVER, silver);
        let base = [grey(green_of(straw + 0.1 * hue)), grey(mul(green_of(0.45 * straw + 0.06 * hue), 0.9))];
        let colours = Colours::of(base, w, place, habit, &mut greens);
        let cols = match g.turf.filter(|_| form.grassy()) {
            // (As its grass is drawn: that green under its ground's tone, duller and darker than a leaf's own, draw/shaders/grass/tuft.wgsl.)
            Some(t) => {
                let dull = mix(t.green, [(t.green[0] + t.green[1] + t.green[2]) / 3.0; 3], 0.1);
                [mul(dull, 1.0), mul(dull, 0.8)]
            }
            None => colours.cols,
        };
        let mut h = Stream::new(seed, HUES);
        let sorts = blooms::sorts(form, f, takes.first().is_some_and(|t| t.0 == Home::Cold as usize), &mut h);
        let skin = if f.skins.is_empty() { mul(mix(cols[0], cols[1], 0.5), 0.95) } else { hue_of(f.skins, false, &mut h) };
        let mut k = Herb {
            form,
            part,
            takes,
            seed,
            high,
            wide,
            many,
            leaves,
            leaf,
            slim,
            stems,
            lift: f.lift.map(|l| l + turn),
            cut,
            head,
            cols,
            colours,
            habit,
            year,
            skin,
            sorts,
            steady: place.steady(),
            ranges: *f,
            tall: 0.0,
            scale: 1.0,
            sized: [0.0; 2],
            ball: Ball { centre: [0.0; 3], radius: 0.0 },
            mean: [0.0; 3],
        };
        if let (Some(t), true) = (g.turf, form.grassy() && f.end != End::Keeps) {
            k.ranges.end = End::Stands(t.straw);
        }
        k.measure(&k.made());
        k
    }
    /// Its height from its model, its scale, its stands' sizes (from seven tenths of it up to it), its ball, its mean colour.
    fn measure(&mut self, p: &Plant) {
        self.tall = p.full.chunks_exact(STRIDE).fold(0f64, |t, c| t.max(f64::from(c[1])));
        self.scale = 1.0 / self.tall;
        self.sized = [0.7 * self.tall, 0.3 * self.tall];
        self.ball = super::cacti::ball_from(&[&p.full], self.scale);
        self.mean = if self.skinned() { mul(self.skin, 0.95) } else { mean_leaf(&p.full) };
    }
    /// Whether it is low domes on the ground, that lie as it slopes: moss, lichen, a cushion.
    pub fn heaped(&self) -> bool {
        matches!(self.form, Form::Moss | Form::Lichen | Form::Cushion)
    }
    /// Whether it is a skin alone, no leaves: moss, lichen, a cushion, an earth hummock, breathing roots.
    fn skinned(&self) -> bool {
        matches!(self.form, Form::Moss | Form::Lichen | Form::Cushion | Form::Hummock | Form::Pencils | Form::Knees)
    }

    /// Its name among the things.
    pub fn name(&self) -> &'static str {
        self.form.name()
    }
    /// Whether it is a small one, on the small things' cells.
    pub fn low(&self) -> bool {
        self.ranges.room.is_none()
    }
    /// Whether it throws a shadow near, small as it is: ferns, today's did.
    pub fn casts(&self) -> bool {
        matches!(self.form, Form::Vase | Form::Shuttlecock | Form::Reed | Form::Plume | Form::Clubs | Form::Mops)
    }
    /// Whether it stands in closed beds, thousands to a hectare: its middle level is its model, as today's was.
    pub fn beds(&self) -> bool {
        matches!(self.form, Form::Reed | Form::Clubs | Form::Mops | Form::Rushes | Form::Candles | Form::Pencils)
    }
    /// Its model, in full and at its middle level, as a plant of the flora's is.
    pub fn made(&self) -> Plant {
        plant_of(|l| shapes::grown(self, l))
    }
    /// The numbers its leaves and its heads are cut by (`draw::trees`' `u_leafA` to `C`), and its heads' hearts' colour (`u_barkA`).
    pub fn painted(&self) -> ([f64; 12], [f64; 12]) {
        let [pairs, widest, foot, deep, stalk, again] = self.cut;
        let f = &self.ranges.flowers;
        let whorl = match self.form {
            Form::Horsetail => f64::from(self.leaves),
            // (A papyrus's threads round each of its whorls.)
            Form::Mops => 38.0,
            _ => 0.0,
        };
        let y = f.yolk;
        // (Its sorts: the first by its cut and its second colour, its own its year's; the others each by three numbers, none where it has fewer.)
        let first = self.sorts[0].told();
        let [b, c, d] = [1, 2, 3].map(|n| self.sorts.get(n).map_or([0.0; 3], Sort::told));
        ([round(pairs), widest, foot, deep, stalk, again, whorl, first[0], f64::from(f.head as i8), self.head[2], f.heart, first[2]], [y[0], y[1], y[2], b[0], b[1], b[2], c[0], c[1], c[2], d[0], d[1], d[2]])
    }

    /// How many of its flowers are open at `phase`, a share of their most; those in seed after them.
    fn open(&self, phase: f64) -> [f64; 2] {
        // (A smooth hump round its moment, a seventh of a year each way.)
        let hump = |at: f64, half: f64| {
            let off = ((phase - at + 0.5).rem_euclid(1.0) - 0.5).abs() / half;
            if off < 1.0 { 0.5 + 0.5 * cos(0.5 * TAU * off) } else { 0.0 }
        };
        let some = 0.3 * self.steady;
        [hump(self.ranges.flowers.at, 0.16).max(some), hump(self.ranges.flowers.at + 0.24, 0.24).max(some)]
    }
    /// Its look at `phase` of its year (0 its spring's equinox): its leaves as a tree's of its habit, fallen or standing dead at its end, its flowers.
    pub fn look(&self, phase: f64) -> LookNow {
        let l = look_of(&self.colours, &self.year, self.habit, phase);
        let (mut tone, mut leaves) = (l.tone, l.leaves);
        let to = |c: V3| [0, 1].map(|k: usize| core::array::from_fn(|j| within(c[j] / self.cols[k][j].max(0.02), 0.0, 12.0)));
        let gone = 1.0 - leaves;
        match self.ranges.end {
            End::Keeps => leaves = 1.0,
            End::Falls(c) | End::Stands(c) => {
                let dead: [V3; 2] = to(c);
                let t = clamp(1.6 * gone + 0.6 * clamp(LeafYear::at(&self.year.turned, phase)));
                tone = [mix(tone[0], dead[0], t), mix(tone[1], mul(dead[1], 0.9), t)];
                if matches!(self.ranges.end, End::Stands(_)) {
                    leaves = 1.0;
                }
            }
        }
        let [flowers, seeds] = self.open(phase);
        let bit = |c: V3, share: f64| [c[0], c[1], c[2], share];
        let f = &self.ranges.flowers;
        LookNow { tone_a: tone[0], tone_b: tone[1], leaves, bloom: bit(self.sorts[0].hue, f.share * flowers), fruit: bit(f.seed, (f.seeds * seeds).min(1.0 - f.share * flowers)), buds: 1.0 }
    }
    /// The look its pictures are painted in: all its leaves, and what of its flowers is seen from afar most of its season (`speck` tints both).
    pub fn picture_look(&self) -> Look {
        // (A share of 2: its heads told apart, `headed`: made/pass_sprigged.)
        Look { tone: [[1.0; 3]; 2], leaves: 1.0, bloom: self.headed().then_some(([1.0; 3], 2.0)), fruit: None, on_buds: true }
    }
    /// Whether it is flowers on stems over low leaves (`shapes::flowers`), whose middle level has every head its whole one has.
    pub fn stemmed(&self) -> bool {
        use Form::{Bell, Coneflower, Cup, Daisy, Froth, Globe, Lily, Marigold, Orchid, Spire, Swords, TallHerb, Thistle, Torch, Tulip, Umbel, Wand};
        matches!(self.form, Cup | Daisy | Globe | Thistle | Umbel | Spire | Bell | TallHerb | Swords | Lily | Tulip | Coneflower | Marigold | Orchid | Wand | Froth | Torch)
    }
    /// Whether its flowers close by night: three in four of the kinds whose petals can.
    pub fn closes(&self) -> bool {
        blooms::folds(self.form) && Stream::new(self.seed, CLOSES).share() < 0.75
    }
    /// Whether its pictures hold its flowers' heads apart from its leaves, coloured where they are seen by its plant's own sort, as many as are open (a cushion's lie on it; a reed's
    /// plume, a rush's and a grass's are painted as spikes, a water lily's as its own: their colour is told with their leaves').
    pub fn headed(&self) -> bool {
        self.ranges.flowers.head != Head::None && !matches!(self.form, Form::Cushion | Form::Reed | Form::Plume | Form::Rushes | Form::Feather | Form::Pads)
    }
    /// Its colour far off now: its leaves in their tones; its flowers over them where its pictures do not hold them.
    pub fn far(&self, now: &LookNow) -> V3 {
        let own: V3 = if self.skinned() { self.mean } else { core::array::from_fn(|k| self.mean[k] * 0.5 * (now.tone_a[k] + now.tone_b[k])) };
        if self.headed() {
            return own;
        }
        let [flowers, seeds] = self.over(now);
        mix(mix(own, self.sorts[0].hue, flowers), self.ranges.flowers.seed, seeds)
    }
    /// How much of its far colour its flowers and its seeds are now.
    fn over(&self, now: &LookNow) -> [f64; 2] {
        let over = shapes::flowered(self);
        [within(over * now.bloom[3], 0.0, 0.7), within(over * now.fruit[3], 0.0, 0.5)]
    }
    /// What a field of it is from afar now: its leaves' colour and its flowers' of all its sorts together, or its seeds'; and how much of its ground they hide.
    pub fn field(&self, now: &LookNow) -> (V3, f64) {
        let all: f64 = SHARES[..self.sorts.len()].iter().sum();
        let (_, hues) = self.bloomed(now);
        let hue = core::array::from_fn(|c| hues.iter().zip(&SHARES[..self.sorts.len()]).map(|(s, w)| s[c] * w / all).sum());
        let over = self.over(now);
        (mix(self.far(now), hue, within(1.6 * (over[0] + over[1]), 0.0, 0.8)), 0.55)
    }
    /// How its flowers are told far off, and each of its sorts' colour, its first's where it has no more: under 0, one less than less its share of heads open, in flower
    /// or in seed (`headed`); else how much of its far colour is its flowers' own in the end, where they are of several sorts.
    pub fn bloomed(&self, now: &LookNow) -> (f64, [V3; SORTS]) {
        let [flowers, seeds] = self.over(now);
        let hues = core::array::from_fn(|n| self.sorts.get(n).unwrap_or(&self.sorts[0]).hue);
        if self.headed() {
            let open = now.bloom[3] + now.fruit[3];
            return (-1.0 - open, hues.map(|h| mix(h, self.ranges.flowers.seed, now.fruit[3] / open.max(1e-6))));
        }
        (if self.sorts.len() > 1 { flowers * (1.0 - seeds) } else { 0.0 }, hues)
    }
}

/// A colour of these, or of the Earth's flowers' where none are said, a little its own.
fn hue_of(of: &[V3], high: bool, h: &mut Stream) -> V3 {
    let (which, draw, light) = (h.share(), h.share(), h.between(0.9, 1.08));
    let pick = |of: &[V3]| of[((draw * of.len() as f64) as usize).min(of.len() - 1)];
    let c = if of.is_empty() {
        let weight = |k: usize| HUES_OF[k].0 * if high && k == 5 { 2.0 } else { 1.0 };
        let mut left = which * (0..HUES_OF.len()).map(weight).sum::<f64>();
        let k = (0..HUES_OF.len()).find(|k| {
            left -= weight(*k);
            left <= 0.0
        });
        pick(HUES_OF[k.unwrap_or(0)].1)
    } else {
        pick(of)
    };
    c.map(|v| within(v * light, 0.02, 0.95))
}
