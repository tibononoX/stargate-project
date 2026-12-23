// A skeleton's wood as it is to be drawn: its thick limbs (one smooth surface), the rest tubes, the thinnest a card each, as each end is; where each joint
// is on it. Every limb laid from its foot on: a bough drawn with fewer bends than it grew with leaves its side shoots behind, so each shoot starts where the
// wood it is on was drawn, not where it grew. None is ever left out, or what it bears would float.
use base::sums::{length, round};

use crate::grow::{Skeleton, V3, add, mul, sub, unit};

/// A length of thick wood: its chain's number, from where to where, how thick at each end.
#[derive(Clone, Copy)]
pub(crate) struct Seg {
    pub chain: u32,
    pub a: V3,
    pub b: V3,
    pub ra: f64,
    pub rb: f64,
}
pub(crate) struct Tube {
    pub pts: Vec<V3>,
    pub radii: Vec<f64>,
    pub sides: u32,
}
/// A twig card: from where to where, how thick its wood is there, m; whether others leave from it.
#[derive(Clone, Copy)]
pub(crate) struct TwigCard {
    pub a: V3,
    pub b: V3,
    pub r: f64,
    pub bears: bool,
}
pub(crate) struct Laid {
    pub segs: Vec<Seg>,
    pub tubes: Vec<Tube>,
    pub cards: Vec<TwigCard>,
    pub cell: f64,
}
/// A stem thinner than this at its foot, m, is a tube: a surface that fine was a million cells for a sapling a hand's breadth of wood in all.
const SEEDLING: f64 = 0.035;
/// How big a thing may be drawn at a height, against its size low down: a tree is seen from the ground, so what stands 20 m up is never nearer than 18 m.
pub(crate) fn coarse_at(high: f64) -> f64 {
    1.6f64.min(0.85f64.max(0.85 + (high - 5.0) / 24.0))
}

/// One limb being laid: a line of joints from where it leaves.
struct Line<'a> {
    t: &'a Skeleton,
    line: Vec<usize>,
    from: Option<V3>,
    /// Its first joint's own radius, where it leaves another (a side bough as thick where it leaves as it is after, not as its stem).
    own: Option<f64>,
}
impl Line<'_> {
    fn rad(&self, k: usize) -> f64 {
        match self.own {
            Some(r) if k == 0 => r * 1.08,
            _ => self.t.joints[self.line[k]].r,
        }
    }
    fn at(&self, k: usize) -> V3 {
        match self.from {
            Some(from) if k == 0 => from,
            _ if self.line[k] == 0 && self.t.lies.is_none() => [0.0, -0.3, 0.0],
            _ => self.t.joints[self.line[k]].p,
        }
    }
}

/// The wood's grid, m, and the thinnest limb that is a length of its surface.
fn grid_for(t: &Skeleton) -> (f64, f64) {
    let foot = t.joints[0].r;
    // (Never so coarse a grid that its trunk's own foot is lost in it; finer where it is broken: its splinters are no wider. The same at both levels.)
    let fine = if t.cuts.is_empty() { 0.15f64.min(0.045f64.max(foot * 0.28)) } else { 0.13f64.min(0.035f64.max(foot * 0.19)) };
    let cell = (foot * 0.55).min(fine);
    (cell, if foot < SEEDLING { f64::INFINITY } else { (cell * 1.13).max(t.slim.unwrap_or(foot) * 0.4) })
}
/// How many shoots' ends each joint bears.
fn ends_of(t: &Skeleton) -> Vec<f64> {
    let joints = &t.joints;
    let mut ends: Vec<f64> = joints.iter().map(|j| if j.main < 0 { 1.0 } else { 0.0 }).collect();
    // (A dead tree's fallen top has a foot of its own.)
    for i in (1..joints.len()).rev().filter(|i| joints[*i].parent >= 0) {
        ends[joints[i].parent as usize] += ends[i];
    }
    ends
}

