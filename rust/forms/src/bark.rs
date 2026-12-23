// A species' bark, from its place and its world, in numbers: cork where it burns, paper and white in the cold and the sun, smooth or shedding in the warm wet,
// plates where it is dry, ridges else (SEEDED_TREES_PLAN, part 03).
use base::stream::Stream;
use serde::{Deserialize, Serialize};

use crate::place::{Mark, TreePlace, clamp, lerp};

pub type V3 = [f64; 3];
pub fn mix(a: V3, b: V3, t: f64) -> V3 {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}
pub fn times(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// `Ringed`: a palm's stem; `Shaggy`: a tree fern's, matted with roots (never a broad tree's).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BarkSort {
    Ridged,
    Plated,
    Corky,
    Paper,
    Shedding,
    Smooth,
    Ringed,
    Shaggy,
}
/// Its colour, and what shows in its furrows and where it has peeled; how deep its furrows are (0 to 1), how far apart, m, how many times longer than wide its
/// ridges; how much of it has peeled; how many dashes lie across it (a birch's); moss at its foot, lichen on it (each 0 to 1); a palm's rings: how far apart, m,
/// how deep.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bark {
    pub kind: BarkSort,
    pub col: V3,
    pub under: V3,
    pub furrow: f64,
    pub wide: f64,
    pub long: f64,
    pub peel: f64,
    pub dashes: f64,
    pub moss: f64,
    pub lichen: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rings: Option<[f64; 2]>,
}

/// Wood's colours, as painted: from a dark brown to a light grey-brown; a warm red one; paper's white; what lies under bark that sheds.
pub const DARK: V3 = [0.25, 0.185, 0.14];
const LIGHT: V3 = [0.43, 0.385, 0.32];
const WARM: V3 = [0.42, 0.25, 0.17];
const WHITE: V3 = [0.78, 0.76, 0.69];
const GREY: V3 = [0.44, 0.43, 0.4];
const UNDER: [V3; 3] = [[0.66, 0.6, 0.47], [0.5, 0.54, 0.4], [0.62, 0.42, 0.26]];
const MOSSY: V3 = [0.27, 0.31, 0.19];
const CHARRED: V3 = [0.16, 0.135, 0.12];

