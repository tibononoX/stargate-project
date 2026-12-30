//! What a small plant's flowers are (docs/plant-maker-plan/27-many-more-flowers.md): the sorts one kind comes in, each its colours, its petals and their
//! markings, told the card as three numbers each (draw/shaders/herbs.wgsl); and the heads whose petals are modelled one by one, or stand along their stem.
use std::f64::consts::TAU;

use base::stream::Stream;
use base::sums::{cos, round, sin};

use super::shapes::stem;
use super::{Form, Head, Herb, Ranges, hue_of};
use crate::flora::parts::card;
use crate::flora::{Level, Mesh, STRIDE, V3, add, cross, mix, mul, unit};
use crate::mesh::mat::HEAD;
use crate::place::{clamp, lerp};

/// The most sorts a kind comes in; how many of its plants are of each, where it has them all (one it has not: its first's). As the shaders have it.
pub const SORTS: usize = 4;
pub const SHARES: [f64; SORTS] = [0.5, 0.26, 0.15, 0.09];

/// How its petals end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tip {
    Round = 0,
    Pointed = 1,
    Notched = 2,
    Fringed = 3,
    Squared = 4,
}
/// Where its second colour is: nowhere; in its throat; along its petals' edges; down their middles; in spots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Plain = 0,
    Throat = 1,
    Edge = 2,
    Stripe = 3,
    Spots = 4,
}
/// One of the sorts a kind's flowers come in: its colour, its second one; how many petals, how they end, how wide (0 to 1), in how many rows; its marking.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sort {
    pub hue: V3,
    pub second: V3,
    pub petals: u32,
    pub tip: Tip,
    pub wide: f64,
    pub rows: u32,
    pub mark: Mark,
}
impl Sort {
    /// As the card has it: what it is cut by, a few bits each (never 0: a kind has it); its colour; its second one.
    pub fn told(&self) -> [f64; 3] {
        let cut = 1 << 16 | self.petals.min(31) | (self.tip as u32) << 5 | (round(7.0 * clamp(self.wide)) as u32) << 8 | (self.mark as u32) << 11 | self.rows.min(3) << 14;
        [f64::from(cut), packed(self.hue), packed(self.second)]
    }
}
/// A colour in one number, eight bits each.
pub fn packed(c: V3) -> f64 {
    let bits = |v: f64| round(255.0 * clamp(v)) as u32;
    f64::from(bits(c[0]) | bits(c[1]) << 8 | bits(c[2]) << 16)
}

