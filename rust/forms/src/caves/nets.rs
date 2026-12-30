//! Triangles from a room (docs/rust-plan/27-caves/09-the-walls-field.md, "The triangles"): a corner a cell where room meets rock, in the middle of where its edges cross
//! from one to the other; a face an edge that does. **Its cells lie as its rock does**: their rows along its beds, their columns along its two sets of cracks, each joint
//! in the middle of a row of its own, where every corner is set on it. In cells laid any other way a joint was met by one and missed by the next: teeth like a saw's.
use base::sums::length;
use std::collections::HashMap;

use super::build::Rows;
use super::field::{Column, Field, MOST, What};
use super::mesh::Corner;
use crate::grow::cross;

/// How often an edge is halved to find where it crosses.
const HALVES: usize = 5;
/// One so near a joint, m, crosses on it.
const HAIR: f64 = 0.012;
/// So near a joint, m, is one side of it.
const BESIDE: f64 = 0.004;

/// Its walls: corners, triangles turned as one sees them from the room; how many places were asked.
#[derive(Default)]
pub struct Net {
    pub corners: Vec<Corner>,
    pub faces: Vec<[u32; 3]>,
    pub asked: usize,
}
/// The rows of a cave's cells: along its first cracks' way, up through its beds, along its other cracks' way.
struct Grid {
    rows: [Rows; 3],
    many: [usize; 2],
    columns: Vec<Column>,
    /// Over each column: its first row that is asked, where its answers begin, whether there is room at each.
    low: Vec<usize>,
    start: Vec<usize>,
    room: Vec<bool>,
}
impl Grid {
    fn new(field: &Field) -> Grid {
        let reach = field.of.half() + MOST + 1.0;
        let build = &field.build;
        // (As far as its middle line goes along each way, and its walls from there; as low and as high as its floor and its roof go.)
        let ends = |k: usize| field.of.line().at.iter().map(|[x, z]| build.told([*x, 0.0, *z])[k]).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
        let across = [0, 2].map(|k| { let (a, b) = ends(k); build.rows(k, [a - reach, b + reach]) });
        let many = across.each_ref().map(|r| r.at.len());
        let columns: Vec<Column> = (0..many[0] * many[1]).map(|n| field.column(build.place([across[0].at[n % many[0]], 0.0, across[1].at[n / many[0]]], 0.0))).collect();
        let (floor, roof) = columns.iter().filter_map(|c| c.own.map(|h| (h.floor + c.dips(), h.roof + c.dips()))).fold((f64::MAX, f64::MIN), |(a, b), (f, r)| (a.min(f), b.max(r)));
        let [first, last] = across;
        let rows = [first, build.rows(1, [floor - 1.0, roof + MOST + 1.0]), last];
        Grid { rows, many, columns, low: Vec::new(), start: Vec::new(), room: Vec::new() }
    }
    /// Each column asked from under its floor to over its roof, and as far round it as a wall may have gone back.
    fn ask(&mut self, field: &Field) -> usize {
        let around = (MOST / Rows::LEAST / 0.86) as i32 + 1;
        let (wide, deep) = (self.many[0] as i32, self.many[1] as i32);
        let ends: Vec<[f64; 2]> = self.columns.iter().map(|c| c.own.map_or([f64::MAX, f64::MIN], |h| [h.floor, h.roof])).collect();
        let spread = |ends: &[[f64; 2]], by: [i32; 2]| -> Vec<[f64; 2]> {
            (0..deep).flat_map(|b| (0..wide).map(move |a| (a, b))).map(|(a, b)| {
                (-around..=around).map(|d| (a + d * by[0], b + d * by[1])).filter(|(a, b)| *a >= 0 && *b >= 0 && *a < wide && *b < deep)
                    .fold([f64::MAX, f64::MIN], |[lo, hi], (a, b)| { let [l, h] = ends[(b * wide + a) as usize]; [lo.min(l), hi.max(h)] })
            }).collect()
        };
        let up = &self.rows[1].at;
        for (n, [lo, hi]) in spread(&spread(&ends, [1, 0]), [0, 1]).into_iter().enumerate() {
            self.start.push(self.room.len());
            let c = &self.columns[n];
            let from = up.partition_point(|h| *h < lo + c.dips()).saturating_sub(1);
            self.low.push(from);
            if lo > hi {
                continue;
            }
            for h in up[from..].iter().take_while(|h| **h < hi + MOST + c.dips() + 0.3) {
                self.room.push(field.room(c, h - c.dips()));
            }
        }
        self.start.push(self.room.len());
        self.room.len()
    }
    fn room(&self, n: usize, r: usize) -> bool {
        r >= self.low[n] && r - self.low[n] < self.start[n + 1] - self.start[n] && self.room[self.start[n] + r - self.low[n]]
    }
    /// The columns one on along each way from one.
    fn next(&self, n: usize) -> [Option<usize>; 3] {
        let (a, b) = (n % self.many[0], n / self.many[0]);
        [(a + 1 < self.many[0]).then_some(n + 1), Some(n), (b + 1 < self.many[1]).then_some(n + self.many[0])]
    }
}

