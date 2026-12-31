//! The picture the light meshes wear: at each dot which way the fine cloth looks beside the light mesh, how open to the sky it is, how worn.
use std::thread::scope;

use crate::atlas::{ROOM, SIDE};
use crate::look::{Plane, DEEP};
use crate::sewn::Sampled;
use crate::sheet::{Sheet, frame, leaning, told_in, ways};
use crate::v::{P, Q, add_k, dot, scale, sub, unit};

/// A dot of the picture on somebody: where it is, which way it looks, which way the light mesh has it, how shut in by what lies on it, how worn.
struct Dot {
    to: u32,
    at: P,
    out: P,
    told: P,
    open: f32,
    tone: f32,
}
/// How little of the way out of the light mesh the cloth's own keeps.
const LEANS: f32 = 0.4;
/// Every dot of a sheet, its lower left corner at `from`, so many dots a metre.
fn dots(s: &Sheet, from: Q, each: f32) -> Vec<Dot> {
    let [lo, hi] = s.ends();
    let found = Sampled::of(&s.flat);
    let (w, h) = (((hi[0] - lo[0]) * each).ceil() as i32 + ROOM as i32, ((hi[1] - lo[1]) * each).ceil() as i32 + ROOM as i32);
    let one = |x: i32, y: i32| {
        let q = [lo[0] + (x as f32 + 0.5) / each, lo[1] + (y as f32 + 0.5) / each];
        let (t, by) = found.find(q)?;
        // (Off the sheet: the nearest place of it, for a few dots round it.)
        let on: Q = std::array::from_fn(|k| (0..3).map(|j| s.flat.at[t[j] as usize][k] * by[j]).sum());
        if (on[0] - q[0]).hypot(on[1] - q[1]) > (ROOM as f32 - 0.5) / each {
            return None;
        }
        let (at, out) = (s.on)(on);
        let d = 0.35 / each;
        let high = |dx: f32, dy: f32| (s.tells)([on[0] + dx, on[1] + dy]).high;
        let lean = [(high(d, 0.0) - high(-d, 0.0)) / (2.0 * d), (high(0.0, d) - high(0.0, -d)) / (2.0 * d)];
        let two = ways(t.map(|i| s.at[i as usize]), t.map(|i| s.flat.at[i as usize]));
        let out = leaning(out, two, lean);
        let n = unit((0..3).fold([0.0; 3], |v, k| add_k(v, s.out[t[k] as usize], by[k])));
        // (Within a fold that lies over itself the cloth looks back in, where the light mesh has no fold: there, no more than well aside.)
        let c = dot(out, n);
        let out = if c < LEANS { add_k(scale(unit(add_k(out, n, -c)), (1.0 - LEANS * LEANS).sqrt()), n, LEANS) } else { out };
        let told = (s.tells)(on);
        let to = (from[1] as usize as i32 + y) as usize * SIDE + (from[0] as usize as i32 + x) as usize;
        // (Where it is seen: on the light mesh, or over it.)
        let light = (0..3).fold([0.0; 3], |v, k| add_k(v, s.at[t[k] as usize], by[k]));
        let over = dot(sub(at, light), n) + told.high;
        Some(Dot { to: to as u32, at: add_k(light, n, over.max(0.0) + 0.002), out, told: told_in(frame(n, two), out), open: told.open, tone: told.tone })
    };
    (-(ROOM as i32) + 1..h - 1).flat_map(|y| (-(ROOM as i32) + 1..w - 1).filter_map(move |x| Some((x, y))).collect::<Vec<_>>()).filter_map(|(x, y)| one(x, y)).collect()
}
/// So many ways light comes from, evenly all round.
const WAYS: usize = 96;
/// What shuts a place in is no farther than this, m: his arm is not always beside him.
const NEAR: f32 = 0.09;
/// How open each place is: `solid` is all that can be in the way.
fn opened(dots: &[Dot], solid: &Solid, middle: P) -> Vec<f32> {
    let ways: Vec<P> = (0..WAYS)
        .map(|i| {
            let y = 1.0 - (2 * i + 1) as f32 / WAYS as f32;
            let (r, a) = ((1.0 - y * y).sqrt(), i as f32 * 2.399_963);
            [r * a.cos(), y, r * a.sin()]
        })
        .collect();
    let part = |ways: &[P]| {
        let mut sums = vec![[0.0f32; 2]; dots.len()];
        for way in ways {
            let plane = Plane::of(*way, middle, 0.0016, 1400, 1400);
            let mut deep = vec![DEEP; 1400 * 1400];
            for (at, triangles) in solid {
                for t in *triangles {
                    plane.cover(t.map(|i| at[i as usize]), |i, d, _| deep[i] = deep[i].min(d));
                }
            }
            for (d, s) in dots.iter().zip(&mut sums) {
                let c = dot(d.out, *way);
                if c <= 0.02 {
                    continue;
                }
                let q = plane.put(add_k(d.at, d.out, 0.0025));
                let (x, y) = (q[0] as i32, q[1] as i32);
                let there = if (0..1400).contains(&x) && (0..1400).contains(&y) { deep[y as usize * 1400 + x as usize] } else { DEEP };
                let shut = there < q[2] - 0.002 && there > q[2] - NEAR;
                s[0] += if shut { 0.0 } else { c };
                s[1] += c;
            }
        }
        sums
    };
    let all: Vec<Vec<[f32; 2]>> = scope(|s| ways.chunks(WAYS / 6).map(|w| s.spawn(move || part(w))).collect::<Vec<_>>().into_iter().map(|h| h.join().expect("its shade")).collect());
    (0..dots.len()).map(|i| all.iter().fold([0.0; 2], |s, p| [s[0] + p[i][0], s[1] + p[i][1]])).map(|[a, b]| a / b.max(1e-6)).collect()
}
/// All that can be in the way of the light, as triangles in the air.
pub type Solid<'a> = Vec<(&'a [P], &'a [[u32; 3]])>;
/// How open a sheet's own corners are among these.
pub fn corners(sheets: &[&Sheet], solid: &Solid, middle: P) -> Vec<Vec<f32>> {
    let dots: Vec<Dot> = sheets.iter().flat_map(|s| s.at.iter().zip(&s.out).map(|(at, out)| Dot { to: 0, at: *at, out: *out, told: *out, open: 1.0, tone: 0.0 })).collect();
    let mut open = opened(&dots, solid, middle).into_iter();
    sheets.iter().map(|s| open.by_ref().take(s.at.len()).collect()).collect()
}
/// The picture: four numbers a dot (which way: two; how open; how worn), rows from the bottom as the sheets have them. Each sheet is among the solids `which` tells.
pub fn picture(sheets: &[&Sheet], at: &[Q], each: f32, solids: &[Solid], which: &[usize], middle: P) -> Vec<u8> {
    let mut of: Vec<Vec<Dot>> = Vec::new();
    let order: Vec<usize> = (0..sheets.len()).collect();
    for some in order.chunks(6) {
        of.extend(scope(|s| some.iter().map(|i| s.spawn(move || dots(sheets[*i], at[*i], each))).collect::<Vec<_>>().into_iter().map(|h| h.join().expect("a sheet")).collect::<Vec<_>>()));
    }
    let mut open = Vec::new();
    let mut dots: Vec<Dot> = Vec::new();
    let mut of: Vec<(usize, Vec<Dot>)> = which.iter().copied().zip(of).collect();
    for (k, solid) in solids.iter().enumerate() {
        let some: Vec<Dot> = of.iter_mut().filter(|o| o.0 == k).flat_map(|o| std::mem::take(&mut o.1)).collect();
        open.extend(opened(&some, solid, middle));
        dots.extend(some);
    }
    let mut out = [128u8, 128, 255, 77].repeat(SIDE * SIDE);
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    for (d, o) in dots.iter().zip(open) {
        // (What looks away from the light mesh by more than it can tell is held at its edge.)
        let n = if d.told[2] < 0.15 { unit([d.told[0], d.told[1], 0.15]) } else { d.told };
        let i = d.to as usize * 4;
        out[i..i + 4].copy_from_slice(&[byte(n[0] * 0.5 + 0.5), byte(n[1] * 0.5 + 0.5), byte(o * d.open), byte(d.tone)]);
    }
    out
}
/// What the picture says at a place of it: which way, how open, how worn (evened between its dots).
pub fn read(picture: &[u8], q: Q) -> (P, f32, f32) {
    let (x, y) = ((q[0] - 0.5).max(0.0), (q[1] - 0.5).max(0.0));
    let (i, j) = ((x as usize).min(SIDE - 2), (y as usize).min(SIDE - 2));
    let (fx, fy) = (x - i as f32, y - j as f32);
    let v: [f32; 4] = std::array::from_fn(|k| {
        let p = |a: usize, b: usize| f32::from(picture[((j + b) * SIDE + i + a) * 4 + k]) / 255.0;
        (p(0, 0) * (1.0 - fx) + p(1, 0) * fx) * (1.0 - fy) + (p(0, 1) * (1.0 - fx) + p(1, 1) * fx) * fy
    });
    let [a, b] = [v[0] * 2.0 - 1.0, v[1] * 2.0 - 1.0];
    (scale([a, b, (1.0 - a * a - b * b).max(0.0).sqrt()], 1.0), v[2], v[3])
}
