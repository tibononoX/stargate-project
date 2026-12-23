// The column cacti, the desert's tree (docs/plant-maker-plan/04): a world's one column of five forms, drawn by its seed (a saguaro, a cardon, an organ
// pipe, a tree cactus, a woolly column), as tall as its world's pull lets it, its valleys as deep as its dry season, as woolly as its cold, its skin its
// world's green; laid out at each age as stems of rings, each ring with as many ribs as its girth bears (`lay`), then meshed, nothing grown (`tube`).
use base::stream::Stream;
use base::sums::{pow, round};
use serde::{Deserialize, Serialize};

use crate::age::Age;
use crate::bark::{Bark, BarkSort, V3, mix, times};
use crate::leaf::{Leaf, LeafPlace};
use crate::mesh::tree::{LIMITS, Made};
use crate::pigment::{Colours, Guise, green_of, in_world};
use crate::place::{Mark, TreePlace, TreeWorld, clamp, lerp, within};
use crate::species::{Build, Form, Genes, Matter, Want, Ways, Whole};
use crate::year::{Habit, LeafYear, YearHere};

mod lay;
mod tube;
pub use lay::{Laid, Ring, Stem, laid};

/// Its draws, the plant maker's own (docs/plant-maker-plan/01, the cacti's twenty): its form, its sizes, its stems' places, its ribs, its skin, its
/// colours, one of its kind apart, a dead one's breaks, its leaf (never seen), its pace.
const SALTS: [u32; 10] = [6020, 6021, 6022, 6023, 6024, 6025, 6026, 6027, 6028, 6029];

/// The five forms (plan 04, "The kinds").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColumnForm {
    Saguaro,
    Cardon,
    OrganPipe,
    Tree,
    Woolly,
}
/// Each form by its name, in `FORMS`' order: what a viewer offers to ask for one (`whole`).
pub const COLUMN_FORMS: [(&str, ColumnForm); 5] = [
    ("Saguaro", ColumnForm::Saguaro),
    ("Cardon", ColumnForm::Cardon),
    ("Organ pipe", ColumnForm::OrganPipe),
    ("Tree cactus", ColumnForm::Tree),
    ("Woolly column", ColumnForm::Woolly),
];

