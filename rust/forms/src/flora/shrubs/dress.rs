//! A grown shrub made a model (`super`; its joints: `grow::shrub`): its stems and what forks off them tubes, its last shoots twig cards, seen bare in
//! winter and through its gaps; its own leaves on its young shoots as its form bears them (`Lay`), lit a bough's mass at a time as a tree's crown is; its
//! thorns; its flowers, that are its fruit later, where the real one has them (`Where`). Its middle level from the same joints: the same wood in fewer
//! lengths, a third of its leaves, each bigger.
use std::cell::OnceCell;
use std::collections::HashMap;
use std::f64::consts::TAU;

use base::stream::Stream;
use base::sums::{cos, length, power, sin};

use super::super::parts::{card, limb};
use super::{Blade, FULL_MOST, Lay, MID_MOST, Shrub, Where};
use crate::flora::shut::{Shut, grown_in, levelled};
use crate::flora::{Level, Mesh, STRIDE, V3, add, cross, dot, mat, mix, mul, sub, unit};
use crate::grow::Skeleton;
use crate::place::lerp;

/// The golden angle.
const GOLDEN: f64 = 2.399_963_229_728_653;
/// How much bigger the middle level's leaves are, one in three of the full one's.
const MID_GROW: f64 = 1.66;
/// What a model is laid out to, under its most; of that, its wood's at the most.
const AIMS: [usize; 2] = [FULL_MOST - 60, MID_MOST - 20];
const WOOD: [usize; 2] = [1700, 380];
/// A card's floats: two triangles.
const CARD: usize = 6 * STRIDE;
/// How much of its kind's colour a leaf is painted: what is left to its shade is its light's (`flora::shut`).
const PAINTED: f64 = 0.94;
/// The least light left in its leaves on the whole: one packed close (a lavender) passes more on from leaf to leaf than it lets by.
const OPEN: f64 = 0.3;
/// A bough bearing so many of its shoots is a mass of leaves of its own.
const MASS: f64 = 1.0 / 14.0;

/// What one plant of a kind is dressed by: its joints, its kind, its own number, how much of its kind's leaves it bears.
pub(super) struct Dressing<'a> {
    pub t: &'a Skeleton,
    pub k: &'a Shrub,
    pub seed: u32,
    pub leafy: f64,
    /// The sky's light left inside it, worked out from its full model, for both; how much of it that one's leaves have on the whole.
    pub shut: &'a OnceCell<Option<(f64, Shut)>>,
}
/// A mass of leaves: its middle, how wide, its own tone.
struct Heap {
    at: V3,
    n: f64,
    wide: f64,
    tone: f64,
}
/// A young shoot: its end's joint, where it begins and ends as its wood is drawn, its mass.
struct Shoot {
    from: V3,
    to: V3,
    heap: usize,
    ends: bool,
}
fn any_across(way: V3) -> V3 {
    unit(cross(way, if way[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }))
}

