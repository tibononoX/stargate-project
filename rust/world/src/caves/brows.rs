//! The rock that stands round a cave's mouth (docs/rust-plan/27-caves/15-mouths-photographs.md): along the line where its walls come out of the land, thin beds of it, each
//! broken in blocks of its own, that lean out over the hole or step back from it and go under the turf behind: none where one walks in, the highest across from there.
use base::stream::Stream;
use base::sums::{mix, sin, smooth, sqrt};
use forms::caves::mesh::Corner;
use forms::caves::sheets::{length_of, over};

use super::lids::Side;
use crate::map::ways::V3;

/// How long a block is along the rim, m; how thick a bed is; from how deep under the land they stand, and how high over it the highest may.
const LONG: [f64; 2] = [0.45, 2.1];
const THICK: [f64; 2] = [0.13, 0.42];
const STANDS: [f64; 2] = [-1.3, 0.62];
/// Lava's: a wall of it, in blocks as high as wide, down to where the cave goes in under.
const LAVA: [f64; 2] = [0.3, 0.95];
const DEEP: f64 = -4.5;
/// They stop so far over the roof of what goes in there, m.
const OVER: f64 = 0.12;
/// How far a bed leans out over the hole, m, each of its blocks more or less than that; how far it steps back for each metre it is over the land.
const LEANS: [f64; 2] = [0.0, 0.42];
const UNEVEN: f64 = 0.16;
const BACK: f64 = 0.7;
/// How far back it goes under the turf, m.
const UNDER: [f64; 2] = [0.5, 2.3];
/// How many of its blocks are gone under the land; over it, and more the higher.
const GONE: [f64; 3] = [0.1, 0.25, 0.5];
/// As high as it may so far along the rim from where one walks in, m; by there so much of that.
const HIGH: [f64; 2] = [2.0, 13.0];
const LOW: f64 = 0.3;
/// It begins so far along the rim from where one walks in, and is whole from so far on, m.
const CLEAR: [f64; 2] = [0.5, 4.0];
/// Its faces are cut so far apart along it, m; its corners stray by so much.
const CUT: f64 = 0.4;
const STRAYS: f64 = 0.06;
/// The land over it, as its paint is told: no ground lies over it, and no more of it is left out (`cave_mouth.wgsl`, `cave.wgsl`).
const BARE: f32 = -0.05;
const OPEN: f32 = 0.85;

