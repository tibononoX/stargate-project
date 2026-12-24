//! The forms a world's kinds of grass take and their genes drawn (docs/plant-maker-plan/02-grasses.md, "Genes"; "Covers ... Forms their kinds may
//! take"): a niche's form by its places, then each gene by the kind's own seed within the form's ranges and what its places allow.
use ::forms::grass::genes::{Family, Family as F, Grass, Habit, Habit as H, Head, Head as D, RANGES as GENES, Section, Section as S, TALLEST};
use ::forms::pigment::{Colours, green_of};
use ::forms::place::TreeWorld;
use ::forms::year::Habit as Year;
use base::stream::Stream;
use base::sums::{cbrt, sqrt};

use super::{COLDEST, Group, Lines, Niche, RINGS, TALL_BUNCH, TALL_RAIN, WET_FROM};
use crate::saved::Row;

/// The plant maker's salts for a kind's form, sizes, blades, heads and colours, with its own seed (docs/plant-maker-plan/01, "Seeds already drawn").
const FORM: u32 = 6001;
const SIZES: u32 = 6002;
const BLADES: u32 = 6003;
const HEADS: u32 = 6004;
const TONES: u32 = 6005;
/// Its green's own draws: its hue, its lightness, its guise (the trees' `Colours::of`).
const COLOURS: u32 = 6006;