/// Its ribs by its girth, m round: so many at `at`, one more for each `each` m more of it, never fewer than `least` nor more than `most` (they rise one
/// at a time as the stem widens, F170).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ribs {
    pub at: f64,
    pub first: f64,
    pub each: f64,
    pub least: f64,
    pub most: f64,
}
impl Ribs {
    pub fn of(&self, girth: f64) -> u32 {
        within(self.first + ((girth - self.at) / self.each).floor(), self.least, self.most) as u32
    }
}
/// A form's ranges: its height grown, m; its trunk's radius at its foot, m; its stems' (an arm's) against its trunk's; how high its stems part, m (a
/// saguaro's lowest arm, a cardon's, an organ pipe's or a tree cactus's trunk; none for a woolly's, from the ground); its arms or stems grown (a woolly's
/// all of them); the most it may have old; its ribs; its spines, m long; how deep its ribs against others'; how many worlds draw it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub tall: [f64; 2],
    pub trunk: [f64; 2],
    pub stem: [f64; 2],
    pub part: [f64; 2],
    pub stems: [u32; 2],
    pub most: u32,
    pub ribs: Ribs,
    pub spines: [f64; 2],
    pub deep: f64,
    pub odds: f64,
}
/// By form (F38, F171, F173: the saguaro 3 to 16 m, its arms from 2.4 to 6 m up; the cardon 8 to 15 m on a short trunk to 1.5 m; the organ pipe 4 to 7 m,
/// stems 12 to 18 cm across from a short trunk; a tree cactus 4 to 10 m, a crown of 5 to 10 stems on its trunk; a woolly 2 to 8 m, one stem or a few).
pub const FORMS: Columns = [
    Range {
        tall: [3.0, 16.0],
        trunk: [0.15, 0.32],
        stem: [0.55, 0.72],
        part: [2.4, 6.0],
        stems: [0, 8],
        most: 10,
        ribs: Ribs { at: 0.6, first: 12.0, each: 0.12, least: 10.0, most: 24.0 },
        spines: [0.04, 0.07],
        deep: 1.0,
        odds: 0.3,
    },
    Range {
        tall: [8.0, 15.0],
        trunk: [0.28, 0.45],
        stem: [0.4, 0.55],
        part: [0.6, 1.5],
        stems: [5, 10],
        most: 14,
        ribs: Ribs { at: 0.8, first: 11.0, each: 0.15, least: 9.0, most: 17.0 },
        spines: [0.01, 0.03],
        deep: 1.0,
        odds: 0.2,
    },
    Range {
        tall: [4.0, 7.0],
        trunk: [0.14, 0.22],
        stem: [0.32, 0.42],
        part: [0.2, 0.5],
        stems: [6, 12],
        most: 14,
        ribs: Ribs { at: 0.35, first: 12.0, each: 0.045, least: 10.0, most: 19.0 },
        spines: [0.01, 0.025],
        deep: 1.1,
        odds: 0.2,
    },
    Range {
        tall: [4.0, 10.0],
        trunk: [0.13, 0.24],
        stem: [0.45, 0.6],
        part: [1.5, 4.0],
        stems: [5, 10],
        most: 12,
        ribs: Ribs { at: 0.5, first: 6.0, each: 0.12, least: 4.0, most: 12.0 },
        spines: [0.005, 0.02],
        deep: 1.6,
        odds: 0.15,
    },
    Range {
        tall: [2.0, 8.0],
        trunk: [0.1, 0.28],
        stem: [1.0, 1.0],
        part: [0.0, 0.0],
        stems: [1, 4],
        most: 6,
        ribs: Ribs { at: 0.5, first: 12.0, each: 0.06, least: 10.0, most: 30.0 },
        spines: [0.03, 0.05],
        deep: 0.6,
        odds: 0.15,
    },
];
/// A table of the five forms' ranges, in `COLUMN_FORMS`' order: the code's (`FORMS`), or as the Ascended Editor saved them (`world::saved`).
pub type Columns = [Range; 5];
/// Each form's triangles grown, in full and at its middle level (plan 04, "Its aims"), held to as a most; the other ages by `LIMITS`' own ratio (`RATIO`).
pub const AIMS: [[f64; 2]; 5] = [[4600.0, 500.0], [5000.0, 500.0], [4400.0, 500.0], [2600.0, 350.0], [3200.0, 300.0]];
pub const RATIO: [f64; 7] = [0.3, 0.6, 1.0, 1.25, 1.25, 0.42, 0.58];
/// The most triangles a form may have at an age, in full or at its middle level.
pub fn most_triangles(form: ColumnForm, age: Age, mid: bool) -> f64 {
    let lvl = usize::from(mid);
    (AIMS[form as usize][lvl] * RATIO[age as usize]).min(LIMITS[age as usize][lvl])
}

