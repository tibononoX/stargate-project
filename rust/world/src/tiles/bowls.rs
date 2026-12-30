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
/// How often their depths are told again at the most, once how deep each is has been tried by so much of its depth; how near is right, m.
const AGAIN: usize = 12;
const TRIED: f64 = 0.1;
const RIGHT: f64 = 0.5;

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
/// Eight places along a river: where, how high its line runs there, m, NaN where nothing is asked of its land.
#[derive(Clone, Copy, Default)]
pub struct Line {
    pub ways: [V3; 8],
    pub high: [f64; 8],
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
    /// Each as shallow as its rivers' lines leave it: none under one. `high`: the land at the places of those lines of them as it is now.
    pub fn filled(&mut self, cones: &mut Cones, lines: &[Line], high: impl Fn(&Bowls, &Cones, &[usize]) -> Vec<[f32; 8]>) {
        // (In which each place lies.)
        let within = |way: V3| -> Vec<u32> {
            let d = cones.read(way);
            self.by.near(d, usize::MAX).iter().copied().filter(|n| angle(self.all[*n as usize].made.at, d) < self.all[*n as usize].made.crater).collect()
        };
        let on: Vec<[Vec<u32>; 8]> = lines.iter().map(|l| core::array::from_fn(|k| if l.high[k].is_nan() { Vec::new() } else { within(l.ways[k]) })).collect();
        let mut left: Vec<usize> = (0..lines.len()).filter(|l| on[*l].iter().any(|o| !o.is_empty())).collect();
        self.dug(cones, &vec![0.0; self.all.len()]);
        let mut top = high(self, cones, &left);
        // (Land under its sea is told as the sea's top: dug whole, one 900 m deep in a low plain looked as shallow as the plain is high, and was left 100 m under its river.)
        let mut dug = vec![TRIED; self.all.len()];
        let mut share = vec![1.0; self.all.len()];
        for round in 0..=AGAIN {
            self.dug(cones, &dug);
            let now = high(self, cones, &left);
            let mut lacks = vec![false; left.len()];
            for (i, k) in (0..left.len()).flat_map(|i| (0..8).map(move |k| (i, k))).filter(|(i, k)| !on[left[*i]][*k].is_empty()) {
                let (top, now, line) = (f64::from(top[i][k]), f64::from(now[i][k]), lines[left[i]].high[k] + UNDER);
                if (round > 0 && now >= line - RIGHT) || top - now < 0.01 {
                    continue;
                }
                lacks[i] = true;
                // (So much of what it is dug now, had its depth counted evenly.)
                let much = ((top - line) / (top - now)).max(0.0);
                on[left[i]][k].iter().map(|n| *n as usize).for_each(|n| share[n] = f64::min(share[n], dug[n] * much));
            }
            // (What lies high enough does so still when they are shallower. After the trial all are asked again.)
            if round > 0 {
                let mut keep = lacks.iter();
                left.retain(|_| *keep.next().unwrap_or(&false));
                let mut keep = lacks.iter();
                top.retain(|_| *keep.next().unwrap_or(&false));
            }
            dug.clone_from(&share);
            if left.is_empty() {
                break;
            }
        }
        self.dug(cones, &share);
    }
}
