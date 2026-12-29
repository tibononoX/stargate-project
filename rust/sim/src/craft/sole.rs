//! A ship's sole: it seen from under, as it stands on level ground, measured on its own model, whatever ship it is. How high its underside is over the ground at each place, how far that place is from its
//! outline, which way is out; with its way in shut, and with it open. What grows under it gives way by it (draw/shaders/pressed.wgsl), and the ground's mark of it is held to it (`Spec::marks`).
use forms::jumper::hull::{Jumper as Model, in_one};
use forms::jumper::mesh::STRIDE;
use forms::jumper::pods::put;
use forms::jumper::ramp::ramp_down;
use forms::teltak::moves::place_of;

use super::Craft;
use crate::ship::STANDS;

/// Its places, across and along; each four bytes: how high (`LOW` and `FINE`; 255: nothing over it), how far off its outline (128 on it, more outside, `OFF` m each), out across and out along.
pub const WIDE: usize = 128;
pub const LONG: usize = 256;
pub const LOW: f64 = -0.2;
pub const FINE: f64 = 0.01;
pub const OFF: f64 = 0.012;
/// So much ground round it, m; lower than so, m, its underside is a side to what grows beside it.
const ROUND: f64 = 1.6;
const SIDE: f64 = 1.2;
const NOTHING: u8 = 255;
/// How round the corners of what bears on the ground are, m at the most.
const CORNERS: f64 = 0.25;

