// The bamboos (docs/plant-maker-plan/03): a world's one bamboo of five forms, drawn by its seed among those its place's climate lets stand (a loose thicket,
// a giant, a thorned one, a grove of single culms, a weeping mountain one), as tall as its world's pull lets it, its culms of its world's colours; laid out
// at each age as culms from one foot (`lay`), each with its internodes (`profile`), then meshed with their branches and leaves, nothing grown (`tube`).
use base::stream::Stream;
use base::sums::{pow, round};
use serde::{Deserialize, Serialize};

use crate::age::Age;
use crate::bark::{Bark, BarkSort, V3, mix, times};
use crate::leaf::{Leaf, LeafPlace};
use crate::mesh::tree::{LIMITS, Made};
use crate::pigment::{Colours, green_of, in_world};
use crate::place::{Mark, TreePlace, TreeWorld, clamp, lerp, within};
use crate::species::{Build, Form, Genes, Matter, Want, Ways, Whole, seed_in};
use crate::year::{Habit, LeafYear, YearHere};

mod forms;
mod lay;
mod profile;
mod tube;
pub use forms::{BAMBOO_FORMS, BambooForm, Bamboos, FORMS, Own, Range};
pub use lay::{COUNT, Culm, Laid, Ring, laid};
pub use profile::{Joints, SHORT};

/// Its draws, the plant maker's own (docs/plant-maker-plan/01, the bamboos' twenty): its form, its sizes, its culms' places, its node, its culms' colour,
/// its leaves' colours, its leaf, its branches, its sprays, its pace, how yellow its leaves.
const SALTS: [u32; 11] = [6040, 6041, 6042, 6043, 6044, 6045, 6046, 6047, 6048, 6049, 6050];

/// Each age's triangles against the grown's: `LIMITS`' own ratio.
pub const RATIO: [f64; 7] = [0.3, 0.6, 1.0, 1.25, 1.25, 0.42, 0.58];
/// How many of its middle level's triangles its far one has.
pub const FAR: f64 = 0.4;
/// The most triangles a bamboo may have at an age, in full (0), at its middle level (1) or at its far one (2).
pub fn most_triangles(g: &Culms, age: Age, level: usize) -> f64 {
    let aim = [g.own.aims[0], g.own.aims[1], FAR * g.own.aims[1]][level];
    (aim * RATIO[age as usize]).min(LIMITS[age as usize][level])
}

/// What its nodes are painted by, 0 to 1 each: how swollen; how deep the groove over each branch; the white ring of wax under them, the pale hairy band;
/// how striped its culms, how far up it keeps its sheaths; its second colour, its stripes' or its sheaths'.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub ridge: f64,
    pub groove: f64,
    pub ring: f64,
    pub hairs: f64,
    pub stripes: f64,
    pub kept: f64,
    pub second: V3,
}
/// A bamboo's genes: its form; its height grown and its culms' radius at their foot, m; how many culms are laid, its clump's radius at the ground, how far
/// apart a grove's stand, m (0: a clump); its internodes, where the longest is, how many short at its foot; from how high up it branches, how far it arches,
/// shares of its height; its nodes; and its form's own numbers, from the table it was drawn by: all that laying it out and meshing it read.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Culms {
    pub form: BambooForm,
    pub tall: f64,
    pub r: f64,
    pub culms: u32,
    pub foot: f64,
    pub apart: f64,
    pub joints: u32,
    pub peak: f64,
    pub short: u32,
    pub line: f64,
    pub arch: f64,
    pub node: Node,
    pub own: Own,
}
impl Culms {
    /// Its form by its seed, among those its place lets stand; its sizes by its seed, its rain a little, its world's pull (× g^(-1/3)); `tall`: so many
    /// times as tall as its own (`Want`); `asked`: that form, whatever its place and its seed.
    pub fn of(seed: u32, p: &TreePlace, w: &TreeWorld, tall: f64, asked: Option<BambooForm>) -> Culms {
        Culms::of_in(seed, p, w, tall, asked, &FORMS)
    }
    /// The same, its forms' ranges from `forms` (as saved, `world::saved`).
    pub fn of_in(seed: u32, p: &TreePlace, w: &TreeWorld, tall: f64, asked: Option<BambooForm>, forms: &Bamboos) -> Culms {
        let form = asked.unwrap_or_else(|| drawn(seed, p, forms));
        let f = &forms[form as usize];
        let wet = clamp(p.moist() / 1.5);
        let mut r = Stream::new(seed, SALTS[1]);
        let [size, stout, foot, apart, many, peak, short, line, arch]: [f64; 9] = std::array::from_fn(|_| r.share());
        let of = |v: [f64; 2], t: f64| lerp(v[0], v[1], t);
        let high = of(f.tall, 0.1 + 0.8 * size) * lerp(0.9, 1.06, wet) * pow(w.gravity.max(0.05), -1.0 / 3.0) * tall;
        let high = within(high, f.tall[0], f.tall[1]);
        // (H = 3.3 d^0.7, m and cm: a fit to real ones, plan 03; its form's stouter or slimmer.)
        let thick = pow(high / 3.3, 1.0 / 0.7) * of(f.stout, stout);
        let mut n = Stream::new(seed, SALTS[3]);
        let [ridge, groove, ring, hairs, kept]: [f64; 5] = [f.ridge, f.groove, f.ring, f.hairs, f.kept].map(|v| of(v, n.share()));
        Culms {
            form,
            tall: high,
            r: 0.005 * within(thick, f.girth[0], f.girth[1]),
            culms: f.culms,
            foot: of(f.foot, foot),
            apart: of(f.apart, apart),
            joints: round(of(f.joints.map(f64::from), 0.7 * (high - f.tall[0]) / (f.tall[1] - f.tall[0]).max(0.1) + 0.3 * many)) as u32,
            peak: of(f.peak, peak),
            short: round(of(f.short.map(f64::from), short)) as u32,
            line: of(f.line, line),
            // (More under rain.)
            arch: of(f.arch, 0.75 * arch + 0.25 * wet),
            node: Node { ridge, groove, ring, hairs, stripes: 0.0, kept, second: [0.0; 3] },
            own: f.own,
        }
    }
}

