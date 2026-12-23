//! The mushrooms (the plant maker's slice 4, docs/plant-maker-plan/05-mushrooms.md): a world's own kinds, four at most, each of one of seven forms
//! (agaric, bolete, funnel, parasol, ink cap, puffball, wood tuft), as its woods and its meadows call for: their genes drawn by each kind's own seed
//! within its form's ranges (one table, `FORMS`); none over a hand (a cap of 25 cm at the most: the owner's rule). A kind's model is a few of them
//! together, of every age, each with its own number, at its true size in metres, made as the flora's plants are (`plant_of`): caps and stems turned
//! from outlines (`shapes`), what is finer painted (draw/shaders/fungi.wgsl: gills, pores, ridges, warts, scales, a skirt, a bulb's ruffs).
use base::stream::Stream;
use base::sums::{exp, log, round, sqrt};

use super::year::{Look, LookNow, look_now, mean_leaf};
use super::{Plant, STRIDE, V3, plant_of};
use crate::place::{TreePlace, TreeWorld, clamp, lerp, within};
use crate::species::seed_in;
use crate::things::Ball;

mod shapes;
use shapes::together;
pub use shapes::{One, laid};

/// The plant maker's salts for the mushrooms (docs/plant-maker-plan/01: 6060 to 6079): the world's choice of forms; a kind's sizes, its outline, its
/// colours, how it stands together.
const WORLD: u32 = 6060;
const SIZES: u32 = 6061;
const SHAPE: u32 = 6062;
const COLOURS: u32 = 6063;
const MODEL: u32 = 6064;
const LAID: u32 = 6066;
/// A kind's own seed: `seed_in` its world's by this salt, then by its form's place.
const NTH: u32 = 6065;

/// The most kinds a world has (plan 08, "Budgets").
pub const MOST: usize = 4;
/// The widest a cap ever is, m: a hand.
pub const HAND: f64 = 0.25;
/// Triangles a mushroom at most, in full and at its middle level.
pub const FULL_MOST: usize = 224;
pub const MID_MOST: usize = 64;

/// A mushroom's form (plan 05, "The kinds").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// After the fly agaric: warts, a skirt, a bulb with ruffs.
    Agaric,
    /// After the cep: a bun on a stout swollen stem, pores under it.
    Bolete,
    /// After the chanterelle: a funnel, ridges running down its stem.
    Funnel,
    /// After the parasol: a drumstick, then a wide scaly plate on a tall thin stem.
    Parasol,
    /// After the shaggy ink cap: a tall white shaggy bell, black at its rim as it ages.
    InkCap,
    /// After the puffball: a white pear with no cap.
    Puffball,
    /// After the sulphur tuft and *Mycena*: small caps in tufts, their stems from one foot.
    WoodTuft,
}
/// Its outline once open, among which a world's seed leans each kind's (`shapes::outline`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outline {
    Convex,
    Flat,
    Funnel,
    Conical,
    Bell,
    Bun,
}
/// What lies under a cap, and what its top and its stem carry: the paint's own numbers (draw/shaders/fungi.wgsl).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Under {
    Gills = 0,
    Pores = 1,
    Ridges = 2,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Top {
    Plain = 0,
    Warts = 1,
    Scales = 2,
    Lines = 3,
    Shaggy = 4,
    Pimples = 5,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stem {
    Plain = 0,
    Skirt = 1,
    Net = 2,
    DarkFoot = 3,
    Banded = 4,
}
/// Where a kind grows: under trees, by its trees; in open grass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    Woods,
    Meadows,
}