/// Where its first place is in the ship's own frame, m, how wide one is; its places, its way in shut and open, row after row along it.
#[derive(Clone, Debug, PartialEq)]
pub struct Sole {
    pub from: [f64; 2],
    pub cell: f64,
    pub layers: [Vec<u8>; 2],
    /// It seen from above, by which its landing is marked (draw/shaders/pass/onland.wgsl), four bytes a place: how far off its whole outline, how far off what bears on the ground (each as `OFF` has it); two empty.
    pub outline: Vec<u8>,
}
/// Its corners, three a triangle, as it stands landed, its way in so far open: over the ground it stands on.
fn standing((craft, ship): (Craft, &Model), open: f64) -> Vec<[f64; 3]> {
    let at = |c: &[f32]| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])];
    let mut all: Vec<[f64; 3]> = in_one(ship, open * ramp_down(STANDS), 0.0, 0.0, 0.0).chunks_exact(STRIDE).map(at).collect();
    for m in &ship.moved {
        // (Its wings in, its landing gear out.)
        let place = place_of(m.what, [0.0, 1.0, open, 0.0, 0.0]);
        all.extend(m.data.chunks_exact(STRIDE).map(|c| put(&place, at(c))));
    }
    // (Its middle is `stands` over the ground, and `over` its own frame's.)
    let shape = &craft.spec().shape;
    all.iter_mut().for_each(|p| p[1] += shape.stands - shape.over);
    all
}
/// How high the lowest of it is over each place; infinity where there is nothing.
fn under(corners: &[[f64; 3]], from: [f64; 2], cell: f64) -> Vec<f64> {
    let mut low = vec![f64::INFINITY; WIDE * LONG];
    let on = |p: [f64; 3]| [(p[0] - from[0]) / cell, p[1], (p[2] - from[1]) / cell];
    let mut lies = |x: usize, z: usize, y: f64| {
        if x < WIDE && z < LONG {
            let was = &mut low[z * WIDE + x];
            *was = was.min(y);
        }
    };
    for t in corners.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| on(t[k]));
        for p in [a, b, c] {
            lies(p[0] as usize, p[2] as usize, p[1]);
        }
        let area = (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2]);
        if area.abs() < 1e-9 {
            continue;
        }
        let ends = |k: usize| (a[k].min(b[k]).min(c[k]).max(0.0) as usize, a[k].max(b[k]).max(c[k]).max(0.0) as usize);
        let ((x0, x1), (z0, z1)) = (ends(0), ends(2));
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (dx, dz) = (x as f64 + 0.5 - a[0], z as f64 + 0.5 - a[2]);
                let v = (dx * (c[2] - a[2]) - (c[0] - a[0]) * dz) / area;
                let w = ((b[0] - a[0]) * dz - dx * (b[2] - a[2])) / area;
                if v >= 0.0 && w >= 0.0 && v + w <= 1.0 {
                    lies(x, z, a[1] + v * (b[1] - a[1]) + w * (c[1] - a[1]));
                }
            }
        }
    }
    low
}
/// Each place as low as the lowest beside it: what stands right by its wall is under it, and no seam lets a blade up.
fn wider(low: &[f64]) -> Vec<f64> {
    let round = |k: usize| {
        let (x, z) = (k % WIDE, k / WIDE);
        (z.saturating_sub(1)..=(z + 1).min(LONG - 1)).flat_map(move |z| (x.saturating_sub(1)..=(x + 1).min(WIDE - 1)).map(move |x| z * WIDE + x))
    };
    (0..low.len()).map(|k| round(k).map(|n| low[n]).fold(f64::INFINITY, f64::min)).collect()
}
/// For each place, how far to the nearest that is one of `these`, in places, and which way that is (two sweeps, each place handing on the nearest it knows).
fn nearest(these: impl Fn(usize) -> bool) -> Vec<[f64; 2]> {
    const FAR: [f64; 2] = [1e6, 1e6];
    let mut to: Vec<[f64; 2]> = (0..WIDE * LONG).map(|k| if these(k) { [0.0; 2] } else { FAR }).collect();
    let mut look = |x: usize, z: usize, dx: isize, dz: isize| {
        let (Some(nx), Some(nz)) = (x.checked_add_signed(dx), z.checked_add_signed(dz)) else { return };
        if nx >= WIDE || nz >= LONG {
            return;
        }
        let n = to[nz * WIDE + nx];
        let by = [n[0] + dx as f64, n[1] + dz as f64];
        let own = &mut to[z * WIDE + x];
        if by[0].hypot(by[1]) < own[0].hypot(own[1]) {
            *own = by;
        }
    };
    for z in 0..LONG {
        for x in 0..WIDE {
            [(-1, 0), (0, -1), (-1, -1), (1, -1)].iter().for_each(|&(dx, dz)| look(x, z, dx, dz));
        }
        (0..WIDE).rev().for_each(|x| look(x, z, 1, 0));
    }
    for z in (0..LONG).rev() {
        for x in (0..WIDE).rev() {
            [(1, 0), (0, 1), (1, 1), (-1, 1)].iter().for_each(|&(dx, dz)| look(x, z, dx, dz));
        }
        (0..WIDE).for_each(|x| look(x, z, -1, 0));
    }
    to
}
fn told(low: &[f64], cell: f64) -> Vec<u8> {
    let (into, out) = (nearest(|k| low[k] < SIDE), nearest(|k| low[k] >= SIDE));
    let mut all = Vec::with_capacity(4 * low.len());
    for k in 0..low.len() {
        // (Outside, away from the nearest of it; under it, toward the nearest outside.)
        let ([x, z], side) = if low[k] < SIDE { (out[k], -1.0) } else { (into[k].map(|v| -v), 1.0) };
        let far = x.hypot(z).max(1e-9);
        let high = if low[k].is_finite() { (((low[k] - LOW) / FINE).floor()).clamp(0.0, 255.0) as u8 } else { NOTHING };
        let byte = |v: f64| (128.0 + v).round().clamp(0.0, 255.0) as u8;
        all.extend([high, byte(side * (far - 0.5) * cell / OFF), byte(127.0 * x / far), byte(127.0 * z / far)]);
    }
    all
}
/// How far outside of the nearest place it bears on a place is, m; within it, less than 0.
fn bears(marks: &[[f64; 4]], [x, z]: [f64; 2]) -> f64 {
    let off = |m: &[f64; 4]| {
        let round = CORNERS.min(0.9 * m[2]).min(0.9 * m[3]);
        let [a, b] = [(x - m[0]).abs() - m[2] + round, (z - m[1]).abs() - m[3] + round];
        a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - round
    };
    marks.iter().map(off).fold(f64::INFINITY, f64::min)
}
/// How far each place is from the nearest that is not as it is, m, as a byte: more than 128 outside of `these`.
fn off(these: impl Fn(usize) -> bool, cell: f64) -> Vec<u8> {
    let (into, out) = (nearest(&these), nearest(|k| !these(k)));
    let far = |to: [f64; 2], side: f64| (128.0 + side * (to[0].hypot(to[1]) - 0.5) * cell / OFF).round().clamp(0.0, 255.0) as u8;
    (0..WIDE * LONG).map(|k| if these(k) { far(out[k], -1.0) } else { far(into[k], 1.0) }).collect()
}
/// A ship's, by its model at any level of detail.
pub fn sole(craft: Craft, ship: &Model) -> Sole {
    let stands = [0.0, 1.0].map(|open| standing((craft, ship), open));
    let ends = |k: usize| stands.iter().flatten().map(|p| p[k]).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
    let ((x0, x1), (z0, z1)) = (ends(0), ends(2));
    let cell = ((x1 - x0 + 2.0 * ROUND) / WIDE as f64).max((z1 - z0 + 2.0 * ROUND) / LONG as f64);
    let from = [0.5 * (x0 + x1 - cell * WIDE as f64), 0.5 * (z0 + z1 - cell * LONG as f64)];
    let shut = under(&stands[0], from, cell);
    let place = |k: usize| [from[0] + ((k % WIDE) as f64 + 0.5) * cell, from[1] + ((k / WIDE) as f64 + 0.5) * cell];
    let whole = off(|k| shut[k].is_finite(), cell);
    let outline = whole.iter().enumerate().flat_map(|(k, a)| [*a, (128.0 + bears(craft.spec().marks, place(k)) / OFF).round().clamp(0.0, 255.0) as u8, 0, 0]).collect();
    let layers = stands.map(|c| told(&wider(&under(&c, from, cell)), cell));
    Sole { from, cell, layers, outline }
}
impl Sole {
    /// At a place of the ship's own frame, its way in shut or open: how high its underside is, m over the ground (none: nothing is over it); how far outside its outline, m (under 0, under it); out.
    pub fn at(&self, [x, z]: [f64; 2], open: bool) -> (Option<f64>, f64, [f64; 2]) {
        let place = [(x - self.from[0]) / self.cell, (z - self.from[1]) / self.cell];
        if place[0] < 0.0 || place[1] < 0.0 || place[0] >= WIDE as f64 || place[1] >= LONG as f64 {
            return (None, ROUND, [0.0; 2]);
        }
        let k = 4 * (place[1] as usize * WIDE + place[0] as usize);
        let b = &self.layers[usize::from(open)][k..k + 4];
        ((b[0] != NOTHING).then(|| f64::from(b[0]) * FINE + LOW), (f64::from(b[1]) - 128.0) * OFF, [b[2], b[3]].map(|v| (f64::from(v) - 128.0) / 127.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::craft::ALL;

    /// Each ship stands on the ground, somewhere and not under it; has something over every place its rooms are over; nothing is over the ground beside it; its way in, open, lies lower than shut.
    #[test]
    fn each_ship_has_its_sole_by_its_model() {
        for craft in ALL {
            let s = sole(craft, &(craft.spec().model)(3));
            let all = |open: bool| (0..WIDE * LONG).map(move |k| ([k % WIDE, k / WIDE], open));
            let place = |[x, z]: [usize; 2]| [s.from[0] + (x as f64 + 0.5) * s.cell, s.from[1] + (z as f64 + 0.5) * s.cell];
            let lowest = all(false).filter_map(|(p, o)| s.at(place(p), o).0).fold(f64::INFINITY, f64::min);
            assert!((-0.15..0.06).contains(&lowest), "{craft:?} stands {lowest} m over the ground");
            let rests = |open: bool| all(open).filter(|(p, o)| s.at(place(*p), *o).0.is_some_and(|h| h < 0.12)).count();
            assert!(rests(true) > rests(false), "{craft:?}: its way in lies on the ground");
            for (p, open) in all(false).chain(all(true)) {
                let (high, off, out) = s.at(place(p), open);
                assert!((high.is_some_and(|h| h < SIDE)) == (off < 0.0), "{craft:?} at {:?}: {high:?}, {off}", place(p));
                assert!(off.abs() > 1.4 || (out[0].hypot(out[1]) - 1.0).abs() < 0.02, "{craft:?} at {:?}: {out:?}", place(p));
            }
            assert!(s.at([0.0, 0.0], false).0.is_some_and(|h| h < 1.0) && s.at([30.0, 0.0], false).0.is_none());
        }
    }
    /// Out is away from it: a step that way is less under it, or farther from it.
    #[test]
    fn out_is_away_from_it() {
        let s = sole(ALL[0], &(ALL[0].spec().model)(3));
        for z in [-3.0, -1.0, 0.0, 2.0, 3.0] {
            for x in [-2.6, -2.2, -1.0, 1.0, 2.2, 2.6] {
                let (_, off, out) = s.at([x, z], false);
                let (_, then, _) = s.at([x + 0.4 * out[0], z + 0.4 * out[1]], false);
                assert!(then > off || off > 1.4, "at {x}, {z}: {off} then {then}");
            }
        }
    }
    /// The marks each ship leaves are where it bears on the ground: all of them under it, within a hand of the ground somewhere in each; nothing of it on the ground is far from one.
    #[test]
    fn its_marks_are_where_it_bears() {
        for craft in ALL {
            let s = sole(craft, &(craft.spec().model)(2));
            let marks = craft.spec().marks;
            assert!(!marks.is_empty(), "{craft:?} leaves no mark");
            for m in marks {
                assert!(s.at([m[0], m[1]], false).0.is_some_and(|h| h < 0.15), "{craft:?}: {m:?} is over nothing: {:?}", s.at([m[0], m[1]], false));
            }
            for k in 0..WIDE * LONG {
                let p = [s.from[0] + ((k % WIDE) as f64 + 0.5) * s.cell, s.from[1] + ((k / WIDE) as f64 + 0.5) * s.cell];
                if s.at(p, false).0.is_some_and(|h| h < 0.015) {
                    let by = |m: &[f64; 4]| ((p[0] - m[0]).abs() - m[2]).max((p[1] - m[1]).abs() - m[3]);
                    assert!(marks.iter().any(|m| by(m) < 0.5), "{craft:?} bears on the ground at {p:?}, far from its marks");
                }
            }
        }
    }
    /// Each ship's outline as a hologram draws it goes round it as it is: each corner, and each side's middle, by its edge.
    #[test]
    fn its_outline_goes_round_it() {
        for craft in ALL {
            let (s, outline) = (sole(craft, &(craft.spec().model)(2)), craft.spec().outline);
            assert!((3..=16).contains(&outline.len()));
            for (k, a) in outline.iter().enumerate() {
                let b = outline[(k + 1) % outline.len()];
                for [right, ahead] in [*a, [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]] {
                    let place = [(-right - s.from[0]) / s.cell, (ahead - s.from[1]) / s.cell].map(|v| v.max(0.0) as usize);
                    let off = (f64::from(s.outline[4 * (place[1] * WIDE + place[0])]) - 128.0) * OFF;
                    assert!(off.abs() < 0.7, "{craft:?} at {right}, {ahead}: {off} m off its edge");
                }
            }
        }
    }
    /// Its picture, to look at: `STARGATE_SOLE=<folder>`.
    #[test]
    fn its_picture() {
        let Ok(to) = std::env::var("STARGATE_SOLE") else { return };
        for craft in ALL {
            let s = sole(craft, &(craft.spec().model)(1));
            for (k, l) in s.layers.iter().enumerate() {
                let mut file = format!("P5\n{WIDE} {LONG}\n255\n").into_bytes();
                file.extend(l.chunks_exact(4).map(|c| c[0]));
                std::fs::write(format!("{to}/{}{k}.pgm", craft.spec().key), file).expect("written");
            }
            for (k, name) in ["whole", "bears"].into_iter().enumerate() {
                let mut file = format!("P5\n{WIDE} {LONG}\n255\n").into_bytes();
                file.extend(s.outline.chunks_exact(4).map(|c| c[k]));
                std::fs::write(format!("{to}/{}-{name}.pgm", craft.spec().key), file).expect("written");
            }
            println!("{craft:?}: from {:?}, {} m a place", s.from, s.cell);
        }
    }
}
