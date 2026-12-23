//! A plant's year: its look at four moments (its spring's equinox, its summer's solstice, its autumn's equinox, its winter's solstice), each blended
//! into the next's; its flowers in its world's colour; what its pictures far off are told of it. Today's `camera/plants.ts`, `camera/treeYear.ts`
//! `lookNow`.
use base::sums::{length, round};

use super::kinds::Kind;
use super::{STRIDE, V3};

/// One moment of a year: its leaves' two tones (times those they are painted in), how many are on it (0 to 1), its flowers and its fruit (their
/// colour, and how many of its leaves' places they take), whether those open on its buds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub tone: [V3; 2],
    pub leaves: f64,
    pub bloom: Option<(V3, f64)>,
    pub fruit: Option<(V3, f64)>,
    pub on_buds: bool,
}
/// A look as the shaders read it: its two tones, how many of its leaves are on it, its flowers and its fruit (colour and share), whether they are
/// on its buds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookNow {
    pub tone_a: V3,
    pub tone_b: V3,
    pub leaves: f64,
    pub bloom: [f64; 4],
    pub fruit: [f64; 4],
    pub buds: f64,
}
/// A world's flowers' colours: its cups', its globes' (and its spikes'), its umbels', its blossoming trees'.
pub type Blooms = [V3; 4];
/// Each flower's colours a world may have it in, the flora's own first (today's `forms.ts` `BLOOMS`).
pub const BLOOMS: [&[V3]; 4] = [
    &[[0.95, 0.85, 0.2], [0.95, 0.93, 0.86], [0.95, 0.6, 0.15]],
    &[[0.75, 0.35, 0.6], [0.5, 0.42, 0.85], [0.92, 0.42, 0.2]],
    &[[0.92, 0.92, 0.88], [0.95, 0.84, 0.88], [0.95, 0.9, 0.7]],
    &[[0.93, 0.91, 0.86], [0.95, 0.76, 0.84]],
];
/// A bare plant's twigs far off.
pub const BARE_TWIGS: V3 = [0.3, 0.26, 0.22];
/// The materials that are leaves, the flowers' heads left out: those a plant's mean leaf is taken over.
const LEAVES: [u32; 25] = [13, 12, 15, 17, 18, 19, 21, 22, 24, 25, 26, 27, 34, 38, 39, 46, 48, 49, 50, 51, 53, 55, 58, 60, 62];

fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn mix3(a: V3, b: V3, t: f64) -> V3 {
    [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
}
/// A flower or a fruit blended: its colour the one there is (or both blended), its share each side's (none where it has none).
fn bit(a: Option<(V3, f64)>, b: Option<(V3, f64)>, t: f64) -> [f64; 4] {
    let colour = |own: Option<(V3, f64)>, other: Option<(V3, f64)>| own.or(other).map_or([1.0; 3], |c| c.0);
    let c = mix3(colour(a, b), colour(b, a), t);
    [c[0], c[1], c[2], mix(a.map_or(0.0, |c| c.1), b.map_or(0.0, |c| c.1), t)]
}
/// A year's look at `phase`: 0 its spring's equinox, a quarter its summer's solstice, a half its autumn's equinox.
pub fn look_now(year: &[Look; 4], phase: f64) -> LookNow {
    let p = (((phase % 1.0) + 1.0) % 1.0) * 4.0;
    let k = p.floor() as usize % 4;
    let (a, b, t) = (year[k], year[(k + 1) % 4], p - p.floor());
    LookNow {
        tone_a: mix3(a.tone[0], b.tone[0], t),
        tone_b: mix3(a.tone[1], b.tone[1], t),
        leaves: mix(a.leaves, b.leaves, t),
        bloom: bit(a.bloom, b.bloom, t),
        fruit: bit(a.fruit, b.fruit, t),
        buds: if (if t < 0.5 { a } else { b }).on_buds { 1.0 } else { 0.0 },
    }
}

impl Kind {
    /// Its year, its flowers in its world's colour (none given: the flora's own).
    pub fn year_in(&self, blooms: Option<&Blooms>) -> [Look; 4] {
        let Some(colour) = blooms.zip(self.bloom).map(|(b, of)| b[of]) else { return self.year };
        self.year.map(|l| Look { bloom: l.bloom.map(|b| (colour, b.1)), ..l })
    }
    /// Its look at `phase` of its year.
    pub fn look(&self, phase: f64, blooms: Option<&Blooms>) -> LookNow {
        look_now(&self.year_in(blooms), phase)
    }
    /// The look its picture is painted in: its year's most in flower, else its summer's.
    pub fn picture_look(&self, blooms: Option<&Blooms>) -> Look {
        let year = self.year_in(blooms);
        let share = |l: &Look| l.bloom.map_or(0.0, |b| b.1);
        year.iter().fold(year[1], |best, l| if share(l) > share(&best) { *l } else { best })
    }
    /// How much of its year's most flowers it has, for one whose pictures far off are seen only while it flowers (the four flowers); 1 for the rest.
    pub fn flowering(&self, now: &LookNow) -> f64 {
        let most = self.year.iter().map(|l| l.bloom.map_or(0.0, |b| b.1)).fold(0.0, f64::max);
        if matches!(self.name, "yellow" | "orange" | "white" | "spike") && most > 0.0 { (now.bloom[3] / most).min(1.0) } else { 1.0 }
    }
}

/// The mean of a plant's leaves' colours as its corners have them (its model in full), by their area: its leaves far off, before its year tints
/// them.
pub fn mean_leaf(full: &[f32]) -> V3 {
    let mut sum = [0f64; 4];
    for t in full.chunks_exact(3 * STRIDE) {
        if !LEAVES.contains(&(round(f64::from(t[9])) as u32)) {
            continue;
        }
        let at = |k: usize, c: usize| f64::from(t[k * STRIDE + c]);
        let (u, v): (V3, V3) = (core::array::from_fn(|c| at(1, c) - at(0, c)), core::array::from_fn(|c| at(2, c) - at(0, c)));
        let area = 0.5 * length([u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]);
        for (c, s) in sum.iter_mut().take(3).enumerate() {
            *s += area * (at(0, c + 6) + at(1, c + 6) + at(2, c + 6)) / 3.0;
        }
        sum[3] += area;
    }
    if sum[3] == 0.0 { [0.3, 0.4, 0.2] } else { [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3]] }
}
/// A plant's picture's look far off, four numbers: its leaves' colour now (`mean`: `mean_leaf`), bare as many as have fallen; whether it is seen.
pub fn speck(kind: &Kind, mean: V3, now: &LookNow) -> [f32; 4] {
    let c: V3 = core::array::from_fn(|c| BARE_TWIGS[c] + (mean[c] * 0.5 * (now.tone_a[c] + now.tone_b[c]) - BARE_TWIGS[c]) * now.leaves);
    [c[0] as f32, c[1] as f32, c[2] as f32, kind.flowering(now) as f32]
}