/// A form a niche's kind takes: its family; its habits and its sections, one each by the seed; its blades' usual height, m (before rain and gravity),
/// how thick it grows, how many of a tuft's six blades show, how much its bunches hold of their ground, how wide; its heads' share, their forms,
/// awns; its dead; how stiff its blades stand (a meadow's 1); how wet past its dry edge its places are as a rule (0: watered by its ground, not
/// by the rain).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Form {
    pub family: Family,
    pub habits: &'static [Habit],
    pub sections: &'static [Section],
    pub tall: [f64; 2],
    pub thick: [f64; 2],
    pub shown: [f64; 2],
    pub clumps: [f64; 2],
    pub wide: [f64; 2],
    pub heads: [f64; 2],
    pub forms: &'static [Head],
    pub awns: [f64; 2],
    pub dead: [f64; 2],
    pub stiff: f64,
    pub wets: f64,
}
/// The forms (02-grasses.md, "Covers ... Forms their kinds may take"; flora/02, "The grass, place by place"): a hay meadow, a grazed sod, alpine turf,
/// mats of grass and of sedge, tall bunches, a tallgrass prairie, wild grain, the shade's, the steppe's bunches, warm short mats, a dry savanna's
/// bunches, cold sedges, fine bunches, cushions, a wet meadow's soft sod, its sedges, its rushes, a salt sod; giants. Each as tall as such grass grows
/// on the Earth, its blades' usual height (a blade drawn 0.65 to 1.35 times it, a seed stem 1.4 times that): a hay meadow's 0.5 to 1 m in flower,
/// a tallgrass prairie's and a wet savanna's to 2.5 m, elephant grass's and pampas's 3 to 4 m (the owner, 2026-12-22: "where's the tall grass? Long
/// spikes like wheat on earth etc?", "make grass as tall as it could get in real life, and depending on the conditions of the planet").
const HAY: Form = Form {
    family: F::Grass,
    habits: &[H::Sod, H::Sod, H::Bunch],
    sections: &[S::Flat, S::Flat, S::Keeled],
    tall: [0.25, 0.55],
    thick: [0.8, 1.25],
    shown: [5.0, 6.0],
    clumps: [0.15, 0.35],
    wide: [0.8, 1.3],
    heads: [0.06, 0.2],
    forms: &[D::OpenPanicle, D::TightPanicle, D::Spike],
    awns: [0.0, 0.3],
    dead: [0.0, 0.05],
    stiff: 1.0,
    wets: 2.0,
};
const GRAZED_SOD: Form = Form { habits: &[H::Sod], tall: [0.07, 0.14], thick: [1.1, 1.5], wide: [0.6, 1.0], heads: [0.02, 0.05], awns: [0.0, 0.1], stiff: 1.1, ..HAY };
const TURF: Form = Form {
    habits: &[H::Sod, H::Bunch],
    sections: &[S::Keeled, S::Rolled, S::Flat],
    tall: [0.065, 0.13],
    thick: [1.2, 1.5],
    clumps: [0.08, 0.2],
    wide: [0.45, 0.8],
    heads: [0.03, 0.07],
    forms: &[D::TightPanicle, D::Spike, D::OpenPanicle],
    awns: [0.0, 0.2],
    dead: [0.0, 0.08],
    ..HAY
};
const MAT: Form = Form { habits: &[H::Mat], tall: [0.02, 0.06], wide: [0.4, 0.7], heads: [0.02, 0.05], dead: [0.05, 0.15], wets: 3.0, ..TURF };
const SEDGE_MAT: Form = Form { family: F::Sedge, sections: &[S::ThreeEdged], forms: &[D::SedgeSpike], awns: [0.0, 0.0], stiff: 1.1, ..MAT };
const TALL: Form = Form {
    habits: &[H::Bunch],
    tall: [0.5, 1.1],
    thick: [0.75, 1.0],
    shown: [4.0, 6.0],
    clumps: [0.06, 0.2],
    wide: [1.35, 2.0],
    heads: [0.1, 0.25],
    forms: &[D::OpenPanicle, D::Spike, D::Plume],
    awns: [0.1, 0.8],
    dead: [0.04, 0.12],
    wets: 1.6,
    ..HAY
};
/// A tallgrass prairie's, where it is warm and wet enough: big bluestem's turkey feet, plumes, open panicles, to the chest.
const TALLGRASS: Form = Form {
    habits: &[H::Sod, H::Bunch],
    sections: &[S::Flat, S::Keeled],
    tall: [0.6, 1.2],
    thick: [0.8, 1.1],
    shown: [4.0, 6.0],
    clumps: [0.1, 0.3],
    wide: [1.2, 1.8],
    heads: [0.12, 0.3],
    forms: &[D::Fingers, D::Plume, D::OpenPanicle],
    awns: [0.0, 0.3],
    dead: [0.04, 0.1],
    wets: 1.6,
    ..HAY
};
/// Wild grain: wheat's, barley's and rye's wild kin where summers are dry, a sward gone to seed, most of its stems long dense spikes, long-awned,
/// curing gold.
const WILD_GRAIN: Form = Form {
    habits: &[H::Sod],
    sections: &[S::Flat],
    tall: [0.35, 0.7],
    thick: [0.6, 1.0],
    shown: [4.0, 6.0],
    clumps: [0.05, 0.12],
    wide: [0.9, 1.4],
    heads: [0.35, 0.6],
    forms: &[D::Spike],
    awns: [0.6, 1.0],
    dead: [0.1, 0.2],
    stiff: 1.1,
    wets: 0.8,
    ..HAY
};
const SHADE: Form = Form {
    habits: &[H::Bunch],
    sections: &[S::Flat],
    tall: [0.16, 0.3],
    thick: [0.2, 0.4],
    shown: [3.0, 4.0],
    clumps: [0.35, 0.6],
    wide: [0.7, 1.2],
    heads: [0.0, 0.0],
    forms: &[D::None],
    awns: [0.0, 0.0],
    dead: [0.0, 0.02],
    stiff: 0.55,
    wets: 0.0,
    ..HAY
};
const STEPPE: Form = Form {
    family: F::Grass,
    habits: &[H::Bunch],
    sections: &[S::Rolled, S::Rolled, S::Keeled],
    tall: [0.25, 0.5],
    thick: [0.4, 0.7],
    shown: [4.0, 6.0],
    clumps: [RINGS, 0.9],
    wide: [0.75, 1.2],
    heads: [0.08, 0.18],
    forms: &[D::TightPanicle, D::Spike, D::OpenPanicle],
    awns: [0.3, 1.0],
    dead: [0.08, 0.18],
    stiff: 0.85,
    wets: 0.8,
};
const WARM_MAT: Form = Form {
    habits: &[H::Mat, H::Sod],
    sections: &[S::Flat, S::Keeled],
    tall: [0.04, 0.12],
    thick: [0.8, 1.2],
    clumps: [0.0, 0.12],
    wide: [0.5, 0.8],
    heads: [0.04, 0.1],
    forms: &[D::OneSided, D::Fingers],
    awns: [0.0, 0.2],
    dead: [0.05, 0.15],
    stiff: 1.1,
    ..STEPPE
};
const DRY_SAVANNA: Form = Form {
    sections: &[S::Keeled, S::Flat, S::Rolled],
    tall: [0.2, 0.45],
    thick: [0.5, 0.8],
    clumps: [0.3, 0.6],
    wide: [0.9, 1.5],
    heads: [0.08, 0.15],
    stiff: 1.0,
    wets: 1.0,
    ..STEPPE
};
const COLD_SEDGE: Form = Form {
    family: F::Sedge,
    habits: &[H::Bunch, H::Bunch, H::Sod],
    sections: &[S::ThreeEdged],
    tall: [0.09, 0.17],
    thick: [0.45, 0.85],
    shown: [4.0, 6.0],
    clumps: [0.25, 0.55],
    wide: [0.5, 0.9],
    heads: [0.02, 0.06],
    forms: &[D::SedgeSpike],
    awns: [0.0, 0.0],
    dead: [0.12, 0.2],
    stiff: 1.1,
    wets: 3.0,
};
const FINE: Form = Form {
    family: F::Grass,
    habits: &[H::Bunch],
    sections: &[S::Rolled, S::Keeled],
    tall: [0.09, 0.22],
    thick: [0.45, 0.8],
    clumps: [0.3, 0.55],
    wide: [0.5, 0.85],
    heads: [0.02, 0.06],
    forms: &[D::TightPanicle, D::OpenPanicle, D::Spike],
    awns: [0.0, 0.4],
    stiff: 1.0,
    ..COLD_SEDGE
};
const CUSHION: Form = Form {
    family: F::Rush,
    habits: &[H::Cushion],
    sections: &[S::Round],
    tall: [0.02, 0.07],
    thick: [1.1, 1.5],
    clumps: [0.5, 0.8],
    wide: [0.4, 0.6],
    heads: [0.02, 0.05],
    forms: &[D::RushCluster],
    dead: [0.05, 0.15],
    stiff: 2.5,
    ..COLD_SEDGE
};
const SOFT_SOD: Form = Form {
    habits: &[H::Sod],
    sections: &[S::Flat],
    tall: [0.3, 0.6],
    thick: [0.9, 1.3],
    wide: [1.0, 1.6],
    heads: [0.03, 0.08],
    forms: &[D::OpenPanicle, D::TightPanicle],
    awns: [0.0, 0.2],
    dead: [0.02, 0.06],
    stiff: 0.9,
    wets: 0.0,
    ..HAY
};
const WET_SEDGE: Form = Form {
    tall: [0.35, 0.8],
    thick: [0.8, 1.2],
    clumps: [0.15, 0.4],
    wide: [0.95, 1.5],
    heads: [0.02, 0.05],
    dead: [0.03, 0.1],
    stiff: 1.3,
    wets: 0.0,
    ..COLD_SEDGE
};
const RUSH: Form = Form {
    family: F::Rush,
    habits: &[H::Bunch],
    sections: &[S::Round],
    clumps: [0.3, 0.6],
    thick: [0.6, 1.0],
    wide: [0.4, 0.65],
    tall: [0.4, 0.9],
    forms: &[D::RushCluster],
    stiff: 2.5,
    ..WET_SEDGE
};
/// Giants, where it is hot and wet the year round: elephant grass's and pampas's tussocks, a warm marsh's reeds, their blades long and arching,
/// their plumes and panicles over one's head.
const GIANT: Form = Form {
    family: F::Grass,
    habits: &[H::Bunch],
    sections: &[S::Flat, S::Keeled],
    tall: [1.2, 2.0],
    thick: [0.5, 0.9],
    shown: [4.0, 6.0],
    clumps: [0.3, 0.6],
    wide: [1.6, 2.0],
    heads: [0.08, 0.2],
    forms: &[D::Plume, D::OpenPanicle],
    awns: [0.0, 0.1],
    dead: [0.05, 0.15],
    stiff: 1.3,
    wets: 2.5,
};
const SALT: Form = Form {
    habits: &[H::Sod],
    sections: &[S::Keeled, S::Flat],
    tall: [0.26, 0.42],
    thick: [1.1, 1.5],
    clumps: [0.0, 0.1],
    wide: [0.8, 1.3],
    heads: [0.04, 0.08],
    forms: &[D::OneSided],
    awns: [0.0, 0.0],
    dead: [0.03, 0.08],
    stiff: 2.3,
    wets: 0.0,
    ..HAY
};
/// The forms in one table, each by its name (the Ascended Editor's Grass tab saves one by it: `rust/saved/grass/<name>.json`): what a world's
/// kinds are made from, the code's unless a saved form lies over one (`world::saved`, `Facts::saved`).
pub type Forms = [Form; 20];
pub const NAMES: [&str; 20] = [
    "hay meadow",
    "grazed sod",
    "alpine turf",
    "grass mat",
    "sedge mat",
    "tall bunches",
    "tallgrass prairie",
    "wild grain",
    "the shade's",
    "steppe bunches",
    "warm mat",
    "dry savanna bunches",
    "cold sedges",
    "fine bunches",
    "cushions",
    "soft sod",
    "wet sedges",
    "rushes",
    "giants",
    "salt sod",
];
pub const FORMS: Forms =
    [HAY, GRAZED_SOD, TURF, MAT, SEDGE_MAT, TALL, TALLGRASS, WILD_GRAIN, SHADE, STEPPE, WARM_MAT, DRY_SAVANNA, COLD_SEDGE, FINE, CUSHION, SOFT_SOD, WET_SEDGE, RUSH, GIANT, SALT];
