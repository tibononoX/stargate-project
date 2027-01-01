//! A cave drawn flat, to look at (docs/rust-plan/27-caves.md, C1): for each seed its plan (the lighter, the more room; its blocks dark), its side along its
//! middle, and five cuts across it. A plain picture (PPM) of all of them, one under another.
//!   cave_plan <into.ppm> <pull, m/s²> <how deep its roof fell in, 0 a hillside> <seed>...
use std::error::Error;

use forms::caves::sheets::Hollowed;
use forms::caves::tube::{Mouth, Tube};

const WIDE: usize = 1500;
const PLAN: usize = 260;
const SIDE: usize = 130;
const CUTS: usize = 130;
const ROCK: [u8; 3] = [58, 50, 46];

struct Picture(Vec<[u8; 3]>);
impl Picture {
    fn put(&mut self, x: usize, y: usize, c: [u8; 3]) {
        if let Some(p) = self.0.get_mut(y * WIDE + x) {
            *p = c;
        }
    }
}
fn drawn(p: &mut Picture, top: usize, t: &Tube) {
    let ends = |k: usize| t.line.at.iter().map(|a| a[k]).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
    let ((x0, x1), scale) = (ends(0), (WIDE as f64 - 20.0) / (t.line.long() + 10.0));
    let mid = (x0 + x1) / 2.0;
    for y in 0..PLAN {
        for x in 0..WIDE {
            let at = [mid + (y as f64 - PLAN as f64 / 2.0) / scale, (x as f64 - 10.0) / scale - 5.0];
            let c = t.at(at).map_or(ROCK, |a| {
                let v = (70.0 + 185.0 * (a.room() / (1.4 * t.high)).min(1.0)) as u8;
                let on = t.blocks.iter().any(|b| base::sums::length([b.at[0] - at[0], b.at[1] - at[1]]) < b.wide / 2.0);
                if on { [120, 60, 30] } else if a.room() > 2.0 * t.high { [150, 200, 255] } else { [v, v, (f64::from(v) * 0.85) as u8] }
            });
            p.put(x, top + y, c);
        }
    }
    let cut = |p: &mut Picture, (left, wide, foot, high): (usize, usize, f64, usize), at: &dyn Fn(f64) -> ([f64; 2], f64)| {
        for x in 0..wide {
            let (place, base) = at(x as f64);
            for y in 0..high {
                let h = (high as f64 * 0.8 - y as f64) / foot + base;
                let c = t.at(place).map_or(ROCK, |a| if h > a.floor && h < a.roof { [225, 215, 190] } else { ROCK });
                p.put(left + x, top + if high == SIDE && foot == scale { PLAN } else { PLAN + SIDE } + y, c);
            }
        }
    };
    cut(p, (0, WIDE, scale, SIDE), &|x| (t.line.place([(x - 10.0) / scale - 5.0, 0.0]), 0.0));
    let near = (CUTS as f64 * 0.7 / t.high).min(280.0 / (2.6 * t.half)) + 1e-6;
    for k in 0..5 {
        let s = t.line.long() * (0.04 + 0.21 * k as f64);
        let base = t.at(t.line.place([s, 0.0])).map_or(0.0, |a| a.floor);
        cut(p, (k * 300, 290, near, CUTS), &|x| (t.line.place([s, (x - 145.0) / near]), base));
    }
}
fn main() -> Result<(), Box<dyn Error>> {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let [into, pull, deep, seeds @ ..] = &all[..] else { return Err("cave_plan <into.ppm> <pull> <deep> <seed>...".into()) };
    let (deep, high) = (deep.parse()?, PLAN + SIDE + CUTS + 14);
    let mut p = Picture(vec![[255; 3]; WIDE * high * seeds.len()]);
    for (k, seed) in seeds.iter().enumerate() {
        let t = Tube::new(seed.parse()?, pull.parse()?, if deep > 0.0 { Mouth::Fallen { deep, leans: [0.0; 2] } } else { Mouth::Hillside { face: 11.0, aside: 0.0 } });
        println!("{seed}: {:.1} m wide, {:.1} high, {:.0} long, {} blocks", 2.0 * t.half, t.high, t.line.long(), t.blocks.len());
        drawn(&mut p, k * high, &t);
    }
    let mut bytes = format!("P6 {WIDE} {} 255\n", high * seeds.len()).into_bytes();
    bytes.extend(p.0.iter().flatten());
    Ok(std::fs::write(into, bytes)?)
}