impl Dressing<'_> {
    pub fn mesh(&self, l: &mut Level) -> Mesh {
        let mut m = Mesh { out: Vec::new(), bark: self.k.bark.col };
        let on = self.wood(l, &mut m);
        let (shoots, heaps) = self.shoots(&on);
        if shoots.is_empty() {
            return m;
        }
        let mut r = Stream::new(self.seed, 45);
        self.thorns(l, &mut m, &mut r, &shoots);
        let buds = (f64::from(self.k.ranges.flowers.many) * self.leafy) as usize;
        let room = AIMS[usize::from(l.mid)].saturating_sub(m.out.len() / 36 + 2 * if l.mid { buds.div_ceil(3) } else { buds }) / 2;
        let first = m.out.len();
        let own = self.leaves((l, &mut m, &mut r), (&shoots, &heaps), room);
        let leaves = own.len();
        self.flowers((l, &mut m, &mut r), &shoots, buds);
        // (Each leaf's tone by the light it grew in, then every corner's own: `flora::shut`.)
        let middle = |card: &[f64]| -> V3 { core::array::from_fn(|q| card.chunks_exact(STRIDE).map(|c| c[q]).sum::<f64>() / 6.0) };
        let lefts = |s: &Shut| m.out[first..].chunks_exact(CARD).take(leaves).map(|c| s.left(middle(c))).collect::<Vec<f64>>();
        let mean = |s: &Shut| lefts(s).iter().sum::<f64>() / leaves.max(1) as f64;
        if let Some((whole, shut)) = self.shut.get_or_init(|| Shut::of(&m).map(|s| (mean(&s).max(OPEN), s))) {
            let cols = self.k.colours.cols;
            let lefts = lefts(shut);
            let level = levelled(&lefts, *whole);
            for ((card, own), left) in m.out[first..].chunks_exact_mut(CARD).zip(own).zip(lefts) {
                let middle = middle(card);
                let col = mul(grown_in(power(left, level), own, cols), PAINTED);
                card.chunks_exact_mut(STRIDE).for_each(|c| c[6..9].copy_from_slice(&col));
                // (A card's corners are cut away: what is seen of it lies nearer its middle, the more so the bigger it is.)
                shut.carried(card, level, |p| mix(p, middle, 0.6));
            }
            let past = first + CARD * leaves;
            shut.carried(&mut m.out[..first], level, |p| p);
            shut.carried(&mut m.out[past..], level, |p| p);
        }
        m
    }

    /// Its wood; where each joint is on it as it is drawn.
    fn wood(&self, l: &Level, m: &mut Mesh) -> Vec<V3> {
        let joints = &self.t.joints;
        let mut on: Vec<V3> = joints.iter().map(|j| j.p).collect();
        let mut ends: Vec<f64> = joints.iter().map(|j| if j.main < 0 { 1.0 } else { 0.0 }).collect();
        for i in (1..joints.len()).rev().filter(|i| joints[*i].parent >= 0) {
            ends[joints[i].parent as usize] += ends[i];
        }
        let whips = self.k.ranges.blade == Blade::Whips;
        let mut twigs = Stream::new(self.seed, 43);
        let most = WOOD[usize::from(l.mid)];
        // (Its stems first, then its boughs, then its twigs: what there is no room for is the last twigs.)
        let lines: Vec<usize> = (1..joints.len()).filter(|i| joints[*i].parent < 0 || joints[joints[*i].parent as usize].main != *i as i32).collect();
        let mut left = lines.iter().filter(|i| joints[**i].parent >= 0).count();
        for i in lines {
            let j = &joints[i];
            let mut line = if j.parent >= 0 { vec![j.parent as usize, i] } else { vec![i] };
            while let Some(next) = line.last().map(|k| joints[*k].main).filter(|n| *n >= 0) {
                line.push(next as usize);
            }
            let (stem, last) = (j.parent < 0, line.len() - 1);
            let big = stem && self.k.stems <= 2;
            // (In how many lengths: a stem in as many as show its bend, a bough in one or two.)
            let lengths = match (stem, l.mid) {
                (true, false) => last.div_ceil(2).clamp(1, 7),
                (true, true) => last.div_ceil(5).clamp(1, 3),
                (false, false) if last >= 4 => 2,
                (false, true) if last < 5 => 0,
                (false, false) if last < 3 => 0,
                _ => 1,
            };
            if !stem {
                left -= 1;
            }
            let full = m.out.len() / 36 + 2 * left > most;
            let (a, b) = (on[line[0]], on[line[last]]);
            if last == 0 {
                continue;
            }
            if stem || (lengths > 0 && !full) {
                let kept: Vec<usize> = (0..=lengths.max(1)).map(|q| q * last / lengths.max(1)).collect();
                for pair in kept.windows(2) {
                    let (p, q) = (on[line[pair[0]]], on[line[pair[1]]]);
                    for s in pair[0] + 1..pair[1] {
                        on[line[s]] = mix(p, q, (s - pair[0]) as f64 / (pair[1] - pair[0]) as f64);
                    }
                }
                let mut pts: Vec<V3> = kept.iter().map(|q| on[line[*q]]).collect();
                if stem {
                    pts[0][1] -= 0.03 * self.k.high;
                }
                let radii = (joints[line[usize::from(!stem)]].r, joints[line[last]].r);
                let sides = if l.mid || !big { 3 } else { 6 };
                limb(m, &pts, radii, if big && l.mid { 4 } else { sides }, crate::mesh::mat::BARK + if j.bare { 0.449 } else { 0.0 });
                continue;
            }
            for s in 1..last {
                on[line[s]] = mix(a, b, s as f64 / last as f64);
            }
            let long = length(sub(b, a));
            let turn = [twigs.share() - 0.5, twigs.share() - 0.5, twigs.share() - 0.5];
            if (m.out.len() / 36 > most && ends[i] <= 1.0) || (whips && !j.bare) || long <= 0.0 {
                continue;
            }
            // (A twig and its own twigs, cut in a card; what bears others as thick as it is.)
            let face = unit(cross(sub(b, a), turn));
            let col = if j.bare { mix(self.k.twig, GREY, 0.7) } else { self.k.twig };
            let thick = (1.5 * j.r / (0.014 * long)).clamp(0.12, 0.99);
            let past = add(b, mul(sub(b, a), 0.12));
            card(m, &self.over_ground([a, past], 0.4 * long, face), |_| 0.4 * long, face, col, mat::TWIG + 0.449 * thick, |p| self.lit(p));
        }
        on
    }
    /// The way its whole mass is lit from at a place: out of a dome over its foot.
    fn lit(&self, p: V3) -> V3 {
        let (half, high) = (0.5 * self.k.wide * self.k.high, self.k.high);
        unit([p[0] / half, (0.45 + 0.8 * p[1] / high).max(0.12), p[2] / half])
    }

    /// Its young shoots, each a joint's own length of wood, and their masses: each a bough's that bears enough of them, or its stem's.
    fn shoots(&self, on: &[V3]) -> (Vec<Shoot>, Vec<Heap>) {
        let joints = &self.t.joints;
        let low = self.t.base * 0.7;
        let young: Vec<usize> = (1..joints.len()).filter(|i| joints[*i].parent >= 0 && !joints[*i].bare && joints[*i].far < self.k.ranges.leafy && on[*i][1] >= low).collect();
        let mut bears = vec![0.0; joints.len()];
        for i in &young {
            bears[*i] = 1.0;
        }
        for i in (1..joints.len()).rev().filter(|i| joints[*i].parent >= 0) {
            bears[joints[i].parent as usize] += bears[i];
        }
        let enough = young.len() as f64 * MASS;
        let (mut heaps, mut of): (Vec<Heap>, HashMap<usize, usize>) = (Vec::new(), HashMap::new());
        let mut shoots: Vec<Shoot> = young
            .iter()
            .map(|i| {
                let mut b = *i;
                while bears[b] < enough && joints[b].parent > 0 {
                    b = joints[b].parent as usize;
                }
                let heap = *of.entry(b).or_insert(heaps.len());
                if heap == heaps.len() {
                    heaps.push(Heap { at: [0.0; 3], n: 0.0, wide: 0.0, tone: 0.0 });
                }
                heaps[heap].at = add(heaps[heap].at, on[*i]);
                heaps[heap].n += 1.0;
                Shoot { from: on[joints[*i].parent as usize], to: on[*i], heap, ends: joints[*i].main < 0 }
            })
            .collect();
        shoots.retain(|s| length(sub(s.to, s.from)) > 0.0);
        let mut tones = Stream::new(self.seed, 44);
        for h in &mut heaps {
            (h.at, h.tone) = (mul(h.at, 1.0 / h.n), tones.share());
        }
        for s in &shoots {
            let h = &mut heaps[s.heap];
            h.wide = h.wide.max(length(sub(s.to, h.at)));
        }
        for h in &mut heaps {
            h.wide = h.wide.max(0.12 * self.k.high);
            h.at[1] -= 0.45 * h.wide;
        }
        (shoots, heaps)
    }

    /// Its leaves: as many cards as its form asks, `room` at the most, in turn over its shoots, evenly; each one's own tone, 0 to 1, mostly its mass's.
    fn leaves(&self, (l, m, r): (&mut Level, &mut Mesh, &mut Stream), (shoots, heaps): (&[Shoot], &[Heap]), room: usize) -> Vec<f64> {
        let (k, f) = (self.k, &self.k.ranges);
        let asked = (f64::from(f.leaves) * self.leafy * if l.mid { 0.34 } else { 1.0 }) as usize;
        let cards = asked.min(room).max(1);
        // (Where there is no room for all, each bigger for those missing.)
        let bigger = if l.mid { MID_GROW } else { 1.0 } * (asked as f64 / cards as f64).sqrt().min(1.3);
        let (leaf, card_long) = (k.leaves_mat(), f.spray * k.high);
        let half = if f.blade == Blade::Whips { 0.3 } else { k.spray.half };
        let turn = r.share() * TAU;
        let mut tones = Vec::with_capacity(cards);
        for i in 0..cards {
            let at = (i as f64 + r.share()) / cards as f64 * shoots.len() as f64;
            let s = &shoots[(at as usize).min(shoots.len() - 1)];
            let d: [f64; 6] = core::array::from_fn(|_| r.share());
            // (The how-many-th of its shoot's it is: they go round it.)
            let nth = i as f64 - (at.floor() * cards as f64 / shoots.len() as f64);
            let (along, long) = (sub(s.to, s.from), card_long * (0.8 + 0.4 * d[0]) * bigger);
            let way = unit(along);
            let (e1, heap) = (any_across(way), &heaps[s.heap]);
            let az = turn + GOLDEN * nth.abs() + at.floor() * 1.7 + 0.5 * (d[1] - 0.5);
            let round = add(mul(e1, cos(az)), mul(cross(way, e1), sin(az)));
            let out = unit([s.to[0], 0.12 * k.high, s.to[2]]);
            let (foot, to, face) = placed(f.lay, s, (way, round, out), d, long);
            let ends = self.over_ground([foot, add(foot, mul(to, long))], half * long, face);
            tones.push(0.6 * heap.tone + 0.4 * d[5]);
            let (mass, own) = (heap.at, l.own(leaf));
            card(m, &ends, |_| half * long, face, k.colours.cols[0], own, |p| unit(add(add(mul(unit(sub(p, mass)), 0.7), mul(self.lit(p), 0.5)), mul(face, 0.14))));
        }
        tones
    }

    /// Its flowers' heads, its fruit's later: on its shoots' ends, along its wood, or in its leaves' corners.
    fn flowers(&self, (l, m, r): (&mut Level, &mut Mesh, &mut Stream), shoots: &[Shoot], buds: usize) {
        let (k, f) = (self.k, &self.k.ranges.flowers);
        let ends: Vec<&Shoot> = shoots.iter().filter(|s| s.ends || f.on != Where::Ends).collect();
        if ends.is_empty() {
            return;
        }
        for i in 0..buds {
            let d: [f64; 6] = core::array::from_fn(|_| r.share());
            let s = ends[(i * 7 + 3) % ends.len()];
            let own = l.own(f.head);
            if l.mid && i % 3 != 0 {
                continue;
            }
            let way = unit(sub(s.to, s.from));
            let (at, to) = match f.on {
                Where::Ends => (s.to, unit(add(add(mul(way, 0.8), [0.0, 0.5, 0.0]), [0.4 * (d[1] - 0.5), 0.0, 0.4 * (d[2] - 0.5)]))),
                Where::Along => {
                    let e = any_across(way);
                    let az = d[3] * TAU;
                    (mix(s.from, s.to, d[0]), unit(add(add(mul(e, cos(az)), mul(cross(way, e), sin(az))), [0.0, 0.35, 0.0])))
                }
                Where::Hung => (mix(s.from, s.to, d[0]), unit([0.5 * (d[1] - 0.5), -1.0, 0.5 * (d[2] - 0.5)])),
            };
            let size = f.long * (0.8 + 0.4 * d[4]) * if l.mid { MID_GROW } else { 1.0 };
            let foot = add(at, mul(to, if f.on == Where::Ends { 0.3 * k.ranges.spray * k.high } else { 0.1 * size }));
            let wide = if f.head == mat::SPIKE { 0.22 } else { 0.45 };
            let face = unit(cross(to, any_across(to)));
            let look = self.lit(foot);
            card(m, &self.over_ground([foot, add(foot, mul(to, size))], wide * size, face), |_| wide * size, face, [1.0; 3], own, |_| look);
        }
    }

    /// Its thorns: slim points off its shoots, one triangle each, seen near alone.
    fn thorns(&self, l: &Level, m: &mut Mesh, r: &mut Stream, shoots: &[Shoot]) {
        let long = self.k.ranges.thorn;
        if long <= 0.0 {
            return;
        }
        for i in 0..110 {
            let d: [f64; 4] = core::array::from_fn(|_| r.share());
            if l.mid {
                continue;
            }
            let s = &shoots[(i * 5 + 1) % shoots.len()];
            let at = mix(s.from, s.to, d[0]);
            let shoot = unit(sub(s.to, s.from));
            let way = unit(add(unit([d[1] - 0.5, d[2] - 0.3, d[3] - 0.5]), mul(shoot, 0.5)));
            let n = any_across(way);
            let wide = mul(shoot, 0.07 * long);
            m.tri([sub(at, wide), add(at, wide), add(at, mul(way, long))], [[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]], way, crate::mesh::mat::BARK, Some([n; 3]), None);
        }
    }
    /// A card's two ends, lifted so high that nothing of it is under the ground: its lower side neither, which a mat's, longer than it is high, would lay there.
    fn over_ground(&self, ends: [V3; 2], half: f64, face: V3) -> [V3; 2] {
        let low = half * unit(cross(sub(ends[1], ends[0]), face))[1].abs() - 0.03 * self.k.high;
        let up = (low - ends[0][1].min(ends[1][1])).max(0.0);
        ends.map(|e| [e[0], e[1] + up, e[2]])
    }
}
/// A dead stem's twigs, weathered.
const GREY: V3 = [0.46, 0.43, 0.39];