/// Each form's place in `FORMS`, by which `form_of` names it.
mod at {
    pub const HAY: usize = 0;
    pub const GRAZED_SOD: usize = 1;
    pub const TURF: usize = 2;
    pub const MAT: usize = 3;
    pub const SEDGE_MAT: usize = 4;
    pub const TALL: usize = 5;
    pub const TALLGRASS: usize = 6;
    pub const WILD_GRAIN: usize = 7;
    pub const SHADE: usize = 8;
    pub const STEPPE: usize = 9;
    pub const WARM_MAT: usize = 10;
    pub const DRY_SAVANNA: usize = 11;
    pub const COLD_SEDGE: usize = 12;
    pub const FINE: usize = 13;
    pub const CUSHION: usize = 14;
    pub const SOFT_SOD: usize = 15;
    pub const WET_SEDGE: usize = 16;
    pub const RUSH: usize = 17;
    pub const GIANT: usize = 18;
    pub const SALT: usize = 19;
}

impl Form {
    /// Its numbers by name, as they are saved: each range two numbers, lowest and highest; `stiff` and `wets` one. Its family, habits, sections
    /// and heads' forms are its own, never saved.
    pub const NUMBERS: [&str; 10] = ["tall", "thick", "shown", "clumps", "wide", "heads", "awns", "dead", "stiff", "wets"];
    pub fn values(&self) -> [Vec<f64>; 10] {
        let two = |v: [f64; 2]| v.to_vec();
        [two(self.tall), two(self.thick), two(self.shown), two(self.clumps), two(self.wide), two(self.heads), two(self.awns), two(self.dead), vec![self.stiff], vec![self.wets]]
    }
    /// The same with one of its numbers told by name; none where the name is not one of its, or the numbers are not as many as it has, not
    /// finite, or a range's lowest over its highest.
    pub fn with(&self, name: &str, v: &[f64]) -> Option<Form> {
        let mut f = *self;
        if !v.iter().all(|x| x.is_finite()) {
            return None;
        }
        let two = |to: &mut [f64; 2]| (v.len() == 2 && v[0] <= v[1]).then(|| *to = [v[0], v[1]]);
        let one = |to: &mut f64| (v.len() == 1).then(|| *to = v[0]);
        match name {
            "tall" => two(&mut f.tall),
            "thick" => two(&mut f.thick),
            "shown" => two(&mut f.shown),
            "clumps" => two(&mut f.clumps),
            "wide" => two(&mut f.wide),
            "heads" => two(&mut f.heads),
            "awns" => two(&mut f.awns),
            "dead" => two(&mut f.dead),
            "stiff" => one(&mut f.stiff),
            "wets" => one(&mut f.wets),
            _ => None,
        }?;
        Some(f)
    }
}