/// A column's genes: its form; its height grown, m; its trunk's radius at its foot, m; its stems' against it; how high its stems part, m; its arms or
/// stems grown; how deep its valleys, a share of its radius (~0.06 full to ~0.15 dry); its wool (spines' cover), 0 to 0.8; its spines' length, m; how far
/// it leans, radians.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ribbed {
    pub form: ColumnForm,
    pub tall: f64,
    pub trunk: f64,
    pub stem: f64,
    pub part: f64,
    pub stems: u32,
    pub deep: f64,
    pub wool: f64,
    pub spines: f64,
    pub lean: f64,
    /// Its form's most stems old, and its ribs by its girth, from the table it was drawn by (`Range`): what laying it out reads.
    pub most: u32,
    pub ribs: Ribs,
}
impl Ribbed {
    /// Its form by its seed, more woolly ones where it is cold, more tree cacti where it is less dry; its sizes by its seed, its rain a little, its
    /// world's pull (× g^(-1/3), its girth × g^(1/6)); `tall`: so many times as tall as its own (`Want`); `asked`: that form, whatever its seed
    /// would draw (its other genes drawn as they would be).
    pub fn of(seed: u32, p: &TreePlace, w: &TreeWorld, tall: f64, asked: Option<ColumnForm>) -> Ribbed {
        Ribbed::of_in(seed, p, w, tall, asked, &FORMS)
    }
    /// The same, its forms' ranges from `forms` (as saved, `world::saved`).
    pub fn of_in(seed: u32, p: &TreePlace, w: &TreeWorld, tall: f64, asked: Option<ColumnForm>, forms: &Columns) -> Ribbed {
        let asks = YearHere::of(p).asks();
        let cold = clamp((8.0 - p.coldest()) / 14.0);
        let wet = clamp(p.moist() / 0.6);
        let odds = COLUMN_FORMS.map(|(_, f)| {
            forms[f as usize].odds
                * match f {
                    ColumnForm::Woolly => 1.0 + 3.0 * cold,
                    ColumnForm::Tree => (1.0 + 2.0 * wet) * (1.0 - 0.6 * cold),
                    _ => 1.0 - 0.6 * cold,
                }
        });
        let mut left = Stream::new(seed, SALTS[0]).share() * odds.iter().sum::<f64>();
        let form = COLUMN_FORMS.into_iter().zip(odds).find(|(_, o)| {
            left -= o;
            left < 0.0
        });
        let form = asked.unwrap_or(form.map_or(ColumnForm::Woolly, |((_, f), _)| f));
        let f = &forms[form as usize];
        let mut r = Stream::new(seed, SALTS[1]);
        let [size, girth, stem, part, many, spine, lean, deep, wool]: [f64; 9] = std::array::from_fn(|_| r.share());
        let pull = w.gravity.max(0.05);
        let high = lerp(f.tall[0], f.tall[1], 0.12 + 0.76 * size) * lerp(0.88, 1.08, wet) * pow(pull, -1.0 / 3.0) * tall;
        let stems = match form {
            ColumnForm::Saguaro => round(8.0 * pow(many, 1.6)),
            _ => round(lerp(f64::from(f.stems[0]), f64::from(f.stems[1]), many)),
        };
        Ribbed {
            form,
            tall: within(high, f.tall[0], f.tall[1]),
            trunk: within(lerp(f.trunk[0], f.trunk[1], 0.5 * girth + 0.5 * size) * pow(pull, 1.0 / 6.0), f.trunk[0], f.trunk[1]),
            stem: lerp(f.stem[0], f.stem[1], stem),
            part: lerp(f.part[0], f.part[1], part),
            stems: stems as u32,
            deep: within((0.06 + 0.09 * clamp(asks.dry / 0.5)) * f.deep * lerp(0.85, 1.15, deep), 0.04, 0.25),
            wool: if form == ColumnForm::Woolly { within(0.45 + 0.25 * cold + 0.1 * wool, 0.0, 0.8) } else { 0.25 * cold * wool },
            spines: lerp(f.spines[0], f.spines[1], spine),
            lean: 0.05 * lean + 0.03 * clamp(p.wind / 8.0),
            most: f.most,
            ribs: f.ribs,
        }
    }
}

/// Its skin under the Sun: green, blue-green or grey-blue wax, purple-ish where cold or dry (plan 04, "Skin"); whether waxed; then in its world's light,
/// paler as its wool is thicker.
fn skin(seed: u32, g: &Ribbed, p: &TreePlace, w: &TreeWorld) -> (V3, bool, V3) {
    let mut r = Stream::new(seed, SALTS[4]);
    let [which, straw, purple]: [f64; 3] = std::array::from_fn(|_| r.share());
    let green = times(green_of(0.18 + 0.2 * straw), 0.72);
    let (sun, waxed) = match which {
        x if x < 0.45 => (green, false),
        x if x < 0.75 => (mix(green, [0.32, 0.46, 0.42], 0.45), true),
        _ => (mix(green, [0.44, 0.5, 0.52], 0.6), true),
    };
    let asks = YearHere::of(p).asks();
    let stressed = clamp((asks.dry - 0.4) / 0.4).max(clamp((4.0 - p.coldest()) / 10.0));
    let sun = mix(sun, [0.42, 0.3, 0.4], 0.35 * stressed * purple);
    (sun, waxed, mix(in_world(sun, w), [0.8, 0.78, 0.72], 0.5 * g.wool))
}