/// Where a card of leaves goes on its shoot, as its form bears them: its foot, its way, the way it faces. `d`: its own draws.
fn placed(lay: Lay, s: &Shoot, (way, round, out): (V3, V3, V3), d: [f64; 6], long: f64) -> (V3, V3, V3) {
    let flat = |v: V3, n: V3| unit(sub(v, mul(n, dot(v, n))));
    let faced = |to: V3, up: V3| {
        let n = sub(up, mul(to, dot(up, to)));
        if length(n) < 1e-3 { any_across(to) } else { unit(n) }
    };
    match lay {
        // (Its twigs fanned round its shoot, their leaves turned out and up.)
        Lay::Fanned => {
            let to = unit(add(add(mul(way, 0.55), mul(round, 0.75)), mul(out, 0.3)));
            let up = add(mul(out, 0.6 + 0.4 * d[2]), [0.4 * (d[3] - 0.5), 0.55, 0.4 * (d[4] - 0.5)]);
            (add(mix(s.from, s.to, lerp(0.25, 1.0, d[2])), mul(to, -0.2 * long)), to, faced(to, up))
        }
        // (In one plane, near level, to both sides of its shoot.)
        Lay::Level => {
            let n = unit([0.75 * (d[2] - 0.5), 1.0, 0.75 * (d[3] - 0.5)]);
            let along = flat(add(way, mul(out, 0.3)), n);
            let side = mul(cross(n, along), if round[0] + round[2] > 0.0 { 1.0 } else { -1.0 });
            let to = unit(add(add(mul(along, 0.4 + 0.6 * d[4]), mul(side, 0.8)), [0.0, -0.12, 0.0]));
            (add(mix(s.from, s.to, lerp(0.3, 1.0, d[1])), mul(to, -0.1 * long)), to, n)
        }
        // (Along the shoot itself, hugging it: needles, scales, a heather's.)
        Lay::Along => {
            let to = unit(add(add(way, mul(round, 0.3 + 0.35 * d[2])), [0.0, 0.12, 0.0]));
            (add(mix(s.from, s.to, d[1]), mul(to, -0.3 * long)), to, faced(to, add(round, mul(out, 0.6))))
        }
        // (A rosette at the shoot's end: round it, open.)
        Lay::Whorled => {
            let open = 0.75 + 0.75 * d[2];
            let to = unit(add(mul(way, cos(open)), mul(round, sin(open))));
            (add(s.to, mul(way, -0.12 * long * d[1])), to, faced(to, way))
        }
    }
}