/// What a face is of: one block's own side (its bed, its cracks), the side of a joint (which way it faces, which one), its floor.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Of {
    Block([i32; 3]),
    Joint(usize, i32),
    Floor,
}
/// An edge that goes from room to rock: from which place of the grid, along which way, whether that first end is the one in the room; where it crosses, by the grid's
/// own three ways; what its face is of.
struct Crossing {
    at: [usize; 3],
    way: usize,
    here: bool,
    on: [f64; 3],
    of: Of,
}
fn crossings(field: &Field, g: &Grid, asked: &mut usize) -> Vec<Crossing> {
    let mut all = Vec::new();
    for n in 0..g.columns.len() {
        let next = g.next(n);
        let tall = |n: usize| (g.low[n], g.low[n] + g.start[n + 1] - g.start[n]);
        let (low, high) = next.iter().flatten().map(|n| tall(*n)).filter(|(a, b)| a < b).fold((usize::MAX, 0), |(l, h), (a, b)| (l.min(a), h.max(b)));
        for r in low..high.max(low) {
            let here = g.room(n, r);
            for (way, next) in next.iter().enumerate() {
                let Some(next) = next else { continue };
                if g.room(*next, r + usize::from(way == 1)) == here || r + 1 >= g.rows[1].at.len() {
                    continue;
                }
                let at = [n % g.many[0], r, n / g.many[0]];
                let [from, to] = [at[way], at[way] + 1].map(|k| g.rows[way].at[k]);
                let place = |on: f64| {
                    let mut p: [f64; 3] = core::array::from_fn(|k| g.rows[k].at[at[k]]);
                    p[way] = on;
                    p
                };
                let (mut within, mut past) = if here { (from, to) } else { (to, from) };
                for _ in 0..HALVES {
                    let mid = (within + past) / 2.0;
                    let there = if way == 1 { field.room(&g.columns[n], mid - g.columns[n].dips()) } else {
                        let [x, _, z] = field.build.place(place(mid), 0.0);
                        let c = field.column([x, 0.0, z]);
                        field.room(&c, g.rows[1].at[r] - c.dips())
                    };
                    *asked += 1;
                    *if there { &mut within } else { &mut past } = mid;
                }
                // (A trench's sides are its floor's too.)
                let floored = if way == 1 { field.what(&g.columns[n], past - g.columns[n].dips()) } else {
                    let [x, _, z] = field.build.place(place(past), 0.0);
                    let c = field.column([x, 0.0, z]);
                    field.what(&c, g.rows[1].at[r] - c.dips())
                } == What::Floor;
                let on = (within + past) / 2.0;
                // (A joint's own side lies on it; a wall that runs along one only goes by it.)
                let joint = g.rows[way].joints[at[way]];
                let by = usize::from(joint.is_some_and(|(_, end)| on > end));
                let of = match joint {
                    _ if floored => Of::Floor,
                    Some((k, end)) if (on - end).abs() < HAIR => Of::Joint(way, k),
                    _ => Of::Block(core::array::from_fn(|k| g.rows[k].of[at[k] + if k == way { by } else { 0 }])),
                };
                all.push(Crossing { at, way, here, on: place(on), of });
            }
        }
    }
    all
}
fn less(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    core::array::from_fn(|k| a[k] - b[k])
}