/// A rim's lines, each from stretch to stretch: its corners in turn, and whether the one that begins there is at its floor.
fn lines(rim: &[Side]) -> Vec<Vec<(V3, bool)>> {
    let near = |a: &V3, b: &V3| length_of([a[0] - b[0], a[2] - b[2]]) < 2e-3;
    let mut left: Vec<&Side> = rim.iter().collect();
    let mut all = Vec::new();
    while let Some(first) = left.pop() {
        let mut line = vec![(first.ends[0], first.floor)];
        let mut end = first.ends[1];
        while let Some(k) = left.iter().position(|s| near(&s.ends[0], &end)) {
            let next = left.swap_remove(k);
            line.push((next.ends[0], next.floor));
            end = next.ends[1];
        }
        line.push((end, false));
        all.push(line);
    }
    all
}
/// A place so far along a line: where, its way out over the land, and how far off along it its floor is.
struct Rim {
    at: Vec<V3>,
    along: Vec<f64>,
    floors: Vec<f64>,
}
impl Rim {
    fn of(line: &[(V3, bool)]) -> Rim {
        let at: Vec<V3> = line.iter().map(|c| c.0).collect();
        let mut along = vec![0.0];
        for w in at.windows(2) {
            along.push(along[along.len() - 1] + length_of([w[1][0] - w[0][0], w[1][2] - w[0][2]]));
        }
        let floors = line.iter().zip(&along).filter(|(c, _)| c.1).map(|(_, s)| *s).collect();
        Rim { at, along, floors }
    }
    fn long(&self) -> f64 {
        self.along[self.along.len() - 1]
    }
    fn there(&self, s: f64) -> [f64; 2] {
        let k = self.along.partition_point(|a| *a <= s).clamp(1, self.along.len() - 1);
        let t = ((s - self.along[k - 1]) / (self.along[k] - self.along[k - 1]).max(1e-9)).clamp(0.0, 1.0);
        [0, 2].map(|i| mix(self.at[k - 1][i], self.at[k][i], t))
    }
    /// Its way out, over a metre of it: its stretches turn this way and that.
    fn out(&self, s: f64) -> [f64; 2] {
        let round = |s: f64| if self.closed() { s.rem_euclid(self.long()) } else { s.clamp(0.0, self.long()) };
        let (a, b) = (self.there(round(s - 0.5)), self.there(round(s + 0.5)));
        let out = [a[1] - b[1], b[0] - a[0]];
        let l = length_of(out).max(1e-9);
        out.map(|v| v / l)
    }
    fn closed(&self) -> bool {
        let (a, b) = (self.at[0], self.at[self.at.len() - 1]);
        length_of([a[0] - b[0], a[2] - b[2]]) < 2e-3
    }
    /// How far along it its floor is from there, m.
    fn off(&self, s: f64) -> f64 {
        self.floors.iter().map(|f| { let d = (f - s).abs(); if self.closed() { d.min(self.long() - d) } else { d } }).fold(f64::MAX, f64::min)
    }
}
/// A stray of a place, the same for all that stands there.
fn strayed(at: V3, own: u32) -> V3 {
    let by = |k: u32| STRAYS * (over([at[0] / 0.6 + 3.1 * at[1], at[2] / 0.6], own ^ k) + 0.6 * over([at[0] / 0.23, at[2] / 0.23 + 5.3 * at[1]], own ^ (k + 3)));
    [at[0] + by(21), at[1] + by(22), at[2] + by(23)]
}
/// Its blocks, added to its walls: each corner with how much of the sky it sees and how much land lies over it. `land`: how high it lies at places, asked at once.
/// `roof`: how high that of the cave is over a place, where it goes in under it.
pub(super) fn browed(rim: &[Side], (own, lava): (u32, bool), (land, roof): (impl Fn(&[[f64; 2]]) -> Vec<f64>, impl Fn([f64; 2]) -> Option<f64>), (corners, faces): (&mut Vec<Corner>, &mut Vec<[u32; 3]>), (sky, told): (&mut Vec<f32>, &mut Vec<f32>)) {
    let r = &mut Stream::new(own, 273);
    for line in lines(rim) {
        let rim = Rim::of(&line);
        let thickness = if lava { LAVA } else { THICK };
        let mut foot = if lava { DEEP } else { STANDS[0] };
        while foot < STANDS[1] {
            let [thick, leans] = core::array::from_fn(|_| r.share());
            let top = foot + mix(thickness[0], thickness[1], thick * thick);
            let leans = mix(LEANS[0], LEANS[1], leans) - BACK * top.max(0.0);
            let gone = if top < 0.0 { GONE[0] } else { mix(GONE[1], GONE[2], top / STANDS[1]) };
            let mut from = LONG[0] * r.share();
            while from < rim.long() {
                let [t, more, back, is_gone, less] = core::array::from_fn(|_| r.share());
                let long = mix(LONG[0], LONG[1], t * t).min(rim.long() - from);
                let (s, next) = (from, from + long);
                from = next;
                let off = rim.off(s + long / 2.0);
                let (stands, high) = (smooth(CLEAR[0], CLEAR[1], off), mix(LOW, 1.0, smooth(HIGH[0], HIGH[1], off)));
                if long < 0.2 || stands < 0.3 || is_gone < gone || foot > high * STANDS[1] {
                    continue;
                }
                let leans = leans * stands + UNEVEN * (2.0 * more - 1.0);
                // (None down through the roof of what goes in under it.)
                let ([x, z], out) = (rim.there(s + long / 2.0), rim.out(s + long / 2.0));
                let lowest = [0.2, 0.9].into_iter().filter_map(|off| { let at = [x + off * out[0], z + off * out[1]]; roof(at).map(|r| r + OVER - land(&[at])[0]) }).fold(foot, f64::max);
                if lowest > top - 0.1 {
                    continue;
                }
                let foot = lowest;
                block(&rim, (s, next), (foot, top - 0.05 * less, leans, mix(UNDER[0], UNDER[1], back * back)), own, &land, (corners, faces), (sky, told));
            }
            foot = top;
        }
    }
}
/// One of them: a profile from its foot in the rock out over the hole, over its top and down under the turf, drawn along the rim; its two ends closed.
#[allow(clippy::too_many_arguments)]
fn block(rim: &Rim, (s, next): (f64, f64), (foot, high, leans, back): (f64, f64, f64, f64), own: u32, land: &impl Fn(&[[f64; 2]]) -> Vec<f64>, (corners, faces): (&mut Vec<Corner>, &mut Vec<[u32; 3]>), (sky, told): (&mut Vec<f32>, &mut Vec<f32>)) {
    let tall = high - foot;
    // (Out from the rim, over the land there: its worn edge; its back under the turf.)
    let end = foot.min(-0.3);
    let profile = [[0.6, foot], [0.06 - leans, foot + 0.02], [-leans, foot + 0.3 * tall], [0.01 - leans, high - 0.28 * tall], [0.07 - leans, high], [mix(-leans, back, 0.6), high - 0.02], [back, high - 0.35 * tall], [back + 0.15, end]];
    let cuts = ((next - s) / CUT).ceil().max(1.0) as usize;
    let places: Vec<([f64; 2], f64)> = (0..=cuts).flat_map(|k| {
        let t = k as f64 / cuts as f64;
        let (on, out) = (rim.there(mix(s, next, t)), rim.out(mix(s, next, t)));
        // (Its ends are rounded off: it broke along a crack, and weathered.)
        let less = 0.12 * sin(core::f64::consts::PI * t).max(0.0);
        profile.map(|[off, up]| { let off = if off < 0.3 { off - less } else { off }; ([on[0] + out[0] * off, on[1] + out[1] * off], up) })
    }).collect();
    // (Its top follows the land along it, each column of it as the land lies at the rim.)
    let under = land(&places.iter().map(|p| p.0).collect::<Vec<_>>());
    let n = profile.len();
    let at: Vec<V3> = places.iter().enumerate().map(|(k, ([x, z], up))| {
        let level = if k % n == n - 1 { under[k] } else { under[k / n * n + 3] };
        strayed([*x, level + up, *z], own)
    }).collect();
    let mut face = |of: [V3; 3]| {
        let (a, b) = ([0, 1, 2].map(|i| of[1][i] - of[0][i]), [0, 1, 2].map(|i| of[2][i] - of[0][i]));
        let out = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let l = length_of(out);
        if l < 1e-7 {
            return;
        }
        let first = corners.len() as u32;
        for c in of {
            corners.push(Corner { at: c.map(|v| v as f32), out: out.map(|v| (v / l) as f32) });
            // (Under its ledge it sees less of the sky.)
            sky.push(OPEN * (0.45 + 0.55 * (out[1] / l).clamp(-1.0, 1.0) as f32).clamp(0.12, 1.0));
            told.push(BARE);
        }
        faces.push([first, first + 1, first + 2]);
    };
    for k in 0..cuts {
        for i in 0..n - 1 {
            let [a, b, c, d] = [at[k * n + i], at[k * n + i + 1], at[(k + 1) * n + i], at[(k + 1) * n + i + 1]];
            face([a, c, b]);
            face([b, c, d]);
        }
    }
    for (k, turned) in [(0, false), (cuts, true)] {
        for i in 1..n - 1 {
            let [a, b, c] = [at[k * n], at[k * n + i], at[k * n + i + 1]];
            face(if turned { [a, c, b] } else { [a, b, c] });
        }
    }
}
