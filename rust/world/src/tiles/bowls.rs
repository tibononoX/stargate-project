//! Its great craters as its rivers know them (rust-plan/24, RW7): those things that fell from its sky dug, which its map lays over its land, and its volcanoes' widest. Its rivers were told by the
//! land without them: one ran level at its plain's height over a bowl 900 m deep, and its water went down to the floor and up again (up to 965 m, 2026-12-29). A river that runs into a crater
//! fills it with what it carries till it runs on over it, as those of the Earth are: here each is only as deep as its map's rivers through it leave it, its ring of hills as it was. One that none
//! runs through is as deep as it was made.
use base::num::V4;

use super::beds::UNDER;
use super::cones::{ByCell, Cones};
use crate::map::MapPlan;
use crate::map::volcanoes::Volcano;
use crate::map::ways::{Grid, V3, angle};

/// Half as wide as this at least, m, is a volcano's great crater: a smaller one that a river runs through holds a lake (`lakes/kinds.rs`).
pub const GREAT: f64 = 12_000.0;
/// So many of those that fell by one of its map's cells at the most, the widest.
pub const MOST: usize = 12;
/// How often their depths are told again, once what the first leaves is known; how near is right, m.
const AGAIN: usize = 3;
const RIGHT: f64 = 2.0;

pub fn is_great(v: &Volcano, radius_km: f64) -> bool {
    v.crater * radius_km * 1000.0 >= GREAT && v.deep > 0.0
}

/// One: as it was made; which of its volcanoes it is on, among its plan's and among its cones, none one that fell.
struct Bowl {
    made: Volcano,
    on: Option<(usize, usize)>,
}
#[derive(Default)]
pub struct Bowls {
    all: Vec<Bowl>,
    by: ByCell,
    /// Its plan's volcanoes and its craters, each only as deep as its rivers leave it; its craters as the rule reads them (`world/rules/tilePlates.wgsl` `volcano`).
    pub volcanoes: Vec<Volcano>,
    pub craters: Vec<Volcano>,
    told: Vec<[V4<f32>; 3]>,
}
/// Eight places along a river: where, how high its line runs there, m, and the level it ends at. Down on that level nothing is asked of land that lies under it without a crater too: the floor of
/// the sea or the lake it ends in. Of a crater in land over it all is: one was left 40 m under the river's end, which ran down into it (world 2500, 63.98 S 160.71 W).
#[derive(Clone, Copy, Default)]
pub struct Line {
    pub ways: [V3; 8],
    pub high: [f64; 8],
    pub least: f64,
}
impl Line {
    /// How low the land may lie at one of its places, that high with no crater, m; none where nothing is asked.
    fn asks(&self, k: usize, top: f64) -> Option<f64> {
        let high = self.high[k];
        (high > self.least + 0.5 || top > self.least).then_some(high + UNDER)
    }
}
impl Bowls {
    pub fn new(plan: &MapPlan, cones: &Cones, grid: &Grid) -> Bowls {
        let fell = plan.craters.iter().map(|v| Bowl { made: *v, on: None });
        let cone = |v: &Volcano| cones.all.iter().position(|c| c.on_map && c.of.at == v.at);
        let great = plan.volcanoes.iter().enumerate().filter(|(_, v)| !v.is_crater() && is_great(v, plan.ground.radius_km));
        let all: Vec<Bowl> = fell.chain(great.filter_map(|(n, v)| Some(Bowl { made: *v, on: Some((n, cone(v)?)) }))).collect();
        Bowls {
            by: ByCell::new(grid, all.iter().map(|b| (b.made.at, b.made.wide)), |a, b| all[b].made.crater.total_cmp(&all[a].made.crater)),
            all,
            volcanoes: plan.volcanoes.clone(),
            craters: plan.craters.clone(),
            told: plan.craters.iter().map(super::lists::told).collect(),
        }
    }
    /// Whether any reaches a cell of its map.
    pub fn any(&self, c: usize) -> bool {
        !self.all.is_empty() && !self.by.of(c).is_empty()
    }
    /// Those that fell by a way, as the rule reads them.
    pub fn near(&self, d: V3) -> impl Iterator<Item = (usize, &[V4<f32>; 3])> {
        let row = if self.all.is_empty() { &[] } else { self.by.near(d, usize::MAX) };
        // (Its craters come first of them all: `new`.)
        row.iter().map(|n| *n as usize).filter(|n| *n < self.told.len()).take(MOST).map(|n| (n, &self.told[n]))
    }
    /// Each so much of its depth deep.
    fn dug(&mut self, cones: &mut Cones, share: &[f64]) {
        for (n, (b, share)) in self.all.iter().zip(share).enumerate() {
            let deep = b.made.deep * share;
            match b.on {
                None => {
                    self.craters[n].deep = deep;
                    self.told[n] = super::lists::told(&self.craters[n]);
                }
                Some((of, cone)) => {
                    self.volcanoes[of].deep = deep;
                    cones.dug(cone, deep);
                }
            }
        }
    }
    /// Each as shallow as its rivers' lines leave it: none under one. `high`: the land at each of their places as it is now.
    pub fn filled(&mut self, cones: &mut Cones, lines: &[Line], high: impl Fn(&Bowls, &Cones) -> Vec<[f32; 8]>) {
        let mut share = vec![1.0; self.all.len()];
        // (In which each place lies.)
        let on: Vec<[Vec<u32>; 8]> = lines
            .iter()
            .map(|l| {
                core::array::from_fn(|k| {
                    let d = cones.read(l.ways[k]);
                    self.by.near(d, usize::MAX).iter().copied().filter(|n| angle(self.all[*n as usize].made.at, d) < self.all[*n as usize].made.crater).collect()
                })
            })
            .collect();
        self.dug(cones, &vec![0.0; share.len()]);
        let top = high(self, cones);
        for _ in 0..=AGAIN {
            self.dug(cones, &share);
            let (now, was) = (high(self, cones), share.clone());
            for (l, k) in (0..lines.len()).flat_map(|l| (0..8).map(move |k| (l, k))).filter(|(l, k)| !on[*l][*k].is_empty()) {
                let (top, now) = (f64::from(top[l][k]), f64::from(now[l][k]));
                let Some(line) = lines[l].asks(k, top) else { continue };
                if now >= line - RIGHT || top - now < 1.0 {
                    continue;
                }
                // (So much of what it is dug now, had its depth counted evenly.)
                let left = ((top - line) / (top - now)).clamp(0.0, 1.0);
                on[l][k].iter().map(|n| *n as usize).for_each(|n| share[n] = f64::min(share[n], was[n] * left));
            }
            if share == was {
                break;
            }
        }
        self.dug(cones, &share);
    }
}