/// A blade longer than this, m, leans no more than one this long: the longer, the stiffer (a blade's lean is already by its height).
const LEANS_TO: f64 = 0.6;
/// Giant grass where the year's mean is over so many °C and the rain over so many m a year (~: elephant grass's tropics).
const GIANT_WARM: f64 = 20.0;
const GIANT_RAIN: f64 = 1.2;
/// The warm path's heads, a grass's: fingers, one-sided spikes, open panicles, spikes.
const C4_HEADS: &[Head] = &[D::Fingers, D::OneSided, D::OpenPanicle, D::Spike];

/// The form a kind drawn for niche `n` from `seed` took (`drawn`'s first draw), its place in `FORMS`: which form the Ascended Editor's Grass tab
/// shows it under (`WorldGrass::form_of_kind`).
pub fn form_drawn(n: &Niche, lines: &Lines, seed: u32) -> usize {
    form_of(n, lines, Stream::new(seed, FORM).share())
}
/// Each number of a form as the Ascended Editor's bars try it and its Saved writes it (docs/ascended-editor-plan/03-tabs.md §3, §4), in the order of
/// `Form::NUMBERS`: its bar's ends the genes' own ranges (what a kind's genes are held to when drawn), a stiffness's and a wetness's those the
/// forms span with room; the families, habits, sections and heads stay the code's.
pub const ROWS: [Row; 10] = [
    Row::range("tall", "Height", "Its blades' usual height, before rain and gravity: each blade drawn 0.65 to 1.35 times it", [0.01, TALLEST], 0.005, "m"),
    Row::range("thick", "Thickness", "How thick its tufts grow, 1 a meadow's", GENES.thick, 0.01, ""),
    Row::range("shown", "Blades shown", "How many of a tuft's six blades show", GENES.shown, 0.1, "of six"),
    Row::range("clumps", "Clumping", "How much of their ground its bunches hold: 0 an even sward", GENES.clumps, 0.01, ""),
    Row::range("wide", "Width", "How wide its blades are, 1 a meadow's", GENES.wide, 0.01, ""),
    Row::range("heads", "Seed heads", "The share of its tufts in flower", GENES.heads, 0.01, ""),
    Row::range("awns", "Awns", "How long its heads' bristles are, 1 the longest", GENES.awns, 0.01, ""),
    Row::range("dead", "Dead", "The share of its blades dead, before a dry place adds to it", GENES.dead, 0.005, ""),
    Row::one("stiff", "Stiffness", "How stiff its blades stand, 1 a meadow's: the stiffer, the less they lean", [0.3, 3.0], 0.05, ""),
    Row::one("wets", "Wet places", "How wet past its dry edge its places are as a rule, its blades taller the wetter (0: watered by its ground)", [0.0, 4.0], 0.1, ""),
];
/// The form a niche's kind takes, its place in `FORMS`, by its places first, then by `share`, its seed's draw.
fn form_of(n: &Niche, lines: &Lines, share: f64) -> usize {
    let p = &n.place;
    let (wet, coldest) = (p.wets > WET_FROM, p.summer < lines.cold - COLDEST);
    // (Giants only where it is hot the year round and wet: elephant grass's tropics, a warm marsh.)
    let giant = n.c4 && p.mean > GIANT_WARM && (p.rain > GIANT_RAIN || (n.group == Group::Wet && p.rain > TALL_RAIN));
    match n.group {
        _ if n.shade => at::SHADE,
        Group::Meadow | Group::Wood if n.cold => {
            if coldest { at::MAT } else { at::TURF }
        }
        Group::Meadow => {
            if share < 0.6 * lines.grazed {
                at::GRAZED_SOD
            } else if n.c4 && p.rain > TALL_RAIN && share > 0.55 {
                at::TALLGRASS
            } else if !n.c4 && share > 0.85 {
                at::WILD_GRAIN
            } else {
                at::HAY
            }
        }
        Group::Wood => {
            if giant && share < 0.3 {
                at::GIANT
            } else if p.rain > TALL_RAIN && (n.c4 || share < 0.35) {
                at::TALL
            } else {
                at::HAY
            }
        }
        Group::Dry if n.cold => at::FINE,
        Group::Dry => {
            if n.c4 && share < 0.5 {
                at::WARM_MAT
            } else if !n.c4 && share > 0.6 {
                at::WILD_GRAIN
            } else {
                at::STEPPE
            }
        }
        Group::Savanna => {
            if giant && share > 0.5 {
                at::GIANT
            } else if p.rain > TALL_RAIN {
                at::TALL
            } else {
                at::DRY_SAVANNA
            }
        }
        Group::Cold | Group::Wet if coldest => {
            if wet && share < 0.25 {
                at::CUSHION
            } else if share < 0.7 {
                at::SEDGE_MAT
            } else {
                at::MAT
            }
        }
        Group::Cold => {
            if wet { at::COLD_SEDGE } else { at::FINE }
        }
        Group::Wet if n.cold => at::COLD_SEDGE,
        Group::Wet if giant && share > 0.85 => at::GIANT,
        Group::Wet => [at::SOFT_SOD, at::WET_SEDGE, at::RUSH][usize::from(share > 0.5) + usize::from(share > 0.8)],
        Group::Salt => at::SALT,
    }
}
fn draw(random: &mut Stream, [lo, hi]: [f64; 2]) -> f64 {
    random.between(lo, hi)
}
fn one_of<T: Copy>(random: &mut Stream, of: &[T], or: T) -> T {
    random.pick(of).copied().unwrap_or(or)
}
/// A kind for a niche, of its own seed: its form by its places, then its sizes, its blades, its heads, its colours, each drawn within its form's
/// ranges and what its places allow; its height by the rain and as g^(-1/3), under the thigh.
pub(super) fn drawn(n: &Niche, (lines, world, forms): (&Lines, &TreeWorld, &Forms), seed: u32) -> Grass {
    let (p, free, gravity) = (&n.place, n.dry_or_cold(), world.gravity);
    let mut pick = Stream::new(seed, FORM);
    let form = &forms[form_of(n, lines, pick.share())];
    let habit = one_of(&mut pick, form.habits, Habit::Sod);
    let section = one_of(&mut pick, form.sections, Section::Flat);
    let section = if section == Section::Rolled && !free { Section::Keeled } else { section };
    // (The warm path's heads, but where its form has warm heads of its own: a prairie's turkey feet, a giant's plumes.)
    let own = form.forms.iter().any(|h| matches!(h, D::Fingers | D::OneSided | D::Plume));
    let forms = if form.family == Family::Grass && n.c4 && !matches!(n.group, Group::Salt) && !n.shade && !own { C4_HEADS } else { form.forms };
    let head = one_of(&mut pick, forms, Head::None);
    let mut size = Stream::new(seed, SIZES);
    let rain = if form.wets > 0.0 { sqrt(p.wets / form.wets).clamp(0.7, 1.3) } else { 1.0 };
    let wanted = draw(&mut size, form.tall) * rain;
    let [lo, hi] = GENES.tall[habit as usize];
    let mut tall = (wanted / cbrt(gravity.clamp(0.2, 3.0))).clamp(lo, hi.min(TALLEST));
    if habit == Habit::Bunch && p.rain <= TALL_RAIN {
        tall = tall.min(TALL_BUNCH);
    }
    let thick = (draw(&mut size, form.thick) * (0.8 + 0.2 * rain)).clamp(GENES.thick[0], GENES.thick[1]);
    let [few, many] = form.shown;
    let shown = (few + (many - few + 1.0) * size.share()).floor().min(many);
    let clumps = draw(&mut size, if habit == Habit::Bunch || habit == Habit::Cushion { form.clumps } else { [0.0, form.clumps[1].min(0.12)] });
    let clumps = if free { clumps } else { clumps.min(RINGS - 0.06) };
    let wide = draw(&mut size, form.wide);
    let mut blade = Stream::new(seed, BLADES);
    let taper = draw(&mut blade, [[0.15, 0.3], [0.4, 0.5], [0.15, 0.25]][form.family as usize]);
    let twist = draw(&mut blade, [[0.1, 0.5], [0.05, 0.3], [0.0, 0.15], [0.05, 0.25], [0.0, 0.05]][section as usize]);
    let lean = (sqrt(wanted.min(LEANS_TO) / 0.32) / form.stiff * blade.between(0.9, 1.15)).clamp(GENES.lean[0], GENES.lean[1]);
    let dry = ((WET_FROM - p.wets) / 1.0).clamp(0.0, 1.0) * (0.6 + 0.4 * (1.0 - p.driest.clamp(0.0, 1.0)));
    let rolls = (dry * blade.between(0.6, 1.0)).min(if free { 1.0 } else { 0.4 });
    let mut heads = Stream::new(seed, HEADS);
    let share = draw(&mut heads, form.heads) * (1.0 - 0.5 * lines.grazed);
    let awns = draw(&mut heads, form.awns);
    let dead = (draw(&mut heads, form.dead) + 0.05 * dry).min(GENES.dead[1]);
    let [straw, head_tone] = tones(form.family, n, seed);
    let green = green_in(form.family, n, world, seed);
    // (Its tint is its green over its home cover's grass, known once every kind is: `tinted`.)
    let tint = [1.0; 3];
    Grass { seed, family: form.family, habit, c4: n.c4, shade: n.shade, tall, thick, shown, clumps, wide, section, rolls, taper, twist, lean, heads: share, head, awns, dead, tint, green, straw, head_tone }
}