/// The form a seed draws among those its place lets stand; where it lets none, the hardiest in the cold, else the one that bears a dry season.
fn drawn(seed: u32, p: &TreePlace, forms: &Bamboos) -> BambooForm {
    let odds = BAMBOO_FORMS.map(|(_, f)| forms[f as usize].odds_at(p));
    let sum: f64 = odds.iter().sum();
    if sum <= 0.0 {
        return if p.coldest() < forms[BambooForm::Thicket as usize].cold { BambooForm::Mountain } else { BambooForm::Thicket };
    }
    let mut left = Stream::new(seed, SALTS[0]).share() * sum;
    let mut own = BambooForm::Thicket;
    for ((_, f), o) in BAMBOO_FORMS.into_iter().zip(odds).filter(|(_, o)| *o > 0.0) {
        own = f;
        left -= o;
        if left < 0.0 {
            break;
        }
    }
    own
}

/// Dead straw, a bamboo's.
const STRAW: V3 = [0.68, 0.57, 0.36];
/// Its culms' colours, and its nodes with them: mostly green, some golden, golden striped green, black, or blue with wax (F158, F159); its green its
/// world's pigment's, its sheaths' tan or a dark red-brown their own.
fn skin(seed: u32, node: Node, w: &TreeWorld) -> (V3, Node) {
    let mut r = Stream::new(seed, SALTS[4]);
    let [which, straw, tint, sheath]: [f64; 4] = std::array::from_fn(|_| r.share());
    let green = in_world(times(green_of(0.16 + 0.26 * straw), 0.92 + 0.12 * tint), w);
    let gold = in_world([0.68, 0.54 + 0.05 * tint, 0.2], w);
    let husk = mix([0.62, 0.5, 0.33], [0.42, 0.29, 0.2], sheath);
    let plain = Node { second: husk, ..node };
    match which {
        x if x < 0.64 => (green, plain),
        x if x < 0.74 => (gold, plain),
        x if x < 0.82 => (gold, Node { stripes: 0.6 + 0.4 * straw, second: times(green, 0.9), ..node }),
        x if x < 0.89 => (mix([0.11, 0.09, 0.09], [0.17, 0.12, 0.09], tint), plain),
        _ => (mix(green, [0.46, 0.58, 0.56], 0.55), Node { ring: node.ring.max(0.8), ..plain }),
    }
}
/// Its leaf: long and narrow, its form's by its seed and its rain, no lobe, no tooth, hanging.
fn leaf_of(seed: u32, f: &Range, p: &TreePlace, w: &TreeWorld, tall: f64) -> Leaf {
    let mean = p.mean();
    let hottest = p.warmth.iter().fold(f64::NEG_INFINITY, |most, t| most.max(*t)) + 5.0;
    let place = LeafPlace { mean, hottest, moist: p.moist(), wind: p.wind, air: w.density(mean), gravity: w.gravity, light: w.light(), tall, kept: true };
    let mut r = Stream::new(seed, SALTS[6]);
    let blade = Leaf::of(&place, &mut r);
    let long = lerp(f.leaf[0], f.leaf[1], 0.65 * r.share() + 0.35 * clamp(p.moist() / 1.5));
    let ratio = lerp(f.narrow[0], f.narrow[1], r.share());
    Leaf { long, ratio, belly: 0.8, lobes: 0.0, deep: 0.0, teeth: 0.0, tip: 0.35, leaflets: 0.0, hang: f.own.hang.min(1.0), needles: None, ..blade }
}