/// A column cactus whole (`Sort::Ribbed`; `asked`: of that form, else its seed's): its genes, its skin as its bark's colour (what the trees' shader
/// paints mat 35 by), never bare; its sizes grown told as a tree's (`wide` all of it, `foot` its trunk's radius at the ground, or its stems' clump's).
pub fn whole(seed: u32, p: &TreePlace, w: &TreeWorld, want: Want, asked: Option<ColumnForm>) -> Whole {
    whole_in(seed, p, w, want, asked, &FORMS)
}
/// The same, its forms' ranges from `forms` (as saved, `world::saved`).
pub fn whole_in(seed: u32, p: &TreePlace, w: &TreeWorld, want: Want, asked: Option<ColumnForm>, forms: &Columns) -> Whole {
    let ribbed = Ribbed::of_in(seed, p, w, want.tall, asked, forms);
    let mark = Mark::of(w, p);
    let here = YearHere::of(p);
    let (sun, waxed, col) = skin(seed, &ribbed, p, w);
    let drawn = Colours::of([sun, times(sun, 0.8)], w, p, Habit::Keeps, &mut Stream::new(seed, SALTS[5]));
    let colours = Colours { cols: [col, times(col, 0.8)], guise: if waxed { Guise::Wax } else { Guise::Plain }, ..drawn };
    let grown = laid(&ribbed, seed, 0, Age::Grown);
    let (wide, foot) = (2.0 * grown.reach(), grown.foot());
    let stems = if ribbed.form == ColumnForm::Woolly { grown.stems.len() as u32 } else { 1 };
    let genes = Genes {
        tall: ribbed.tall,
        wide,
        base: 0.0,
        foot,
        widest: 0.5,
        under: 2.0,
        over: 2.0,
        flat: 0.0,
        lead: 0.6,
        angle: 0.5,
        space: 0.3,
        rise: 0.3,
        rise_side: 0.1,
        shed: 0.1,
        stems,
        bottle: 0.0,
        stilts: 0.0,
        planks: 0.0,
        wander: 0.0,
        crook: 0.0,
        lop: 0.5,
        years: 20.0,
        vigour: 1.9,
    };
    let mean = p.mean();
    let place = LeafPlace {
        mean,
        hottest: p.warmth.iter().fold(f64::NEG_INFINITY, |most, t| most.max(*t)) + 5.0,
        moist: p.moist(),
        wind: p.wind,
        air: w.density(mean),
        gravity: w.gravity,
        light: w.light(),
        tall: ribbed.tall,
        kept: true,
    };
    let blade = Leaf::of(&place, &mut Stream::new(seed, SALTS[8]));
    let bark = Bark { kind: BarkSort::Smooth, col, under: times(col, 0.55), furrow: 0.0, wide: 0.04, long: 5.0, peel: 0.0, dashes: 0.0, moss: 0.0, lichen: 0.0, rings: None };
    let matter = Matter {
        kept: true,
        bark,
        cols: colours.cols,
        twig_col: times(col, 0.9),
        leaf: Leaf { lobes: 0.0, teeth: 0.0, tip: 0.0, leaflets: 0.0, ..blade },
        frond: None,
        climbers: None,
    };
    let early = 2.0 * Stream::new(seed, SALTS[9]).share() - 1.0;
    Whole {
        seed,
        ways: Ways { shade: 0.05, first: 0.5, roof: 1.0 },
        genes,
        build: Build::Ribbed { ribbed },
        matter,
        young: mark.young,
        most: 0.95 * mark.ceiling,
        form: Form::Column,
        mark,
        colours,
        habit: Habit::Keeps,
        early,
        year: LeafYear::of(&here, Habit::Keeps, early),
    }
}

/// One of a column species, by its own number (0 the species as described), at an age: laid out and meshed, nothing grown (`tries` 0).
pub fn made(species: &Whole, ribbed: &Ribbed, tree: u32, age: Age) -> Made {
    let (tree, tall, foot) = tube::tree_of(ribbed, species.seed, tree, age, &species.at(age).matter);
    Made { tree, tries: 0, tall, foot, feet: Vec::new(), perch: None, end: None }
}