/// What a form's flowers may be: how often a sort's colour is any of the Earth's, not one of its form's own; the ends its petals may have; the most rows; how
/// often they are marked. None: its flowers are of one sort, plain (a grass's, a sedge's, a cushion's stars, a water lily's).
fn taste(form: Form) -> Option<(f64, &'static [Tip], u32, f64)> {
    use Tip::*;
    const ANY: &[Tip] = &[Round, Pointed, Notched, Round, Fringed];
    Some(match form {
        Form::Cup => (0.7, ANY, 1, 0.6),
        Form::Daisy => (0.5, &[Round, Pointed, Squared, Notched], 2, 0.35),
        Form::Marigold => (0.6, &[Round, Fringed, Squared, Notched], 3, 0.5),
        Form::Lily => (0.5, &[Pointed, Round, Pointed], 1, 0.75),
        Form::Tulip => (0.6, &[Round, Pointed, Fringed, Round], 1, 0.5),
        Form::Coneflower => (0.45, &[Notched, Round, Squared], 1, 0.4),
        Form::Orchid => (0.4, &[Round, Pointed], 1, 0.9),
        Form::Wand => (0.6, &[Round, Notched, Pointed], 1, 0.7),
        Form::Spire => (0.4, &[Round], 1, 0.4),
        Form::Torch => (0.1, &[Round], 1, 1.0),
        Form::Globe | Form::Froth | Form::Creeper => (0.25, &[Round], 1, 0.3),
        Form::Bell => (0.25, &[Round], 1, 0.4),
        Form::Thistle => (0.1, &[Round], 1, 0.0),
        Form::Umbel | Form::TallHerb | Form::Rosette => (0.0, &[Round], 1, 0.0),
        Form::Swords => (0.3, &[Round, Fringed], 1, 0.9),
        _ => return None,
    })
}
/// The sorts a kind of a form comes in, one to four, the first the most of them, each apart from those before it. `high`: whether it is a cold land's.
pub(super) fn sorts(form: Form, f: &Ranges, high: bool, h: &mut Stream) -> Vec<Sort> {
    let first = hue_of(f.flowers.hues, high, h);
    let petals = |s: f64| round(lerp(f.flowers.rays[0], f.flowers.rays[1], s)) as u32;
    let Some((free, tips, rows, marked)) = taste(form) else {
        return vec![Sort { hue: first, second: first, petals: petals(0.5), tip: Tip::Round, wide: 0.5, rows: 1, mark: Mark::Plain }];
    };
    let many = 1 + [0.15, 0.45, 0.75].iter().filter(|s| h.share() > **s).count();
    let mut all: Vec<Sort> = Vec::with_capacity(many);
    for n in 0..many {
        // (A few draws, the one most apart from those it has.)
        let own = h.share() < free;
        let apart = |c: &V3| all.iter().map(|s| (0..3).map(|k| (s.hue[k] - c[k]).abs()).sum::<f64>()).fold(3.0, f64::min);
        let draws: [V3; 4] = core::array::from_fn(|_| hue_of(if own { &[] } else { f.flowers.hues }, high, h));
        let hue = if n == 0 && !own { first } else { draws.into_iter().max_by(|a, b| apart(a).total_cmp(&apart(b))).unwrap_or(first) };
        let d: [f64; 7] = core::array::from_fn(|_| h.share());
        let mark = if d[0] >= marked { Mark::Plain } else { [Mark::Throat, Mark::Edge, Mark::Stripe, Mark::Spots, Mark::Throat][(5.0 * d[1]) as usize] };
        // (A torch is always in two: its lower flowers, the older, paler.)
        let mark = if form == Form::Torch { Mark::Throat } else { mark };
        all.push(Sort {
            hue,
            second: beside(hue, d[2], d[3]),
            petals: petals(d[4]),
            tip: tips[(d[5] * tips.len() as f64) as usize],
            wide: d[6],
            rows: if rows < 2 { 1 } else { (rows - 1 + u32::from(h.share() < 0.5)).min(rows) },
            mark,
        });
    }
    all
}
/// A flower's second colour, by its first: its own much deeper, much paler, a yellow or a dark wine.
fn beside(c: V3, which: f64, how: f64) -> V3 {
    let pale = (c[0] + c[1] + c[2]) / 3.0 > 0.72;
    match (10.0 * which) as u32 {
        0..=3 if !pale => mix(c, [0.96, 0.95, 0.9], lerp(0.6, 0.95, how)),
        0..=3 => mix([0.85, 0.3, 0.5], [0.45, 0.25, 0.7], how),
        4..=6 => [0.95, lerp(0.62, 0.84, how), 0.16],
        7 | 8 => [0, 1, 2].map(|k: usize| c[k] * c[k] * lerp(0.35, 0.6, how)),
        _ => mix([0.32, 0.05, 0.12], [0.2, 0.06, 0.26], how),
    }
}

/// Whether a form's flowers can close: those of petals round a heart or a throat.
pub(super) fn folds(form: Form) -> bool {
    matches!(form, Form::Cup | Form::Daisy | Form::Marigold | Form::Lily | Form::Tulip)
}
/// The most a petal's corner is told to move as its flower closes, m (draw/shaders/sown/opens.wgsl).
pub const FOLD: f64 = 0.3;
/// The corners from `from` on told where they go as their flower closes, in their colours' place, which a flower's are not read for: up along its `axis` over `at`, as far from there as they were.
fn folded(m: &mut Mesh, from: usize, at: V3, axis: V3) {
    for c in m.out[from..].chunks_exact_mut(STRIDE) {
        let rel: V3 = core::array::from_fn(|k| c[k] - at[k]);
        let up = rel[0] * axis[0] + rel[1] * axis[1] + rel[2] * axis[2];
        let aside = add(rel, mul(axis, -up));
        let far = |v: V3| v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
        let to = add(mul(aside, SHUT), mul(axis, (far(rel) - SHUT * SHUT * far(aside)).max(0.0).sqrt()));
        for k in 0..3 {
            c[6 + k] = round(((to[k] - rel[k]) / FOLD).clamp(-1.0, 1.0) * 127.0 + 127.0) / 255.0;
        }
    }
}
/// How much of how far out its petals were they are still when it is closed.
const SHUT: f64 = 0.3;