/// A form's ranges (plan 05, its tables; F180 to F186): a grown cap's width, m; its stem's height and its thickness, to its cap's width; the outlines
/// its kinds open into; how deep its cap's boss is, of its half width; how many stand together, and how far they spread, in caps' widths; what is
/// painted on it; the colours its caps come in, and how far each is drawn from (none over a fifth in any part); its stem's, its gills'. Its season: how
/// many stand at each eighth of its year from its spring's equinox; how many all year where there is no winter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ranges {
    pub cap: [f64; 2],
    pub high: [f64; 2],
    pub thick: [f64; 2],
    pub opens: &'static [Outline],
    pub boss: [f64; 2],
    pub many: [f64; 2],
    pub spread: [f64; 2],
    pub under: Under,
    pub tops: &'static [Top],
    pub stem: Stem,
    pub caps: &'static [V3],
    pub foot: V3,
    pub gills: V3,
    pub season: [f64; 8],
    pub steady: f64,
}
/// A table of the seven forms' ranges, in `FORMS`' order: the code's (`RANGES`), or as the Ascended Editor saved them.
pub type Fungi = [Ranges; 7];
/// The seven, by name, as a viewer asks for them.
pub const FORMS: [(&str, Form); 7] = [
    ("agaric", Form::Agaric),
    ("bolete", Form::Bolete),
    ("funnel", Form::Funnel),
    ("parasol", Form::Parasol),
    ("ink cap", Form::InkCap),
    ("puffball", Form::Puffball),
    ("wood tuft", Form::WoodTuft),
];
impl Form {
    pub fn name(self) -> &'static str {
        FORMS[self as usize].0
    }
    pub fn ranges(self) -> &'static Ranges {
        &RANGES[self as usize]
    }
    pub fn homes(self) -> &'static [Home] {
        match self {
            Form::Agaric | Form::Bolete | Form::WoodTuft => &[Home::Woods],
            Form::Funnel => &[Home::Woods, Home::Meadows],
            Form::Parasol | Form::InkCap | Form::Puffball => &[Home::Meadows],
        }
    }
}

const WHITE: V3 = [0.9, 0.87, 0.8];
const CREAM: V3 = [0.86, 0.79, 0.64];
/// The table: the fly agaric's cap 5 to 30 cm (kept to a hand), its stem 0.7 to 1.2 of it high and a tenth thick; the cep's 8 to 30, its stem 0.25 to
/// 0.5 thick; the parasol's to 25, its stem 1.2 to 1.6 high; the sulphur tuft's 2 to 8 in tufts.
pub const RANGES: Fungi = [
    Ranges {
        cap: [0.08, 0.2],
        high: [0.75, 1.2],
        thick: [0.09, 0.14],
        opens: &[Outline::Convex, Outline::Flat],
        boss: [0.0, 0.05],
        many: [3.0, 7.0],
        spread: [1.6, 3.0],
        under: Under::Gills,
        tops: &[Top::Warts],
        stem: Stem::Skirt,
        caps: &[[0.68, 0.09, 0.05], [0.8, 0.33, 0.06], [0.83, 0.6, 0.14], [0.42, 0.27, 0.16], [0.4, 0.22, 0.38]],
        foot: WHITE,
        gills: WHITE,
        season: [0.0, 0.0, 0.05, 0.5, 1.0, 0.8, 0.0, 0.0],
        steady: 0.4,
    },
    Ranges {
        cap: [0.08, 0.25],
        high: [0.75, 1.1],
        thick: [0.25, 0.45],
        opens: &[Outline::Bun, Outline::Convex],
        boss: [0.0, 0.0],
        many: [1.0, 3.0],
        spread: [1.1, 1.8],
        under: Under::Pores,
        tops: &[Top::Plain],
        stem: Stem::Net,
        caps: &[[0.4, 0.22, 0.1], [0.55, 0.32, 0.14], [0.3, 0.16, 0.1], [0.62, 0.42, 0.2], [0.52, 0.14, 0.1]],
        foot: [0.78, 0.68, 0.5],
        gills: [0.8, 0.74, 0.42],
        season: [0.0, 0.0, 0.3, 0.8, 1.0, 0.5, 0.0, 0.0],
        steady: 0.4,
    },
    Ranges {
        cap: [0.03, 0.14],
        high: [0.75, 1.2],
        thick: [0.14, 0.24],
        opens: &[Outline::Funnel],
        boss: [0.0, 0.0],
        many: [4.0, 9.0],
        spread: [2.0, 4.0],
        under: Under::Ridges,
        tops: &[Top::Plain, Top::Lines],
        stem: Stem::Plain,
        caps: &[[0.86, 0.56, 0.1], [0.55, 0.5, 0.45], [0.88, 0.83, 0.7], [0.78, 0.4, 0.16], [0.34, 0.3, 0.3]],
        foot: CREAM,
        gills: CREAM,
        season: [0.0, 0.1, 0.6, 1.0, 1.0, 0.5, 0.0, 0.0],
        steady: 0.5,
    },
    Ranges {
        cap: [0.12, 0.25],
        high: [1.2, 1.6],
        thick: [0.055, 0.08],
        opens: &[Outline::Flat],
        boss: [0.1, 0.18],
        many: [2.0, 5.0],
        spread: [1.5, 2.8],
        under: Under::Gills,
        tops: &[Top::Scales],
        stem: Stem::Banded,
        caps: &[[0.74, 0.62, 0.44], [0.66, 0.5, 0.36], [0.8, 0.74, 0.62], [0.55, 0.42, 0.34]],
        foot: [0.72, 0.6, 0.44],
        gills: WHITE,
        season: [0.0, 0.0, 0.1, 0.6, 1.0, 0.6, 0.0, 0.0],
        steady: 0.35,
    },
    Ranges {
        cap: [0.03, 0.07],
        high: [1.9, 2.5],
        thick: [0.16, 0.24],
        opens: &[Outline::Bell],
        boss: [0.0, 0.1],
        many: [4.0, 9.0],
        spread: [2.5, 4.5],
        under: Under::Gills,
        tops: &[Top::Shaggy],
        stem: Stem::Plain,
        caps: &[[0.88, 0.85, 0.77], [0.76, 0.7, 0.6], [0.72, 0.68, 0.66]],
        foot: WHITE,
        gills: [0.16, 0.13, 0.13],
        season: [0.2, 0.2, 0.0, 0.3, 0.8, 1.0, 0.2, 0.0],
        steady: 0.4,
    },
    Ranges {
        cap: [0.03, 0.09],
        high: [1.0, 1.4],
        thick: [0.45, 0.5],
        opens: &[Outline::Convex],
        boss: [0.0, 0.0],
        many: [4.0, 9.0],
        spread: [2.0, 4.0],
        under: Under::Pores,
        tops: &[Top::Pimples],
        stem: Stem::Plain,
        caps: &[[0.88, 0.86, 0.78], [0.76, 0.68, 0.52], [0.66, 0.56, 0.42]],
        foot: WHITE,
        gills: WHITE,
        season: [0.0, 0.0, 0.4, 0.9, 1.0, 0.8, 0.2, 0.0],
        steady: 0.45,
    },
    Ranges {
        cap: [0.02, 0.07],
        high: [1.5, 2.3],
        thick: [0.07, 0.12],
        opens: &[Outline::Convex, Outline::Conical, Outline::Bell],
        boss: [0.0, 0.12],
        many: [8.0, 14.0],
        spread: [1.1, 1.8],
        under: Under::Gills,
        tops: &[Top::Lines, Top::Plain],
        stem: Stem::DarkFoot,
        caps: &[[0.8, 0.58, 0.16], [0.7, 0.36, 0.12], [0.5, 0.42, 0.34], [0.52, 0.4, 0.5], [0.62, 0.52, 0.36]],
        foot: [0.7, 0.58, 0.36],
        gills: [0.62, 0.6, 0.38],
        season: [0.3, 0.2, 0.2, 0.6, 1.0, 1.0, 0.4, 0.2],
        steady: 0.6,
    },
];