/// How much straw is in its green under the Sun, by its group (`forms::pigment::green_of`): a shaded wood's, wet, a meadow's, cold, a savanna's,
/// salt, dry; a sedge's or a rush's a little darker.
fn straw_in(n: &Niche, family: Family) -> f64 {
    let s = match n.group {
        _ if n.shade => 0.04,
        Group::Wet => 0.08,
        Group::Meadow | Group::Wood => 0.12,
        Group::Cold => 0.16,
        Group::Savanna => 0.22,
        Group::Salt => 0.26,
        Group::Dry => 0.32,
    };
    if family == Family::Grass { s } else { 0f64.max(s - 0.04) }
}
/// Its own green under its star, in its summer, as a tree's leaves are made (docs/plant-maker-plan/14-colours.md): its world's pigment, its own hue
/// and lightness in it, its guise by its places (the trees' `Colours::of`), from two tones under the Sun by its group.
fn green_in(family: Family, n: &Niche, world: &TreeWorld, seed: u32) -> [f64; 3] {
    let (p, s) = (&n.place, straw_in(n, family));
    let place = crate::numbers::trees::place_of(p.mean, p.summer - p.mean, p.rain, p.term, p.driest * p.rain, if n.shade { 0.2 } else { 1.0 });
    let year = match n.group {
        Group::Dry | Group::Savanna => Year::Dry,
        _ if n.cold || n.group == Group::Cold => Year::Cold,
        _ => Year::Keeps,
    };
    let c = Colours::of([green_of(s), green_of(s + 0.12)], world, &place, year, &mut Stream::new(seed, COLOURS));
    c.cols[0].map(|v| v.clamp(0.0, 1.0))
}
/// Straw, cured: the warm path's copper, orange, bronze, tan; the cool's straw, light gold, silver-buff; a sedge's orange-brown; a rush's brown
/// (flora/03, 13, 17).
const C4_STRAW: &[[f64; 3]] = &[[0.66, 0.44, 0.27], [0.72, 0.5, 0.3], [0.6, 0.46, 0.3], [0.7, 0.58, 0.42]];
const C3_STRAW: &[[f64; 3]] = &[[0.78, 0.7, 0.48], [0.82, 0.72, 0.45], [0.76, 0.73, 0.62]];
const SEDGE_STRAW: &[[f64; 3]] = &[[0.64, 0.47, 0.3], [0.58, 0.48, 0.34]];
const RUSH_STRAW: &[[f64; 3]] = &[[0.56, 0.46, 0.3]];
/// Heads: the warm path's red, purple, copper, silver; the cool's silver, gold, buff, purple; a sedge's brown to black; a rush's brown.
/// Its kinds are told apart by them; shown, a silver is duller (`dried`).
const C4_TONES: &[[f64; 3]] = &[[0.58, 0.3, 0.24], [0.46, 0.32, 0.46], [0.66, 0.42, 0.26], [0.8, 0.79, 0.74]];
const C3_TONES: &[[f64; 3]] = &[[0.8, 0.8, 0.74], [0.82, 0.7, 0.42], [0.76, 0.66, 0.5], [0.5, 0.38, 0.5]];
const SEDGE_TONES: &[[f64; 3]] = &[[0.2, 0.16, 0.12], [0.3, 0.23, 0.16], [0.36, 0.27, 0.18]];
const RUSH_TONES: &[[f64; 3]] = &[[0.45, 0.32, 0.18], [0.4, 0.3, 0.2]];
/// Its straw and its heads' colour (by its family and path), each a little its own: what dies or dries is its own, not its star's.
fn tones(family: Family, n: &Niche, seed: u32) -> [[f64; 3]; 2] {
    let mut random = Stream::new(seed, TONES);
    let (straws, heads) = match family {
        Family::Sedge => (SEDGE_STRAW, SEDGE_TONES),
        Family::Rush => (RUSH_STRAW, RUSH_TONES),
        Family::Grass if n.c4 => (C4_STRAW, C4_TONES),
        Family::Grass => (C3_STRAW, C3_TONES),
    };
    let [straw, head] = [straws, heads].map(|of| one_of(&mut random, of, of[0]));
    [straw, head].map(|c| c.map(|v| (v + random.between(-0.03, 0.03)).clamp(0.0, 1.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each form's place in the table is the one `form_of` names it by, and each has a name of its own.
    #[test]
    fn each_form_is_where_it_is_named() {
        let named = [
            (at::HAY, HAY),
            (at::GRAZED_SOD, GRAZED_SOD),
            (at::TURF, TURF),
            (at::MAT, MAT),
            (at::SEDGE_MAT, SEDGE_MAT),
            (at::TALL, TALL),
            (at::TALLGRASS, TALLGRASS),
            (at::WILD_GRAIN, WILD_GRAIN),
            (at::SHADE, SHADE),
            (at::STEPPE, STEPPE),
            (at::WARM_MAT, WARM_MAT),
            (at::DRY_SAVANNA, DRY_SAVANNA),
            (at::COLD_SEDGE, COLD_SEDGE),
            (at::FINE, FINE),
            (at::CUSHION, CUSHION),
            (at::SOFT_SOD, SOFT_SOD),
            (at::WET_SEDGE, WET_SEDGE),
            (at::RUSH, RUSH),
            (at::GIANT, GIANT),
            (at::SALT, SALT),
        ];
        assert!(named.iter().enumerate().all(|(k, (at, f))| *at == k && FORMS[k] == *f));
        assert!(NAMES.iter().enumerate().all(|(k, n)| NAMES[..k].iter().all(|m| m != n)), "a name each");
        // (Its numbers read and told back the same.)
        for f in FORMS {
            let back = Form::NUMBERS.iter().zip(f.values()).try_fold(f, |g, (name, v)| g.with(name, &v));
            assert_eq!(back, Some(f));
        }
    }
}