/// What part of its flower a card of a head is: added to how far along it a point is, two a part (draw/shaders/herbs.wgsl).
const HEART: f64 = 2.0;

/// A flower of petals each its own card: a lily's funnel turned aside, a tulip's cup, a coneflower's skirt round its heart. `az`: the way it is turned; `h` its own numbers.
pub(super) fn petals(k: &Herb, (m, l): (&mut Mesh, &mut Level), at: V3, (az, size, h): (f64, f64, [f64; 4])) {
    let own = l.own(HEAD);
    let n = (k.head[2] as u32).max(3);
    let aside = |by: f64| unit([by * cos(az), 1.0, by * sin(az)]);
    // (Along its petal: how far up its axis, how far out, both of its length.)
    let (axis, long, half, way): (V3, f64, f64, [[f64; 2]; 2]) = match k.form {
        Form::Lily => (aside(0.7 + 1.1 * h[2]), 0.8 * size, 0.2, [[0.62, 0.2], [0.8, 0.72 - 0.1 * h[3]]]),
        Form::Tulip => (aside(0.25 * h[2]), size, 0.3, [[0.4, 0.34], [1.0, 0.16 + 0.22 * h[3]]]),
        _ => (aside(0.3 * h[2]), 0.56 * size, 1.05 * TAU / (2.0 * f64::from(n)), [[-0.02, 0.5], [-0.36 - 0.3 * h[3], 0.9]]),
    };
    let side = unit(cross(axis, [sin(az), 0.0, -cos(az)]));
    let over = cross(axis, side);
    let first = m.out.len();
    for i in 0..n {
        let a = TAU * (f64::from(i) + 0.12 * (h[0] - 0.5)) / f64::from(n);
        let out = add(mul(side, cos(a)), mul(over, sin(a)));
        // (Every other one a little within the rest, that none lies in another.)
        let r = if i % 2 == 0 { 1.0 } else { 0.93 };
        let to = |[up, off]: [f64; 2]| add(at, add(mul(axis, up * long), mul(out, off * r * long)));
        let whole = [at, to(way[0]), to(way[1])];
        let pts: &[V3] = if l.mid { &[whole[0], whole[2]] } else { &whole };
        let face = unit(add(mul(out, -0.4), mul(axis, 0.9)));
        card(m, pts, |_| half * long, face, [1.0; 3], own, |_| unit(add(face, [0.0, 0.5, 0.0])));
    }
    folded(m, first, at, axis);
    if k.form == Form::Coneflower {
        // (Its heart, raised.)
        let from = m.out.len();
        let (r, up) = (0.2 * size, mul(axis, 0.3 * size));
        for face in [side, over].iter().take(if l.mid { 1 } else { 2 }) {
            card(m, &[add(at, mul(axis, -0.05 * size)), add(at, up)], |_| r, *face, [1.0; 3], own, |_| unit(add(*face, [0.0, 0.8, 0.0])));
        }
        for c in m.out[from..].chunks_exact_mut(STRIDE) {
            c[10] += HEART;
        }
    }
}