/// A species' own draws: which, its shade, its tint, its ridges' size and depth, what lies under, one more.
struct Draws {
    shade: f64,
    tint: f64,
    size: f64,
    depth: f64,
    under: f64,
    some: f64,
    brown: V3,
}
impl Draws {
    /// (colour, under it, furrow, wide, long, peel, dashes)
    fn a(&self, kind: BarkSort) -> (V3, V3, [f64; 5]) {
        let Draws { shade, tint, size, depth, under, some, brown } = *self;
        match kind {
            BarkSort::Plated => (mix(brown, GREY, 0.3 * shade), times(brown, 0.58), [lerp(0.4, 0.8, depth), lerp(0.045, 0.09, size), lerp(1.0, 2.2, some), 0.0, 0.0]),
            BarkSort::Corky => (mix(brown, LIGHT, 0.4), times(brown, 0.5), [lerp(0.8, 1.0, depth), lerp(0.07, 0.12, size), lerp(2.5, 6.0, some), 0.0, 0.0]),
            BarkSort::Paper => {
                let col = mix(WHITE, mix(WARM, WHITE, 0.45), tint * tint);
                (col, mix(WARM, [0.24, 0.2, 0.17], 0.5 * under), [0.06, 0.1, 1.0, lerp(0.08, 0.3, size), lerp(0.5, 1.0, depth)])
            }
            BarkSort::Shedding => (mix(brown, GREY, 0.55), UNDER[((under * 3.0) as usize).min(2)], [0.08, 0.08, 2.0, lerp(0.4, 0.75, size), 0.0]),
            BarkSort::Smooth => (mix(GREY, brown, 0.45 * shade), times(GREY, 0.7), [lerp(0.0, 0.12, depth), 0.05, 5.0, 0.0, if some > 0.6 { 0.45 } else { 0.08 }]),
            _ => (brown, times(brown, 0.62), [lerp(0.45, 0.95, depth), lerp(0.03, 0.065, size), lerp(6.0, 16.0, some), 0.0, 0.0]),
        }
    }
}
impl Bark {
    /// A species' bark within what its place asks, by its own draws.
    pub fn of(p: &TreePlace, mark: &Mark, r: &mut Stream) -> Bark {
        let [which, shade, tint, size, depth, under, some]: [f64; 7] = std::array::from_fn(|_| r.share());
        let (mean, moist) = (p.mean(), p.moist());
        let cold = clamp((5.0 - p.warmth[2]) / 12.0);
        let soaked = clamp((mean - 16.0) / 6.0) * clamp((moist - 0.9) / 0.6);
        let dry = clamp((0.9 - moist) / 0.5);
        let burns = clamp((mark.bark - 1.7) / 2.0);
        // How many of a place's species have each.
        let odds = [
            (BarkSort::Ridged, 1.0 - 0.75 * soaked),
            (BarkSort::Plated, 0.35 + 0.7 * dry),
            (BarkSort::Corky, 0.1 + 2.5 * burns),
            (BarkSort::Paper, 0.05 + 0.5 * cold * (1.0 - burns)),
            (BarkSort::Shedding, (0.18 + 0.5 * soaked + 0.3 * dry) * (1.0 - burns)),
            (BarkSort::Smooth, (0.3 + 1.1 * soaked) * (1.0 - burns)),
        ];
        let mut left = which * odds.iter().fold(0.0, |sum, e| sum + e.1);
        let own = odds.iter().find(|e| {
            left -= e.1;
            left < 0.0
        });
        let kind = own.map_or(BarkSort::Ridged, |e| e.0);
        let brown = mix(mix(DARK, LIGHT, shade), WARM, if tint > 0.75 { 0.6 } else { 0.15 * tint });
        let (col, beneath, [furrow, wide, long, peel, dashes]) = Draws { shade, tint, size, depth, under, some, brown }.a(kind);
        let burnt = |c: V3| mix(mix(c, CHARRED, 0.55 * mark.burnt), MOSSY, 0.35 * mark.mossy);
        let thin = if matches!(kind, BarkSort::Paper | BarkSort::Shedding) { 0.3 } else { 1.0 };
        Bark {
            kind,
            col: burnt(col),
            under: burnt(beneath),
            furrow,
            wide,
            long,
            peel,
            dashes,
            moss: clamp(0.15 + 0.5 * (moist - 0.8)) * (1.0 - 0.8 * mark.burnt) + 0.4 * mark.mossy,
            lichen: clamp(0.5 * cold + 0.25 * moist - 0.2) * thin,
            rings: None,
        }
    }
    /// A stem that bears its leaves in a tuft: ringed and pale, or black-brown and matted.
    pub fn of_stem(self, shaggy: bool, r: &mut Stream) -> Bark {
        let [shade, tint, ring, deep]: [f64; 4] = std::array::from_fn(|_| r.share());
        if shaggy {
            let col = mix([0.2, 0.145, 0.105], [0.31, 0.22, 0.15], shade);
            return Bark {
                kind: BarkSort::Shaggy,
                col,
                under: [0.12, 0.09, 0.07],
                furrow: 0.95,
                wide: 0.022,
                long: 9.0,
                peel: 0.0,
                dashes: 0.0,
                moss: 1f64.min(self.moss + 0.25),
                ..self
            };
        }
        let col = mix(mix([0.36, 0.34, 0.3], [0.5, 0.46, 0.39], shade), WARM, 0.35 * tint);
        let rings = Some([lerp(0.09, 0.24, ring), lerp(0.5, 1.0, deep)]);
        Bark { kind: BarkSort::Ringed, col, under: [0.24, 0.2, 0.17], furrow: 0.1, wide: 0.03, long: 14.0, peel: 0.0, dashes: 0.0, rings, ..self }
    }
}
impl Bark {
    /// The numbers the trees' shader reads, three of four (its colour apart).
    pub fn numbers(&self) -> [f64; 12] {
        let rings = self.rings.unwrap_or([0.0, 0.0]);
        [self.furrow, self.wide, self.long, self.peel, self.under[0], self.under[1], self.under[2], self.dashes, self.moss, self.lichen, rings[0], rings[1]]
    }
}