/// Where a world's mushrooms may grow: its woods' place and its open grass's, none where it has none; how much of its woods' trees keep needles.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grounds {
    pub woods: Option<TreePlace>,
    pub needles: f64,
    pub meadows: Option<TreePlace>,
}

/// A kind of a world's mushrooms: its genes; then what its model is (its height, m; how many times smaller it is drawn for a model a metre high; its
/// stands' sizes, least and how much more; its ball for a model a metre high), its year, its colour far off.
#[derive(Clone, Debug, PartialEq)]
pub struct Mushroom {
    pub form: Form,
    pub home: Home,
    pub seed: u32,
    /// A grown one's cap's width, m; its stem's height and thickness, to that; its boss.
    pub cap: f64,
    pub high: f64,
    pub thick: f64,
    pub boss: f64,
    /// The outline it opens into, the next it leans to and by how much; how far it turns up when old.
    pub opens: Outline,
    pub leans: Outline,
    pub by: f64,
    pub turned_up: f64,
    /// How many stand together, how far apart, in caps' widths.
    pub many: u32,
    pub spread: f64,
    pub under: Under,
    pub top: Top,
    pub stem: Stem,
    pub colour: V3,
    pub foot: V3,
    pub gills: V3,
    pub tall: f64,
    pub scale: f64,
    pub sized: [f64; 2],
    pub ball: Ball,
    pub mean: V3,
    pub season: [f64; 8],
    pub steady: f64,
}

