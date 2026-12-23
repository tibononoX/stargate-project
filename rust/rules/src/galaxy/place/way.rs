//! The way a wormhole goes through the galaxy, from the gate one leaves to the place dialled (today's `wormholeWay`, `lib/galaxy/system.ts`;
//! the owner's request, 2026-12-12: it follows the lines the address draws). Its three lines cross at the destination, and none of them starts
//! at that gate: the one that runs the closest to the way there is taken, joined, then followed to the end. All of it is worked out in
//! subspace, where the lines are straight: in the galaxy they wind with the arms.
use base::sums::{exp, sinh};

use super::*;

/// How much of a wormhole's way goes by before it is wholly on its line: the gate left is nowhere near one, mostly.
pub const JOINS: f64 = 0.55;
/// The lines two of an address's three sheets meet along.
const LINES: [[usize; 2]; 3] = [[0, 1], [1, 2], [0, 2]];
/// The way's points are no further apart than this, light years, or a two-hundredth of a short way.
const APART: f64 = 250.0;

fn value_at(table: &[f64], share: f64) -> f64 {
    let x = share.max(0.0).min(1.0) * (table.len() - 1) as f64;
    let i = (table.len() - 2).min(x.floor() as usize);
    table[i] + (table[i + 1] - table[i]) * (x - i as f64)
}
fn below(z: f64) -> f64 {
    LAYERS.iter().fold(0.0, |sum, (s, h)| sum + (s * (1.0 + tanh(z / 2.0 / h))) / 2.0)
}

impl Galaxy {
    fn tables(&self) -> [&[f64]; 3] {
        let (fars, rest) = self.chart[DELAYS..].split_at(SPREADS[0]);
        let (rounds, highs) = rest.split_at(SPREADS[1]);
        [fars, rounds, &highs[..SPREADS[2]]]
    }
    /// A place in subspace.
    fn subspace_of(&self, [x, y, z]: V3) -> V3 {
        let [fars, rounds, highs] = self.tables();
        let r = (RADIUS * 0.9999).min(length([x, y]));
        let far = exp(value_at(fars, value_at(&self.within, r / RADIUS) / self.all));
        let angle = atan2(y, x);
        let even = angle + (arm_share(r) / 4.0) * sin(4.0 * (angle - arm_angle(r)));
        let turned = even - 2.0 * PI * ((even + PI) / (2.0 * PI)).floor();
        let a = value_at(rounds, (turned + PI) / (2.0 * PI));
        [far * cos(a), far * sin(a), far * sinh(value_at(highs, below(z)))]
    }
    fn out_of_subspace(&self, s: V3) -> V3 {
        let far = length([s[0], s[1]]);
        let far = if far == 0.0 { 1e-9 } else { far };
        self.spread(far, atan2(s[1], s[0]), s[2] / far)
    }
    /// The way from a place to the world of an address: none for what is no address.
    pub fn wormhole_way(&self, from: V3, address: &str) -> Option<Vec<V3>> {
        let address = self.glyphs_of(address)?;
        let ways: [V3; ADDRESS_LENGTH] = core::array::from_fn(|k| direction(address[k]));
        let normals: [V3; 3] = core::array::from_fn(|k| core::array::from_fn(|i| ways[2 * k][i] - ways[2 * k + 1][i]));
        let (start, end) = (self.subspace_of(from), self.met(&address));
        let there: V3 = core::array::from_fn(|i| end[i] - start[i]);
        let (mut along, mut best) = (there, -1.0);
        for [a, b] in LINES {
            let w = cross3(normals[a], normals[b]);
            let long = length(w);
            let far = dot3(w, there) / long;
            if far.abs() > best {
                (along, best) = (w.map(|c| (c / long) * far), far.abs());
            }
        }
        // (From the line's nearest place to the gate left to its end: at first aside of it by as much as that gate is, then less and less.)
        let foot: V3 = core::array::from_fn(|i| end[i] - along[i]);
        let aside: V3 = core::array::from_fn(|i| start[i] - foot[i]);
        let at = |t: f64| {
            let off = power((1.0 - t / JOINS).max(0.0), 3.0);
            self.out_of_subspace(core::array::from_fn(|i| foot[i] + along[i] * t + aside[i] * off))
        };
        let mut way = vec![at(0.0)];
        let mut p = way[0];
        for i in 1..=200 {
            let q = at(f64::from(i) / 200.0);
            go(&at, &mut way, (f64::from(i - 1) / 200.0, p), (f64::from(i) / 200.0, q), 10);
            p = q;
        }
        Some(way)
    }
}
/// The way from one place of it to the next, halved until its points are near enough.
fn go(at: &dyn Fn(f64) -> V3, way: &mut Vec<V3>, (a, p): (f64, V3), (b, q): (f64, V3), deeper: u32) {
    if deeper == 0 || length([p[0] - q[0], p[1] - q[1], p[2] - q[2]]) < APART {
        return way.push(q);
    }
    let m = (a + b) / 2.0;
    let r = at(m);
    go(at, way, (a, p), (m, r), deeper - 1);
    go(at, way, (m, r), (b, q), deeper - 1);
}
