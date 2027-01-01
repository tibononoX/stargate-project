//! A few of a world's caves, for who lists its places (a ship's glass, the star map): a world has one in some square kilometres of its hollow ground, far too many to find
//! them all. They are looked for round a few places far from one another: its gate, the sides of its great shield volcanoes, its rainy limestone. For a job's thread.
use std::sync::Arc;

use super::{RAIN, Site, cells_round, holds, limestone};
use crate::map::fire::across_at;
use crate::map::ways::{V3, angle, unit};
use crate::worlds::{Ground, Own, Placed};
use base::sums::{length, sin_cos};

/// None is looked for so near another place looked round, radians: some 500 km on the Earth, as the sights of a kind are apart.
const APART: f64 = 0.08;
/// Round so many of its volcanoes at the most, each at so many places about its side.
const SHIELDS: usize = 4;
const SIDES: usize = 6;
/// Its map's cells are gone through so many at a time, so that those taken lie all over it. (A prime: it comes to each of them.)
const STRIDE: usize = 7_919;
/// So high over the sea at the least, m.
const DRY: f64 = 5.0;
/// A cave is looked for so far round each, m, or up to twice as far where the squares' corners lie.
const ROUND: f64 = 3_000.0;

/// Where a world's few caves are looked for, ways of the gate's land's frame: `first` (its gate, if it has one), then those far from one another, `most` in all.
pub fn starts(p: &Placed, first: Option<V3>, most: usize) -> Vec<V3> {
    let m = &p.mapped;
    let mut all: Vec<V3> = first.map(|d| p.globe.to_map(d)).into_iter().collect();
    let apart = |all: &[V3], q: V3| all.iter().all(|a| angle(*a, q) > APART);
    let dry = |q: V3| p.high(p.globe.from_map(q)) > p.globe.land[0] + DRY;
    let wet = m.map.kit.no_water < 0.5;
    // (Half way down its side, past its crater: that its lava is young enough is for `holds` to say.)
    let side = |v: &crate::map::volcanoes::Volcano| 0.55 * (v.wide + v.crater);
    let mut shields: Vec<_> = m.plan.volcanoes.iter().filter(|v| holds(v, side(v), wet)).collect();
    shields.sort_by(|a, b| b.wide.total_cmp(&a.wide));
    let mut left = SHIELDS;
    for v in shields {
        if left == 0 || all.len() >= most {
            break;
        }
        let ((east, north), (off, by)) = (across_at(v.at), sin_cos(side(v)));
        let about = (0..SIDES).map(|k| {
            let (s, c) = sin_cos(core::f64::consts::TAU * k as f64 / SIDES as f64);
            unit(core::array::from_fn(|i| v.at[i] * by + (east[i] * c + north[i] * s) * off))
        });
        if let Some(q) = about.into_iter().find(|q| dry(*q)).filter(|q| apart(&all, *q)) {
            all.push(q);
            left -= 1;
        }
    }
    let ways = &m.planes.grid.ways;
    let many = if limestone(m) { ways.len() } else { 0 };
    for c in (0..many).map(|k| (k * STRIDE + m.facts.seed as usize) % many) {
        if all.len() >= most {
            break;
        }
        let (high, rain) = (f64::from(m.map.cells[4 * c]), f64::from(m.map.cells[4 * c + 2]));
        if high > DRY && rain > RAIN && apart(&all, ways[c]) && dry(ways[c]) {
            all.push(ways[c]);
        }
    }
    all.into_iter().map(|q| p.globe.from_map(q)).collect()
}

/// The cave nearest a way of the gate's land's frame, or about: that of the nearest square that has one. None: no more wanted; none in it: there is none near.
pub fn nearest(p: &Placed, d: V3, still: &dyn Fn() -> bool, (ground, own): (&mut Ground, &mut Own)) -> Option<Option<Arc<Site>>> {
    let (radius, mut cells) = (p.globe.radius, Vec::new());
    cells_round(p, d, ROUND, &mut cells);
    let off = |c: &super::Cell| length(core::array::from_fn::<f64, 3, _>(|k| p.globe.from_map(c.way([0.5, 0.5], radius))[k] - d[k]));
    cells.sort_by(|a, b| off(a).total_cmp(&off(b)));
    for c in cells {
        if !still() {
            return None;
        }
        if let Some(site) = p.cave(c, ground, own) {
            return Some(Some(site));
        }
    }
    Some(None)
}