/// A world's own mushrooms: one or two for its woods by their trees, one that rots their wood, one for its meadows, as its grounds call for; no two of a
/// form, four at most; none on a world without either.
pub fn mushrooms(seed: u32, grounds: &Grounds, world: &TreeWorld) -> Vec<Mushroom> {
    mushrooms_in(seed, grounds, world, &RANGES)
}
/// The same, its forms' ranges from `table`.
pub fn mushrooms_in(seed: u32, grounds: &Grounds, world: &TreeWorld, table: &Fungi) -> Vec<Mushroom> {
    let mut w = Stream::new(seed, WORLD);
    let draws: [f64; 6] = core::array::from_fn(|_| w.share());
    let mut chosen: Vec<(Form, Home)> = Vec::with_capacity(MOST);
    if let Some(woods) = &grounds.woods {
        // (By their trees: the agaric's birches, pines and spruces, the cep's oaks, beeches and pines, the chanterelle's mossy wet ground: a hot wood's,
        // where neither of the first two lives with its trees, F181.)
        let warm = clamp((woods.mean() - 17.0) / 6.0);
        let wet = clamp((woods.moist() - 0.8) / 1.2);
        let fit = [(0.55 + 0.45 * grounds.needles) * (1.0 - 0.8 * warm), (0.75 - 0.15 * grounds.needles) * (1.0 - 0.6 * warm), 0.35 + 0.35 * wet + 0.3 * warm];
        let forms = [Form::Agaric, Form::Bolete, Form::Funnel];
        let mut by: Vec<usize> = (0..3).collect();
        by.sort_by(|a, b| (fit[*b] * (0.35 + draws[*b])).total_cmp(&(fit[*a] * (0.35 + draws[*a]))));
        chosen.push((forms[by[0]], Home::Woods));
        if draws[3] < 0.7 {
            chosen.push((forms[by[1]], Home::Woods));
        }
        chosen.push((Form::WoodTuft, Home::Woods));
    }
    if grounds.meadows.is_some() {
        let mut forms = vec![Form::Parasol, Form::InkCap, Form::Puffball, Form::Funnel];
        forms.retain(|f| !chosen.iter().any(|c| c.0 == *f));
        chosen.push((forms[((draws[4] * forms.len() as f64) as usize).min(forms.len() - 1)], Home::Meadows));
        // (A world of meadows alone has two.)
        if grounds.woods.is_none() && draws[5] < 0.6 {
            forms.retain(|f| *f != chosen[0].0);
            chosen.push((forms[((draws[3] * forms.len() as f64) as usize).min(forms.len() - 1)], Home::Meadows));
        }
    }
    chosen.sort_unstable_by_key(|c| c.0 as usize);
    let own = seed_in(seed, NTH);
    chosen
        .into_iter()
        .filter_map(|(form, home)| {
            let place = if home == Home::Woods { grounds.woods } else { grounds.meadows }?;
            Some(Mushroom::drawn((form, home), seed_in(own, form as u32), &place, world, &table[form as usize]))
        })
        .collect()
}

impl Mushroom {
    /// A kind of a form asked for by name, whatever the place (the Nature Viewer's): drawn as a world's kind of it is, its seed its own.
    pub fn of(form: Form, seed: u32, place: &TreePlace, world: &TreeWorld) -> Mushroom {
        Mushroom::of_in(form, seed, place, world, form.ranges())
    }
    /// The same, its form's ranges `ranges`.
    pub fn of_in(form: Form, seed: u32, place: &TreePlace, world: &TreeWorld, ranges: &Ranges) -> Mushroom {
        Mushroom::drawn((form, form.homes()[0]), seed, place, world, ranges)
    }