/// A bamboo whole (`Sort::Culms`; `asked`: of that form, else its place's and its seed's): its genes, its culms' colour as its bark's, its leaves in its
/// world's pigment, never bare; its sizes grown told as a tree's (`wide` all of it, `foot` its clump's radius at the ground, a grove's one culm's).
pub fn whole(seed: u32, p: &TreePlace, w: &TreeWorld, want: Want, asked: Option<BambooForm>) -> Whole {
    whole_in(seed, p, w, want, asked, &FORMS)
}
/// The same, its forms' ranges from `forms` (as saved, `world::saved`).
pub fn whole_in(seed: u32, p: &TreePlace, w: &TreeWorld, want: Want, asked: Option<BambooForm>, forms: &Bamboos) -> Whole {
    let mut culms = Culms::of_in(seed, p, w, want.tall, asked, forms);
    let (col, node) = skin(seed, culms.node, w);
    culms.node = node;
    let (mark, here) = (Mark::of(w, p), YearHere::of(p));
    let hue = Stream::new(seed, SALTS[10]).share();
    let colours = Colours::of([green_of(0.16 + 0.14 * hue), green_of(0.06 + 0.1 * hue)], w, p, Habit::Keeps, &mut Stream::new(seed, SALTS[5]));
    let bark = Bark { kind: BarkSort::Smooth, col, under: times(col, 0.6), furrow: 0.0, wide: 0.04, long: 8.0, peel: 0.0, dashes: 0.0, moss: 0.0, lichen: 0.0, rings: None };
    let leaf = leaf_of(seed, &forms[culms.form as usize], p, w, culms.tall);
    let matter = Matter { kept: true, bark, cols: colours.cols, twig_col: mix(col, [0.5, 0.44, 0.3], 0.4), leaf, frond: None, climbers: None };
    let genes = Genes {
        tall: culms.tall,
        wide: 0.0,
        base: 0.8 * culms.line,
        foot: 0.0,
        widest: 0.6,
        under: 2.0,
        over: 2.0,
        flat: 0.0,
        lead: 0.6,
        angle: 0.5,
        space: 0.3,
        rise: 0.3,
        rise_side: 0.1,
        shed: 0.1,
        stems: culms.culms,
        bottle: 0.0,
        stilts: 0.0,
        planks: 0.0,
        wander: 0.0,
        crook: 0.0,
        lop: 0.5,
        years: 20.0,
        vigour: 1.9,
    };
    let early = 2.0 * Stream::new(seed, SALTS[9]).share() - 1.0;
    let mut whole = Whole {
        seed,
        ways: Ways { shade: 0.45, first: 0.7, roof: 1.0 },
        genes,
        build: Build::Culms { culms },
        matter,
        young: mark.young,
        most: 0.95 * mark.ceiling,
        form: Form::Clump,
        mark,
        colours,
        habit: Habit::Keeps,
        early,
        year: LeafYear::of(&here, Habit::Keeps, early),
    };
    // (Its width and its foot, what the world stands it by: as it is drawn.)
    let grown = laid(&culms, seed, 0, Age::Grown);
    whole.genes.wide = 2.0 * tube::reach_of(&culms, &grown, seed, &whole.matter);
    whole.genes.foot = grown.foot;
    whole
}

/// One of a bamboo species, by its own number (0 the species as described), at an age: laid out and meshed, nothing grown (`tries` 0).
pub fn made(species: &Whole, culms: &Culms, tree: u32, age: Age) -> Made {
    let laid = laid(culms, species.seed, tree, age);
    let own = if tree == 0 { species.seed } else { seed_in(species.seed, tree) };
    let (tree, tall) = tube::tree_of(culms, &laid, own, age, &species.matter);
    Made { tree, tries: 0, tall, foot: laid.foot, feet: laid.feet(), perch: None, end: None }
}