/// The walls of a field.
pub fn net(field: &Field) -> Net {
    let mut g = Grid::new(field);
    let mut net = Net { asked: g.ask(field), ..Net::default() };
    let crossed = crossings(field, &g, &mut net.asked);
    joined(&crossed, &g, field, net)
}
/// A cell's corner, being told: which cell, the crossings of its edges added up, how many; whether any is of its floor.
struct Told {
    cell: [usize; 3],
    sum: [f64; 3],
    many: f64,
    floor: bool,
    /// How many of them are a wall's that goes by a joint along each way.
    by: [f64; 3],
    /// Along which ways a joint's own side is there.
    sides: [bool; 3],
    /// On which sides of a joint they are.
    about: [[bool; 2]; 3],
    /// Which way along each its rock lies.
    rock: [f64; 3],
}
impl Told {
    /// In the middle of them, and on the joints its rows are of; there, where a wall comes to them, on that wall too: the corners of an edge all lie on it, however it
    /// runs through its cells. Its floor is as its sheet has it, whatever its beds.
    fn corner(&self, field: &Field, g: &Grid, asked: &mut usize) -> [f64; 3] {
        let mean: [f64; 3] = self.sum.map(|s| s / self.many);
        // (Not on one its wall only goes by, but where that wall comes to the joint's own side within the cell.)
        // (On both sides of it they are its own hollow's.)
        let goes_by = |k: usize| 2.0 * self.by[k] > self.many && !(self.about[k][0] && self.about[k][1]);
        let on = |all: bool| -> [Option<f64>; 3] {
            core::array::from_fn(|k| g.rows[k].joints[self.cell[k]].and_then(|(_, end)| (!self.floor && (!goes_by(k) || all && self.sides[k])).then_some(end)))
        };
        let (most, ends) = (on(true), on(false));
        let at = if most != ends { self.met(field, g, (most, mean), 1, asked) } else { None };
        let at = at.or_else(|| self.met(field, g, (ends, mean), 4, asked));
        field.build.place(at.unwrap_or(core::array::from_fn(|k| ends[k].unwrap_or(mean[k]))), 1.0)
    }
    /// Where its wall comes to the joints it is on (`ends`): sought along one of the ways left from the middle of its crossings,
    /// into its rock from room and back from rock, so many half cells at the most.
    fn met(&self, field: &Field, g: &Grid, (ends, mean): ([Option<f64>; 3], [f64; 3]), far: usize, asked: &mut usize) -> Option<[f64; 3]> {
        if ends.iter().all(Option::is_none) || self.by.iter().all(|b| *b == 0.0) {
            return None;
        }
        let mut at: [f64; 3] = core::array::from_fn(|k| ends[k].unwrap_or(mean[k]));
        let mut ways: Vec<usize> = (0..3).filter(|k| ends[*k].is_none()).collect();
        ways.sort_by(|a, b| self.by[*b].total_cmp(&self.by[*a]));
        for way in ways {
            let [from, to] = [0, 1].map(|n| g.rows[way].at[self.cell[way] + n]);
            let found: Vec<f64> = (0..8_usize).filter(|sides| (0..3).all(|k| ends[k].is_some() || sides >> k & 1 == 0)).filter_map(|sides| {
                let beside = core::array::from_fn(|k| if ends[k].is_some() { at[k] + if sides >> k & 1 == 0 { -BESIDE } else { BESIDE } } else { at[k] });
                walked(field, beside, (way, (to - from) / 2.0 * if self.rock[way] < 0.0 { -1.0 } else { 1.0 }, far), asked)
            }).collect();
            // (Of a step's two walls the one it crossed; the bottom of a hollow is as deep on either side.)
            if let Some(near) = found.iter().copied().min_by(|a, b| (a - mean[way]).abs().total_cmp(&(b - mean[way]).abs())) {
                let same = found.iter().filter(|f| (*f - near).abs() < 0.1);
                at[way] = same.clone().sum::<f64>() / same.count() as f64;
                return Some(at);
            }
        }
        None
    }
}
/// Where room turns to rock along a way from a place of the grid, `step` leading to its rock: the first such place, so many steps off at the most.
fn walked(field: &Field, mut at: [f64; 3], (way, step, far): (usize, f64, usize), asked: &mut usize) -> Option<f64> {
    let upright = (way == 1).then(|| field.column(field.build.place(at, 0.0)));
    let from = at[way];
    let mut room = |on: f64| {
        *asked += 1;
        at[way] = on;
        match &upright {
            Some(c) => field.room(c, on - c.dips()),
            None => { let c = field.column(field.build.place(at, 0.0)); field.room(&c, at[1] - c.dips()) }
        }
    };
    let first = room(from);
    let step = if first { step } else { -step };
    let end = (1..=far).map(|k| from + step * k as f64).find(|on| room(*on) != first)?;
    let (mut a, mut b) = (end - step, end);
    for _ in 0..HALVES {
        let mid = (a + b) / 2.0;
        *if room(mid) == first { &mut a } else { &mut b } = mid;
    }
    Some((a + b) / 2.0)
}
/// The four cells round each such edge joined.
fn joined(crossed: &[Crossing], g: &Grid, field: &Field, mut net: Net) -> Net {
    let mut cells: HashMap<[usize; 3], usize> = HashMap::with_capacity(crossed.len());
    let mut told: Vec<Told> = Vec::new();
    let turned = field.build.turned();
    let fours: Vec<([usize; 4], Of)> = crossed.iter().map(|c| {
        let (a, b) = ((c.way + 1) % 3, (c.way + 2) % 3);
        let four = [[0, 0], [1, 0], [1, 1], [0, 1]].map(|[da, db]| {
            let mut cell = c.at;
            // (Its rows go on past what is asked on every side: there is always one before.)
            cell[a] = cell[a].saturating_sub(da);
            cell[b] = cell[b].saturating_sub(db);
            let n = *cells.entry(cell).or_insert_with(|| {
                told.push(Told { cell, sum: [0.0; 3], many: 0.0, floor: false, by: [0.0; 3], sides: [false; 3], about: [[false; 2]; 3], rock: [0.0; 3] });
                told.len() - 1
            });
            (0..3).for_each(|k| told[n].sum[k] += c.on[k]);
            told[n].many += 1.0;
            told[n].floor |= c.of == Of::Floor;
            told[n].by[c.way] += f64::from(u8::from(matches!(c.of, Of::Block(_))));
            if let (Of::Block(_), Some((_, end))) = (c.of, g.rows[c.way].joints[c.at[c.way]]) {
                told[n].about[c.way][usize::from(c.on[c.way] > end)] = true;
            }
            told[n].rock[c.way] += if c.here { 1.0 } else { -1.0 };
            told[n].sides[c.way] |= matches!(c.of, Of::Joint(..));
            n
        });
        // (Seen from the room, against the clock.)
        (if c.here != turned { [four[0], four[3], four[2], four[1]] } else { four }, c.of)
    }).collect();
    let places: Vec<[f64; 3]> = told.iter().map(|t| t.corner(field, g, &mut net.asked)).collect();
    let far = |a: usize, b: usize| { let v = less(places[a], places[b]); v[0] * v[0] + v[1] * v[1] + v[2] * v[2] };
    // (Each corner once for all that is of one block, or of one joint's side: an edge is where its rock has one, whatever the turn there.)
    let mut sides: Vec<Vec<(Of, [f64; 3], u32)>> = vec![Vec::new(); places.len()];
    for ([a, b, c, d], of) in fours {
        for f in if far(a, c) <= far(b, d) { [[a, b, c], [a, c, d]] } else { [[a, b, d], [b, c, d]] } {
            let [a, b, c] = f.map(|n| places[n]);
            // (Of two corners in one place nothing is left, its other two sides lie on each other.)
            let near = |a: [f64; 3], b: [f64; 3]| a.map(|c| c as f32) == b.map(|c| c as f32);
            if near(a, b) || near(b, c) || near(c, a) {
                continue;
            }
            let v = cross(less(b, a), less(c, a));
            net.faces.push(f.map(|n| {
                // (Its floor runs on into its walls.)
                let of = if told[n].floor { Of::Floor } else { of };
                if let Some(one) = sides[n].iter_mut().find(|o| o.0 == of) {
                    (0..3).for_each(|k| one.1[k] += v[k]);
                    return one.2;
                }
                let new = net.corners.len() as u32;
                net.corners.push(Corner { at: places[n].map(|c| c as f32), out: [0.0; 3] });
                sides[n].push((of, v, new));
                new
            }));
        }
    }
    for (_, v, n) in sides.into_iter().flatten() {
        let l = length(v).max(1e-12);
        net.corners[n as usize].out = v.map(|c| (c / l) as f32);
    }
    net
}