    fn drawn((form, home): (Form, Home), seed: u32, place: &TreePlace, w: &TreeWorld, f: &Ranges) -> Mushroom {
        let (mut s, mut sh, mut c, mut m) = (Stream::new(seed, SIZES), Stream::new(seed, SHAPE), Stream::new(seed, COLOURS), Stream::new(seed, MODEL));
        // (As big as its ground is wet, F181: caps stop growing in dry air; drawn evenly in its logarithm, small ones as common as big. Its stem a
        // little stouter and shorter under a strong pull, within its form's own proportions.)
        let wet = clamp(place.moist() / 1.5);
        let at = clamp(lerp(0.1, 0.9, wet) + 0.45 * (s.share() - 0.5) * 2.0);
        let cap = exp(lerp(log(f.cap[0]), log(f.cap[1]), at)).min(HAND);
        let pull = within(sqrt(w.gravity.max(0.01)), 0.7, 1.4);
        let high = within(s.between(f.high[0], f.high[1]) / pull, f.high[0], f.high[1]);
        let thick = within(s.between(f.thick[0], f.thick[1]) * pull, f.thick[0], f.thick[1]);
        let one = |k: f64, of: &'static [Outline]| of[((k * of.len() as f64) as usize).min(of.len() - 1)];
        let opens = one(sh.share(), f.opens);
        let leans = one(sh.share(), f.opens);
        let by = 0.6 * sh.share();
        let boss = sh.between(f.boss[0], f.boss[1]);
        let turned_up = sh.share();
        let top = f.tops[((sh.share() * f.tops.len() as f64) as usize).min(f.tops.len() - 1)];
        // (One of its form's colours, leaned to another by up to a third, then a little lighter or darker: no two worlds' the same.)
        let pick = |k: f64| f.caps[((k * f.caps.len() as f64) as usize).min(f.caps.len() - 1)];
        let (a, b, t, light) = (pick(c.share()), pick(c.share()), 0.33 * c.share(), c.between(0.88, 1.12));
        let colour: V3 = core::array::from_fn(|k| within(lerp(a[k], b[k], t) * light, 0.03, 0.92));
        let tint = 0.12 * c.share();
        let foot: V3 = core::array::from_fn(|k| lerp(f.foot[k], colour[k], tint));
        // (A funnel's ridges are its cap's own flesh.)
        let own = if form == Form::Funnel { 0.55 } else { tint };
        let gills: V3 = core::array::from_fn(|k| lerp(f.gills[k], colour[k], own));
        let many = round(m.between(f.many[0], f.many[1])) as u32;
        let spread = m.between(f.spread[0], f.spread[1]);
        let mut k = Mushroom {
            form,
            home,
            seed,
            cap,
            high,
            thick,
            boss,
            opens,
            leans,
            by,
            turned_up,
            many,
            spread,
            under: f.under,
            top,
            stem: f.stem,
            colour,
            foot,
            gills,
            tall: 0.0,
            scale: 1.0,
            sized: [0.0; 2],
            ball: Ball { centre: [0.0; 3], radius: 0.0 },
            mean: [0.0; 3],
            season: f.season,
            steady: f.steady,
        };
        k.measure(&k.made());
        k
    }
    /// Its height from its model, its scale, its stands' sizes (from two thirds of it up to it, so that none is over a hand), its ball, its colour.
    fn measure(&mut self, p: &Plant) {
        self.tall = p.full.chunks_exact(STRIDE).fold(0f64, |t, c| t.max(f64::from(c[1])));
        self.scale = 1.0 / self.tall;
        self.sized = [0.66 * self.tall, 0.34 * self.tall];
        self.ball = super::cacti::ball_from(&[&p.full], self.scale);
        self.mean = mean_leaf(&p.full);
    }

    /// Its name among the things.
    pub fn name(&self) -> &'static str {
        self.form.name()
    }
    /// Its model, in full and at its middle level, as a plant of the flora's is.
    pub fn made(&self) -> Plant {
        plant_of(|l| together(self, l))
    }
    /// How many of them stand at `phase` of their year (0 its spring's equinox), 0 to 1, in a land with winters: none before its rains nor after its
    /// frosts, the most in its autumn.
    pub fn standing(&self, phase: f64) -> f64 {
        let p = (((phase % 1.0) + 1.0) % 1.0) * 8.0;
        let k = p.floor() as usize % 8;
        lerp(self.season[k], self.season[(k + 1) % 8], p - p.floor())
    }
    /// Its look: the same whenever it stands.
    pub fn look(&self) -> LookNow {
        look_now(&[self.picture_look(); 4], 0.0)
    }
    /// The look its pictures are painted in.
    pub fn picture_look(&self) -> Look {
        Look { tone: [[1.0; 3]; 2], leaves: 1.0, bloom: None, fruit: None, on_buds: false }
    }
}
