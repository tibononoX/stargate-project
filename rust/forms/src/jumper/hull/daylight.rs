//! How much of the day's light reaches a place on one of the hull's flat ends past what runs on beyond it (today's `ships/jumper.ts` `daylight`):
//! the share of what comes from all round before it, the ground's a third as strong as the sky's, that the walls don't hide; a little comes back
//! off them. Today's keeps what it worked out by a place's ten-thousandths: the first place asked at each is the answer of all there, here too.
use super::super::mesh::{add, cross, mul, unit};
use super::super::relief::sign;
use super::super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::{length, round, sqrt};
use std::cell::RefCell;
use std::collections::HashMap;

/// A wall that runs on past the end, straight along the hull: a line round the hull's section (across and up, m), and where it ends so high up (z).
pub struct Screen<'a> {
    pub line: Vec<P2>,
    pub end: Box<dyn Fn(f64) -> f64 + 'a>,
}
/// The light on an end: its way out; where a place on it is across and up; how far along the hull it is so high up; the walls before it.
pub struct Daylight<'a> {
    ways: Vec<(V3, f64)>,
    all: f64,
    sign: f64,
    place: Box<dyn Fn(f64, f64) -> P2 + 'a>,
    at: Box<dyn Fn(f64) -> f64 + 'a>,
    parts: Vec<(P2, P2, usize)>,
    walls: Vec<Screen<'a>>,
    known: RefCell<HashMap<u64, f64>>,
}
const WAYS: usize = 64;
impl<'a> Daylight<'a> {
    pub fn new(out: V3, place: impl Fn(f64, f64) -> P2 + 'a, at: impl Fn(f64) -> f64 + 'a, walls: Vec<Screen<'a>>) -> Daylight<'a> {
        let rise = unit(cross([1.0, 0.0, 0.0], out));
        // (Ways spread evenly as light falls on it.)
        let ways: Vec<(V3, f64)> = (0..WAYS)
            .map(|k| {
                let (r, a) = (sqrt((k as f64 + 0.5) / WAYS as f64), k as f64 * 2.399963);
                let d = add(add([r * cos(a), 0.0, 0.0], mul(rise, r * sin(a))), mul(out, sqrt(1.0 - r * r)));
                (d, if d[1] > 0.0 { 1.0 } else { 0.35 })
            })
            .collect();
        let all = ways.iter().fold(0.0, |m, w| m + w.1);
        let parts = walls.iter().enumerate().flat_map(|(w, s)| s.line.windows(2).map(move |l| (l[0], l[1], w))).collect();
        Daylight { ways, all, sign: sign(out[2]), place: Box::new(place), at: Box::new(at), parts, walls, known: RefCell::default() }
    }
    /// How much of it reaches a place, 0.14 to 1.
    pub fn lit(&self, x: f64, v: f64) -> f64 {
        let key = (round(x.abs() * 1e4) * 1e6 + round(v * 1e4) + 0.0).to_bits();
        if let Some(had) = self.known.borrow().get(&key) {
            return *had;
        }
        // (From a centimetre in off the walls' own feet.)
        let [px, py] = (self.place)(x.abs(), v);
        let l = length([px, py - 1.4]);
        let l = if l == 0.0 { 1.0 } else { l };
        let (x0, y0) = (px - (0.01 * px) / l, py - (0.01 * (py - 1.4)) / l);
        let z0 = (self.at)(y0);
        let mut seen = 0.0;
        for (d, bright) in &self.ways {
            let hidden = self.parts.iter().any(|&(a, b, wall)| {
                // (Hidden where the way crosses a wall before that ends: the wall's ends either side of the way, and the crossing ahead on it.)
                let (pa, pb) = (d[0] * (a[1] - y0) - d[1] * (a[0] - x0), d[0] * (b[1] - y0) - d[1] * (b[0] - x0));
                if (pa > 0.0) == (pb > 0.0) {
                    return false;
                }
                let k = pa / (pa - pb);
                let (cx, cy) = (a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k);
                let t = if d[0].abs() > d[1].abs() { (cx - x0) / d[0] } else { (cy - y0) / d[1] };
                t > 0.0 && self.sign * ((self.walls[wall].end)(cy) - z0 - t * d[2]) > 0.0
            });
            if !hidden {
                seen += bright;
            }
        }
        let lit = 0.14 + (0.86 * seen) / self.all;
        self.known.borrow_mut().insert(key, lit);
        lit
    }
}