/// `size`: how far a card goes on past its end, for its last leaves. `coarse`: so many times simpler.
pub(crate) fn lay_wood(t: &Skeleton, mid: bool, coarse: f64, size: f64) -> Laid {
    let joints = &t.joints;
    let (cell, thin) = grid_for(t);
    let mut out = Laid { segs: Vec::new(), tubes: Vec::new(), cards: Vec::new(), cell };
    let mut on: Vec<Option<V3>> = vec![None; joints.len()];
    let ends = ends_of(t);
    let mut chain = 0;
    for (i, j) in joints.iter().enumerate() {
        if j.parent >= 0 && joints[j.parent as usize].main == i as i32 {
            continue;
        }
        let from = if j.parent >= 0 { on[j.parent as usize] } else { None };
        if j.parent >= 0 && from.is_none() {
            continue;
        }
        let mut line = if j.parent >= 0 { vec![j.parent as usize, i] } else { vec![i] };
        while let Some(next) = line.last().map(|k| joints[*k].main).filter(|next| *next >= 0) {
            line.push(next as usize);
        }
        let l = Line { t, line, from, own: (j.parent >= 0).then_some(j.r) };
        let lies = |on: &mut Vec<Option<V3>>, k: usize, p: V3| {
            if k > 0 || l.from.is_none() {
                on[l.line[k]] = Some(p);
            }
        };
        let mut k = 0;
        while k + 1 < l.line.len() && l.rad(k + 1) >= thin {
            out.segs.push(Seg { chain, a: l.at(k), b: l.at(k + 1), ra: l.rad(k), rb: l.rad(k + 1) });
            lies(&mut on, k, l.at(k));
            lies(&mut on, k + 1, l.at(k + 1));
            k += 1;
        }
        chain += 1;
        let end = l.line.len() - 1;
        let tip = &joints[l.line[end]];
        let beyond = unit(sub(tip.p, joints[l.line[end.saturating_sub(1)]].p));
        // A thin one that bears few others: a card, straight from its foot to its end; what leaves it leaves from there.
        let twig = t.twigs.is_some_and(|twigs| j.order >= twigs) || (l.rad(0) < if mid { 0.016 } else { 0.005 } * coarse && ends[i] <= if mid { 4.0 } else { 2.0 } * coarse);
        if let (0, Some(from), true) = (k, from, twig) {
            let way = sub(tip.p, from);
            let long = Some(length(way)).filter(|l| *l != 0.0).unwrap_or(0.1);
            for q in 1..=end {
                on[l.line[q]] = Some(add(from, mul(way, q as f64 / end as f64)));
            }
            out.cards.push(TwigCard { a: from, b: add(from, mul(way, if tip.broke { 1.0 } else { 1.0 + (0.45 * size) / long })), r: l.rad(0), bears: ends[i] > 1.0 });
            continue;
        }
        // (A tube's end is a card of its own, from some joints back on it.)
        let tip_card = |out: &mut Laid, on: &[Option<V3>]| {
            let back = end.saturating_sub(2);
            let a = on[l.line[back]].or(from).unwrap_or(tip.p);
            if end > 0 && !tip.broke {
                out.cards.push(TwigCard { a, b: add(tip.p, mul(beyond, 0.45 * size)), r: l.rad(back), bears: false });
            }
        };
        let mut last = end;
        if mid && last > k + 1 && tip.sides.is_empty() && !tip.broke {
            last -= 1;
        }
        if last <= k {
            tip_card(&mut out, &on);
            continue;
        }
        // (Fewer bends and sides the higher it is.)
        let up = coarse_at(l.at(k)[1]) * coarse;
        let every = 1f64.max(round(if mid { 4.0 * coarse } else { (if l.rad(k) > 0.03 { 2.0 } else { 3.0 }) * up })) as usize;
        let mut kept: Vec<usize> = (k..last).step_by(every).collect();
        // (A snapped one as thick as it is to its last joint, then its blunt end.)
        if tip.broke && last == end && last > k && kept.last() != Some(&(last - 1)) {
            kept.push(last - 1);
        }
        kept.push(last);
        for pair in kept.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (pa, pb) = (l.at(a), l.at(b));
            for q in a..=b {
                lies(&mut on, q, add(pa, mul(sub(pb, pa), (q - a) as f64 / (b - a) as f64)));
            }
        }
        // (Begun a little inside the wood it goes on from, so no gap shows.)
        let mut pts: Vec<V3> = kept.iter().map(|q| l.at(*q)).collect();
        if k > 0 {
            pts[0] = add(pts[0], mul(sub(l.at(k - 1), l.at(k)), 0.3));
        }
        let r = l.rad(k);
        let sides = match () {
            () if mid && r > 0.09 => 5,
            () if mid && r > 0.045 => 4,
            () if mid => 3,
            () if r < 0.03 * up => 3,
            () if r < 0.06 * up => 4,
            () => 5,
        };
        out.tubes.push(Tube { pts, radii: kept.iter().enumerate().map(|(n, q)| l.rad(*q) * if n > 0 { 1.0 } else { 0.96 }).collect(), sides });
        tip_card(&mut out, &on);
    }
    out
}