/// Flowers with a face, along the upper part of a stem from `at` to `top`: a wand's all round it, an orchid's by twos over its arch; the smaller the higher, its last ones buds.
pub(super) fn faces(k: &Herb, (m, l): (&mut Mesh, &mut Level), [at, middle, top]: [V3; 3], (az, h): (f64, [f64; 4])) {
    let own = l.own(HEAD);
    let wand = k.form == Form::Wand;
    let n = (k.head[2] * if l.mid { 0.5 } else { 1.0 }).max(3.0) as u32;
    let share = if wand { 0.56 } else { 0.62 };
    for i in 0..n {
        let t = f64::from(i) / f64::from(n);
        let up = 1.0 - share * (1.0 - t);
        // (Its place on its stem, which bends at its middle.)
        let on = if up < 0.5 { mix(at, middle, 2.0 * up) } else { mix(middle, top, 2.0 * up - 1.0) };
        let turn = if wand { az + 2.4 * f64::from(i) } else { az + if i % 2 == 0 { 1.2 } else { -1.2 } + 0.5 * (h[0] - 0.5) };
        let out = [cos(turn), 0.0, sin(turn)];
        let size = k.head[0] * (1.0 - 0.5 * t) * if l.mid { 1.35 } else { 1.0 };
        let centre = add(on, add(mul(out, 0.42 * size), [0.0, -0.1 * size, 0.0]));
        if !wand && !l.mid {
            stem(m, l, &[on, centre], (0.02 * size, 0.015 * size));
        }
        // (Leaning back a little, as one that looks up at whoever comes.)
        let rise = unit(add(mul(out, -0.3), [0.0, 1.0, 0.0]));
        card(m, &[add(centre, mul(rise, -0.5 * size)), add(centre, mul(rise, 0.5 * size))], |_| 0.5 * size, out, [1.0; 3], own, |_| unit(add(out, [0.0, 0.6, 0.0])));
    }
}

/// Whether a form's flowers stand along its stem, not at its end (`faces`).
pub(super) fn along(k: &Herb) -> bool {
    k.ranges.flowers.head == Head::Face
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flora::herbs::FORMS;

    /// A tulip's and a lily's petals closed: each corner within the span a corner can be told, over the flower's foot, less far out than it was. The shaders count them in the same measure.
    #[test]
    fn petals_fold_up_over_their_flower() {
        for form in [Form::Lily, Form::Tulip, Form::Coneflower] {
            let mut m = Mesh::default();
            let (axis, at) = ([0.0, 1.0, 0.0], [0.1, 0.5, 0.0]);
            for (out, up) in [(0.12, 0.02), (0.05, 0.1), (0.1, -0.04)] {
                m.tri([at, add(at, [out, up, 0.02]), add(at, [out, up, -0.02])], [[0.0, 0.0], [1.0, 1.0], [1.0, -1.0]], [1.0; 3], HEAD, None, None);
            }
            folded(&mut m, 0, at, axis);
            for c in m.out.chunks_exact(STRIDE) {
                let to: V3 = core::array::from_fn(|k| c[k] - at[k] + (c[6 + k] * 255.0 - 127.0) / 127.0 * FOLD);
                let was = (c[0] - at[0]).hypot(c[2]);
                assert!(to[1] > -0.004 && to[0].hypot(to[2]) < 0.35 * was + 0.006, "{form:?}: {to:?} from {was}");
                assert!(c[6..9].iter().any(|v| *v < 0.998), "{form:?}: told as no fold");
            }
        }
        let text = include_str!("../../../../draw/shaders/sown/opens.wgsl");
        assert!(text.contains(&format!("FOLD_: f32 = {FOLD:?};")) && text.contains("(fold * 255.0 - 127.0) / 127.0"));
    }

    /// Over many kinds of each form: one sort at the least, four at the most, their colours apart, each told in whole numbers a card keeps to the bit.
    #[test]
    fn a_kind_s_flowers_come_in_one_to_four_sorts_apart() {
        for (name, form) in FORMS.iter().filter(|f| f.1.ranges().flowers.head != Head::None) {
            let mut seen = [0; SORTS + 1];
            for seed in 0..300 {
                let all = sorts(*form, form.ranges(), false, &mut Stream::new(seed, 6124));
                seen[all.len()] += 1;
                for (i, s) in all.iter().enumerate() {
                    let told = s.told();
                    assert!(told.iter().all(|v| f64::from(*v as f32) == *v) && told[0] > 0.0, "{name}: {told:?}");
                    let apart = |o: &Sort| (0..3).map(|k| (s.hue[k] - o.hue[k]).abs()).sum::<f64>();
                    assert!(all[..i].iter().all(|o| apart(o) > 0.02 || form.ranges().flowers.hues.len() < 4), "{name}: {s:?} twice");
                }
            }
            assert!(seen[0] == 0, "{name}: none");
            assert!(taste(*form).is_none() == (seen[1] == 300), "{name}: {seen:?}");
        }
        assert!((SHARES.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    }
}
