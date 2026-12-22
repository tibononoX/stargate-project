//! The forms a world's kinds of grass take and their genes drawn (docs/plant-maker-plan/02-grasses.md, "Genes"; "Covers ... Forms their kinds may
//! take"): a niche's form by its places, then each gene by the kind's own seed within the form's ranges and what its places allow.
use ::forms::grass::genes::{Family, Family as F, Grass, Habit, Habit as H, Head, Head as D, RANGES as GENES, Section, Section as S, TALLEST};
use base::stream::Stream;
use base::sums::{cbrt, sqrt};

use super::{COLDEST, Group, Lines, Niche, RINGS, TALL_BUNCH, TALL_RAIN, WET_FROM};

/// The plant maker's salts for a kind's form, sizes, blades, heads and colours, with its own seed (docs/plant-maker-plan/01, "Seeds already drawn").
const FORM: u32 = 6001;
const SIZES: u32 = 6002;
const BLADES: u32 = 6003;
const HEADS: u32 = 6004;
const TONES: u32 = 6005;

/// A form a niche's kind takes: its family; its habits and its sections, one each by the seed; its blades' usual height, m (before rain and gravity),
/// how thick it grows, how many of a tuft's six blades show, how much its bunches hold of their ground, how wide; its heads' share, their forms,
/// awns; its dead; how stiff its blades stand (a meadow's 1); how wet past its dry edge its places are as a rule (0: watered by its ground, not
/// by the rain).
struct Form {
    family: Family,
    habits: &'static [Habit],
    sections: &'static [Section],
    tall: [f64; 2],
    thick: [f64; 2],
    shown: [f64; 2],
    clumps: [f64; 2],
    wide: [f64; 2],
    heads: [f64; 2],
    forms: &'static [Head],
    awns: [f64; 2],
    dead: [f64; 2],
    stiff: f64,
    wets: f64,
}
/// The forms (02-grasses.md, "Covers ... Forms their kinds may take"; flora/02, "The grass, place by place"): a hay meadow, a grazed sod, alpine turf,
/// mats of grass and of sedge, tall bunches, the shade's, the steppe's bunches, warm short mats, a dry savanna's bunches, cold sedges, fine bunches,
/// cushions, a wet meadow's soft sod, its sedges, its rushes, a salt sod.
const HAY: Form = Form {
    family: F::Grass,
    habits: &[H::Sod, H::Sod, H::Bunch],
    sections: &[S::Flat, S::Flat, S::Keeled],
    tall: [0.24, 0.4],
    thick: [0.8, 1.25],
    shown: [5.0, 6.0],
    clumps: [0.15, 0.35],
    wide: [0.8, 1.3],
    heads: [0.05, 0.12],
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
    tall: [0.32, 0.45],
    thick: [0.75, 1.0],
    shown: [4.0, 6.0],
    clumps: [0.08, 0.25],
    wide: [1.35, 2.0],
    heads: [0.08, 0.15],
    forms: &[D::OpenPanicle, D::Spike],
    awns: [0.1, 0.8],
    dead: [0.04, 0.12],
    wets: 1.6,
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
    tall: [0.22, 0.36],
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
    tall: [0.15, 0.3],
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
    tall: [0.3, 0.45],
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
    tall: [0.3, 0.45],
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
    forms: &[D::RushCluster],
    stiff: 2.5,
    ..WET_SEDGE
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
/// The warm path's heads, a grass's: fingers, one-sided spikes, open panicles, spikes.
const C4_HEADS: &[Head] = &[D::Fingers, D::OneSided, D::OpenPanicle, D::Spike];

/// The form a niche's kind takes, by its places first, then by `share`, its seed's draw.
fn form_of(n: &Niche, lines: &Lines, share: f64) -> &'static Form {
    let p = &n.place;
    let (wet, coldest) = (p.wets > WET_FROM, p.summer < lines.cold - COLDEST);
    match n.group {
        _ if n.shade => &SHADE,
        Group::Meadow | Group::Wood if n.cold => {
            if coldest { &MAT } else { &TURF }
        }
        Group::Meadow => {
            if share < 0.6 * lines.grazed { &GRAZED_SOD } else { &HAY }
        }
        Group::Wood => {
            if p.rain > TALL_RAIN && (n.c4 || share < 0.35) { &TALL } else { &HAY }
        }
        Group::Dry if n.cold => &FINE,
        Group::Dry => {
            if n.c4 && share < 0.5 { &WARM_MAT } else { &STEPPE }
        }
        Group::Savanna => {
            if p.rain > TALL_RAIN { &TALL } else { &DRY_SAVANNA }
        }
        Group::Cold | Group::Wet if coldest => {
            if wet && share < 0.25 {
                &CUSHION
            } else if share < 0.7 {
                &SEDGE_MAT
            } else {
                &MAT
            }
        }
        Group::Cold => {
            if wet { &COLD_SEDGE } else { &FINE }
        }
        Group::Wet if n.cold => &COLD_SEDGE,
        Group::Wet => [&SOFT_SOD, &WET_SEDGE, &RUSH][usize::from(share > 0.5) + usize::from(share > 0.8)],
        Group::Salt => &SALT,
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
pub(super) fn drawn(n: &Niche, (lines, gravity): (&Lines, f64), seed: u32) -> Grass {
    let (p, free) = (&n.place, n.dry_or_cold());
    let mut pick = Stream::new(seed, FORM);
    let form = form_of(n, lines, pick.share());
    let habit = one_of(&mut pick, form.habits, Habit::Sod);
    let section = one_of(&mut pick, form.sections, Section::Flat);
    let section = if section == Section::Rolled && !free { Section::Keeled } else { section };
    let forms = if form.family == Family::Grass && n.c4 && !matches!(n.group, Group::Salt) && !n.shade { C4_HEADS } else { form.forms };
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
    let lean = (sqrt(wanted / 0.32) / form.stiff * blade.between(0.9, 1.15)).clamp(GENES.lean[0], GENES.lean[1]);
    let dry = ((WET_FROM - p.wets) / 1.0).clamp(0.0, 1.0) * (0.6 + 0.4 * (1.0 - p.driest.clamp(0.0, 1.0)));
    let rolls = (dry * blade.between(0.6, 1.0)).min(if free { 1.0 } else { 0.4 });
    let mut heads = Stream::new(seed, HEADS);
    let share = draw(&mut heads, form.heads) * (1.0 - 0.5 * lines.grazed);
    let awns = draw(&mut heads, form.awns);
    let dead = (draw(&mut heads, form.dead) + 0.05 * dry).min(GENES.dead[1]);
    let [tint, straw, head_tone] = tones(form.family, n, seed);
    Grass { seed, family: form.family, habit, c4: n.c4, shade: n.shade, tall, thick, shown, clumps, wide, section, rolls, taper, twist, lean, heads: share, head, awns, dead, tint, straw, head_tone }
}

/// Tints, on its cover's plants' tone: green, yellow-green, blue-grey, grey-green.
const TINTS: [[f64; 3]; 4] = [[0.96, 1.04, 0.92], [1.04, 1.05, 0.89], [0.93, 0.98, 1.05], [0.98, 1.0, 0.95]];
/// Straw, cured: the warm path's copper, orange, bronze, tan; the cool's straw, light gold, silver-buff; a sedge's orange-brown; a rush's brown
/// (flora/03, 13, 17).
const C4_STRAW: &[[f64; 3]] = &[[0.66, 0.44, 0.27], [0.72, 0.5, 0.3], [0.6, 0.46, 0.3], [0.7, 0.58, 0.42]];
const C3_STRAW: &[[f64; 3]] = &[[0.78, 0.7, 0.48], [0.82, 0.72, 0.45], [0.76, 0.73, 0.62]];
const SEDGE_STRAW: &[[f64; 3]] = &[[0.64, 0.47, 0.3], [0.58, 0.48, 0.34]];
const RUSH_STRAW: &[[f64; 3]] = &[[0.56, 0.46, 0.3]];
/// Heads: the warm path's red, purple, copper, silver; the cool's silver, gold, buff, purple; a sedge's brown to black; a rush's brown.
const C4_TONES: &[[f64; 3]] = &[[0.58, 0.3, 0.24], [0.46, 0.32, 0.46], [0.66, 0.42, 0.26], [0.8, 0.79, 0.74]];
const C3_TONES: &[[f64; 3]] = &[[0.8, 0.8, 0.74], [0.82, 0.7, 0.42], [0.76, 0.66, 0.5], [0.5, 0.38, 0.5]];
const SEDGE_TONES: &[[f64; 3]] = &[[0.2, 0.16, 0.12], [0.3, 0.23, 0.16], [0.36, 0.27, 0.18]];
const RUSH_TONES: &[[f64; 3]] = &[[0.45, 0.32, 0.18], [0.4, 0.3, 0.2]];
/// Its tint (by its group: greyer where dry or salt), its straw and its heads' colour (by its family and path), each a little its own.
fn tones(family: Family, n: &Niche, seed: u32) -> [[f64; 3]; 3] {
    let mut random = Stream::new(seed, TONES);
    let tints: &[usize] = match n.group {
        _ if n.shade => &[0],
        Group::Salt => &[3, 2],
        Group::Dry => &[2, 3, 1],
        Group::Cold => &[0, 3],
        Group::Savanna => &[1, 0],
        _ => &[0, 1],
    };
    let (straws, heads) = match family {
        Family::Sedge => (SEDGE_STRAW, SEDGE_TONES),
        Family::Rush => (RUSH_STRAW, RUSH_TONES),
        Family::Grass if n.c4 => (C4_STRAW, C4_TONES),
        Family::Grass => (C3_STRAW, C3_TONES),
    };
    let tint = TINTS[one_of(&mut random, tints, 0)];
    let [straw, head] = [straws, heads].map(|of| one_of(&mut random, of, of[0]));
    [tint, straw, head].map(|c| c.map(|v| (v + random.between(-0.03, 0.03)).clamp(0.0, 1.5)))
}
