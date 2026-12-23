// A grown tree past its prime: a skeleton with what age takes from it. An ancient one has lost a few of its great boughs, broken off short, and bears dead
// bare wood at its top; a dead one has no leaves, and the longer it has been dead the less of it there is: its twigs first, its small boughs, its great ones
// broken; then its trunk goes: snapped, its top lying by it or hanging from the break, split down the middle, or fallen whole; a stump in the end.
use base::stream::Stream;
use base::sums::{asin, atan2, cos, length, power, round, sin, tan};

use super::breaks::Cut;
use super::order::sorted;
use super::{At, Joint, Lies, ROUND, Skeleton, V3, add, cross, dot, mul, rot, sub, unit};
use crate::age::Age;

/// A seed as the browser makes a whole number of any: its low 32 bits.
pub(crate) fn whole(x: f64) -> u32 {
    x as i64 as u32
}
type Marks = Vec<bool>;
fn marks(n: usize, which: impl IntoIterator<Item = usize>) -> Marks {
    let mut m = vec![false; n];
    for i in which {
        m[i] = true;
    }
    m
}
fn none(joints: &[Joint]) -> Marks {
    vec![false; joints.len()]
}
/// A joint's line on, and its shoots.
fn borne(j: &Joint) -> impl Iterator<Item = usize> + '_ {
    std::iter::once(j.main).chain(j.sides.iter().copied()).map(|k| k as usize)
}

/// How many shoots' ends each joint bears.
fn ends_of(joints: &[Joint]) -> Vec<f64> {
    let mut ends: Vec<f64> = joints.iter().map(|j| if j.main < 0 && j.sides.is_empty() { 1.0 } else { 0.0 }).collect();
    for i in (1..joints.len()).rev() {
        ends[joints[i].parent as usize] += ends[i];
    }
    ends
}
/// Wood so thick against its foot is torn across where it breaks; thinner, it is snapped short.
const THICK: f64 = 0.3;
/// Its joints without those `gone` and all they bore; `broke`: where a bough goes no further.
fn without(joints: &[Joint], gone: &[bool], broke: &[bool]) -> Vec<Joint> {
    let mut places = vec![-1 as At; joints.len()];
    let mut off = vec![false; joints.len()];
    let mut next = 0;
    for (i, j) in joints.iter().enumerate() {
        off[i] = gone[i] || (j.parent >= 0 && off[j.parent as usize]);
        if !off[i] {
            (places[i], next) = (next, next + 1);
        }
    }
    let place = |i: At| if i < 0 { -1 } else { places[i as usize] };
    let mut out: Vec<Joint> = Vec::with_capacity(next as usize);
    for (i, j) in joints.iter().enumerate().filter(|(i, _)| !off[*i]) {
        let mut kept = Joint { parent: place(j.parent), main: place(j.main), sides: j.sides.iter().map(|s| place(*s)).filter(|s| *s >= 0).collect(), far: 0, ..j.clone() };
        // (A thick one is torn across; a thin one snapped short, a blunt end no longer than it is thick: never a spike.)
        if broke[i] {
            (kept.broke, kept.bare) = (true, true);
            let on = (j.parent >= 0).then(|| &joints[j.parent as usize]);
            let r = on.map_or(0.0, |on| on.r);
            match on {
                Some(on) if j.r.max(0.8 * r) < THICK * joints[0].r => {
                    let along = sub(j.p, on.p);
                    let long = length(along);
                    kept.r = 0.3 * r;
                    kept.p = add(on.p, mul(along, 1f64.min((1.6 * r) / if long == 0.0 { 1.0 } else { long })));
                }
                _ => kept.r = j.r.max(0.87 * r),
            }
        }
        out.push(kept);
    }
    // (A line whose end is gone goes on as the thickest shoot left there, if it is near as thick as it.)
    for i in 0..out.len() {
        if out[i].main >= 0 || out[i].sides.is_empty() {
            continue;
        }
        let next = out[i].sides.iter().copied().reduce(|a, b| if out[b as usize].r > out[a as usize].r { b } else { a }).unwrap_or(-1);
        if out[i].broke || out[next as usize].r < 0.5 * out[i].r {
            continue;
        }
        out[i].main = next;
        out[i].sides.retain(|s| *s != next);
    }
    for i in (1..out.len()).rev() {
        if out[i].parent >= 0 {
            let (on, far) = (out[i].parent as usize, out[i].far + 1);
            out[on].far = out[on].far.max(far);
        }
    }
    // (The stub of a broken bough is bare as far as the next that lives.)
    for i in 0..out.len() {
        if !out[i].broke {
            continue;
        }
        let mut k = out[i].parent;
        while k > 0 && out[k as usize].sides.is_empty() {
            out[k as usize].bare = true;
            k = out[k as usize].parent;
        }
    }
    out
}
fn standing(t: &Skeleton, joints: Vec<Joint>) -> Skeleton {
    let (top, ends) = (joints.iter().fold(0f64, |s, j| s.max(j.p[1])), joints.iter().filter(|j| j.main < 0).count() as f64);
    Skeleton { joints, top, ends, ..t.clone() }
}
/// Where a joint's line and its shoots are cut: they are gone, it is broken there.
fn cut_at(joints: &[Joint], at: usize) -> (Marks, Marks) {
    (marks(joints.len(), borne(&joints[at])), marks(joints.len(), [at]))
}

/// How much of an ancient crown is dead wood.
const DEADWOOD: f64 = 0.14;
fn ancient(t: &Skeleton, r: &mut Stream) -> Skeleton {
    let joints = &t.joints;
    let ends = ends_of(joints);
    let all = ends[0];
    let (mut gone, mut broke) = (none(joints), none(joints));
    let side = |of: &[Joint], i: usize| of[i].parent >= 0 && of[of[i].parent as usize].main != i as At;
    // One to three great boughs, each 3 to 12 % of its crown, broken two to four joints out.
    let mut great: Vec<usize> =
        (0..joints.len()).filter(|i| side(joints, *i) && joints[*i].order == 1 && ends[*i] > 0.03 * all && ends[*i] < 0.12 * all && joints[*i].p[1] < 0.75 * t.top).collect();
    let mut n = 1 + (3.0 * r.share()) as u32;
    while n > 0 && !great.is_empty() {
        n -= 1;
        let mut at = great.remove((r.share() * great.len() as f64) as usize);
        let mut k = 1 + (3.0 * r.share()) as u32;
        while k > 0 && joints[at].main >= 0 {
            (at, k) = (joints[at].main as usize, k - 1);
        }
        if joints[at].main < 0 {
            continue;
        }
        for s in borne(&joints[at]) {
            gone[s] = true;
        }
        broke[at] = true;
    }
    let mut left = without(joints, &gone, &broke);
    let bears = ends_of(&left);
    // Its highest boughs dead, some at a time, till enough of it is; most of their twigs gone.
    let high: Vec<usize> = (0..left.len()).filter(|i| side(&left, *i) && left[*i].p[1] > 0.68 * t.top && bears[*i] >= 2.0 && bears[*i] < 0.06 * all).collect();
    let high = sorted(high, &mut |a, b| left[*b].p[1] * (1.0 + 0.3 * r.share()) - left[*a].p[1] < 0.0);
    let mut some = 0.0;
    for i in high {
        if some > DEADWOOD * all {
            break;
        }
        if left[i].bare {
            continue;
        }
        some += bears[i];
        let mut on = vec![i];
        while let Some(j) = on.pop() {
            left[j].bare = true;
            on.extend(left[j].sides.iter().map(|s| *s as usize));
            if left[j].main >= 0 {
                on.push(left[j].main as usize);
            }
        }
    }
    let twigs: Marks = left.iter().map(|j| j.bare && !j.broke && j.far < 2 && r.share() < 0.6).collect();
    let mut old = without(&left, &twigs, &none(&left));
    let foot = old[0].r;
    // (Its stem has thickened for centuries; its last shoots are as thin as any tree's.)
    for j in &mut old {
        j.r = 0.006f64.max(j.r * (0.3 + 0.7 * power(j.r / foot, 0.45)));
    }
    standing(t, old)
}

/// Wood so thick, m from its middle, may bear a young tree.
const WIDE: f64 = 0.2;
/// How a dead tree stands, or lies.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fate {
    Whole,
    Snapped,
    Hanging,
    Split,
    Fallen,
    Stump,
}
/// By how long it has been dead (0 to 1) and a draw: the freshest stand whole, the oldest are stumps.
fn fate_of(long: f64, u: f64) -> Fate {
    match () {
        () if long < 0.22 => Fate::Whole,
        () if long > 0.88 => Fate::Stump,
        () if u < 0.34 => Fate::Snapped,
        () if u < 0.48 => Fate::Hanging,
        () if u < 0.66 => Fate::Split,
        () => Fate::Fallen,
    }
}
/// The joints from one on, as a skeleton of their own (its own the first), and the rest without them.
fn parted(joints: &[Joint], from: usize) -> (Vec<Joint>, Vec<Joint>) {
    let mut mine = none(joints);
    let mut places = vec![-1 as At; joints.len()];
    let mut next = 0;
    for (i, j) in joints.iter().enumerate() {
        mine[i] = i == from || (j.parent >= 0 && mine[j.parent as usize]);
        if mine[i] {
            (places[i], next) = (next, next + 1);
        }
    }
    let place = |i: At| if i < 0 { -1 } else { places[i as usize] };
    let apart = |(i, j): (usize, &Joint)| Joint {
        parent: if i == from { -1 } else { place(j.parent) },
        main: place(j.main),
        sides: j.sides.iter().map(|s| place(*s)).filter(|s| *s >= 0).collect(),
        ..j.clone()
    };
    let off = joints.iter().enumerate().filter(|(i, _)| mine[*i]).map(apart).collect();
    (without(joints, &mine, &marks(joints.len(), [joints[from].parent as usize])), off)
}
/// The joints of its trunk, from its foot up.
fn trunk_of(joints: &[Joint], from: usize) -> Vec<usize> {
    let mut line = vec![from];
    while joints[line[line.len() - 1]].main >= 0 {
        line.push(joints[line[line.len() - 1]].main as usize);
    }
    line
}
fn last_of(joints: &[Joint], from: usize) -> usize {
    *trunk_of(joints, from).last().unwrap_or(&from)
}
/// Joints carried: what would be under the ground gone, with all it bore.
fn carried(put: Vec<Joint>) -> Vec<Joint> {
    let stem = marks(put.len(), trunk_of(&put, 0));
    let low: Marks = put.iter().enumerate().map(|(i, j)| !stem[i] && j.p[1] < 0.02).collect();
    if low.contains(&true) { without(&put, &low, &none(&put)) } else { put }
}
fn moved(joints: &[Joint], to: impl Fn(V3) -> V3) -> Vec<Joint> {
    joints.iter().map(|j| Joint { p: to(j.p), ..j.clone() }).collect()
}
/// Two skeletons as one, the second with its own foot.
fn both(mut a: Vec<Joint>, b: &[Joint]) -> Vec<Joint> {
    let by = a.len() as At;
    let shift = |i: At| if i < 0 { -1 } else { i + by };
    a.extend(b.iter().map(|j| Joint { parent: shift(j.parent), main: shift(j.main), sides: j.sides.iter().map(|s| s + by).collect(), ..j.clone() }));
    a
}
/// A trunk laid down: from where its thick end is, along `flat`, resting on the ground or falling to it.
fn laid(joints: &[Joint], from: V3, flat: V3, long: f64) -> Vec<Joint> {
    let line = trunk_of(joints, 0);
    let cut = line.iter().copied().find(|i| length(sub(joints[*i].p, joints[0].p)) > long).filter(|i| joints[*i].main >= 0);
    let cut_short;
    let some: &[Joint] = match cut {
        Some(at) => {
            let (gone, broke) = cut_at(joints, at);
            cut_short = without(joints, &gone, &broke);
            &cut_short
        }
        None => joints,
    };
    let end = &some[last_of(some, 0)];
    let chord = sub(end.p, some[0].p);
    let far = length(chord);
    // (Its thin end on the ground, its thick end where it was said to be.)
    let down = asin((-0.95f64).max(0.95f64.min((from[1] - 0.75 * end.r) / if far == 0.0 { 1.0 } else { far })));
    let way = unit(add(mul(flat, cos(down)), [0.0, -sin(down), 0.0]));
    let was = unit(chord);
    let axis = cross(was, way);
    let turn = atan2(length(axis), dot(was, way));
    let about = if length(axis) > 1e-6 { unit(axis) } else { [1.0, 0.0, 0.0] };
    let foot = some[0].p;
    let mut lain = moved(some, |p| add(from, rot(sub(p, foot), about, turn)));
    // (Its trunk on the ground, never in it: lifted there with all it bears.)
    let stem = marks(some.len(), trunk_of(some, 0));
    let mut lift = vec![0.0; lain.len()];
    for i in 0..lain.len() {
        lift[i] = if stem[i] { 0f64.max(0.7 * lain[i].r - lain[i].p[1]) } else { lift[lain[i].parent as usize] };
        // (The trunk's line is kept as it was laid: `carried` reads it before any is lifted.)
    }
    let stem_line = trunk_of(&lain, 0);
    for (j, up) in lain.iter_mut().zip(&lift) {
        j.p = add(j.p, [0.0, *up, 0.0]);
    }
    debug_assert_eq!(stem_line, trunk_of(&lain, 0));
    carried(lain)
}
/// Where its thick wood ends broken, for its surface to be cut there.
fn cuts_of(joints: &[Joint], seed: f64) -> Vec<Cut> {
    let foot = joints[0].r;
    let way = |a: At, b: At| unit(sub(joints[b as usize].p, joints[a as usize].p));
    let mut out = Vec::new();
    for (i, j) in joints.iter().enumerate() {
        let at = i as At;
        if j.main < 0 && j.broke && j.r >= THICK * foot && j.parent >= 0 {
            let along = way(j.parent, at);
            out.push(Cut { p: sub(j.p, mul(along, 0.2 * j.r)), way: along, r: j.r, seed: seed + i as f64, rough: 1.0, across: None, open: None });
        }
        // (A log's thick end.)
        if i > 0 && j.parent < 0 && j.main >= 0 {
            out.push(Cut { p: add(j.p, mul(way(at, j.main), 0.25 * j.r)), way: way(j.main, at), r: j.r, seed: seed + i as f64, rough: 0.8, across: None, open: None });
        }
    }
    out
}
/// What a break would cut through beside it, gone whole with all it bears: half a bough would hang in the air.
fn clear(joints: Vec<Joint>, cuts: &[Cut]) -> Vec<Joint> {
    let mut own = none(&joints);
    for (i, _) in joints.iter().enumerate().filter(|(_, j)| j.parent < 0) {
        for k in trunk_of(&joints, i) {
            own[k] = true;
        }
    }
    let through: Vec<&Cut> = cuts.iter().filter(|c| c.across.is_none()).collect();
    let gone: Marks = joints.iter().enumerate().map(|(i, j)| !own[i] && j.parent >= 0 && through.iter().any(|c| c.at(j.p) > -1.2 * j.r)).collect();
    if gone.contains(&true) { without(&joints, &gone, &none(&joints)) } else { joints }
}

/// A dead tree as it is being undone.
struct Dying<'a> {
    t: &'a Skeleton,
    r: &'a mut Stream,
    seed: f64,
    last: Vec<Joint>,
    /// Its foot's radius, the way it falls or leans.
    foot: f64,
    flat: V3,
    cuts: Vec<Cut>,
    lies: Option<Lies>,
    perch: Option<V3>,
    end: Option<V3>,
}
impl Dying<'_> {
    /// The joint of its trunk nearest so high, never its first two or its last.
    fn high(&self, y: f64) -> usize {
        let trunk = trunk_of(&self.last, 0);
        let near = |i: usize| (self.last[i].p[1] - y).abs();
        trunk[2..trunk.len() - 2].iter().fold(trunk[2], |s, i| if near(*i) < near(s) { *i } else { s })
    }
    /// Over whole, its torn roots up; its top gone to pieces.
    fn fallen(&mut self) {
        let (foot, top) = (self.foot, self.t.top);
        let up = 1.15 * foot;
        let long = (0.45 + 0.25 * self.r.share()) * top;
        self.last = laid(&self.last, [0.0, up, 0.0], self.flat, long);
        let last = &self.last;
        let lies = Lies { at: [0.0, up, 0.0], up: unit(sub(last[last[0].main as usize].p, last[0].p)) };
        self.cuts.push(Cut { p: sub(lies.at, mul(lies.up, 0.3 * foot)), way: mul(lies.up, -1.0), r: 1.1 * foot, seed: self.seed + 7.0, rough: 0.45, across: None, open: None });
        self.lies = Some(lies);
        let trunk = trunk_of(last, 0);
        self.end = Some(last[trunk[trunk.len() - 1]].p);
        let half = &last[trunk[(trunk.len() as f64 * (0.3 + 0.3 * self.r.share())) as usize]];
        if half.r > WIDE {
            self.perch = Some([half.p[0], half.p[1] + 0.8 * half.r, half.p[2]]);
        }
    }
    /// Down its middle: one half goes on up, the other leans away, broken off short.
    fn split(&mut self) {
        let share = 0.12 + 0.12 * self.r.share();
        let at = self.high(share * self.t.top);
        let (p, whole, flat) = (self.last[at].p, self.last[at].r, self.flat);
        let side = cross([0.0, 1.0, 0.0], flat);
        let lean = 0.16 + 0.1 * self.r.share();
        let (left, off) = parted(&self.last, self.last[at].main as usize);
        let thin: Vec<Joint> = off.iter().map(|j| Joint { r: 0.74 * j.r, ..j.clone() }).collect();
        let mut halves = Vec::new();
        for s in [1.0, -1.0] {
            let line = trunk_of(&thin, 0);
            let share = if s > 0.0 { 0.62 + 0.3 * self.r.share() } else { 0.22 + 0.16 * self.r.share() };
            let stop = line[(line.len() - 1).min(2.max(round(line.len() as f64 * share) as usize))];
            let some = if thin[stop].main < 0 {
                thin.clone()
            } else {
                let (gone, broke) = cut_at(&thin, stop);
                without(&thin, &gone, &broke)
            };
            let own = if s > 0.0 { some } else { without(&some, &some.iter().enumerate().map(|(i, j)| i > 0 && j.order > 0).collect::<Marks>(), &none(&some)) };
            // (`carried` reads the trunk's line, which moving leaves as it is.)
            halves.push(carried(moved(&own, |q| add(p, rot(add(sub(q, p), mul(flat, 0.3 * whole * s)), side, s * lean)))));
        }
        // (The joint they part from, whole again: the end of what is left of its trunk.)
        let on = last_of(&left, 0);
        let mut last = left;
        (last[on].p, last[on].r, last[on].broke) = (p, whole, false);
        for half in &halves {
            let from = last.len() as At;
            last = both(last, half);
            last[from as usize].parent = on as At;
            if last[on].main < 0 {
                last[on].main = from;
            } else {
                last[on].sides.push(from);
            }
        }
        self.last = last;
        self.cuts.push(Cut {
            p: sub(p, [0.0, 0.5 * self.foot, 0.0]),
            way: [0.0, 1.0, 0.0],
            r: whole,
            seed: self.seed + 7.0,
            rough: 1.0,
            across: Some(flat),
            open: Some(0.8 * tan(lean)),
        });
    }
    /// Broken across: its top by it, or hanging from the break to the ground; a stump's long rotted away.
    fn snapped(&mut self, fate: Fate) {
        let (foot, flat, tall) = (self.foot, self.flat, self.t.top);
        let share = match fate {
            Fate::Stump => 0.05 + 0.12 * self.r.share(),
            Fate::Hanging => 0.16 + 0.16 * self.r.share(),
            _ => 0.2 + 0.4 * self.r.share(),
        };
        let at = self.high(share * tall);
        let (left, off) = parted(&self.last, self.last[at].main as usize);
        let top = self.last[at].clone();
        let mut last = left;
        // (Too short to reach the ground from there, it fell.)
        let reaches = length(sub(off[last_of(&off, 0)].p, off[0].p)) > 1.2 * top.p[1];
        let (hangs, fell) = (fate == Fate::Hanging && reaches, fate == Fate::Snapped || (fate == Fate::Hanging && !reaches));
        if hangs {
            last = both(last, &laid(&off, add(top.p, mul(flat, 0.55 * top.r)), flat, 2.6 * top.p[1] + 1.0));
        }
        if fell {
            let out = mul(flat, 1.2 * foot + 0.4 + self.r.share());
            let aside = mul(cross([0.0, 1.0, 0.0], flat), (self.r.share() - 0.5) * 2.0 * foot);
            last = both(last, &laid(&off, add(out, add([0.0, 0.75 * off[0].r, 0.0], aside)), flat, 0.34 * tall));
        }
        let log = last.iter().enumerate().position(|(i, j)| i > 0 && j.parent < 0);
        let line = log.map_or(Vec::new(), |log| trunk_of(&last, log));
        if let Some(end) = line.last() {
            self.end = Some(last[*end].p);
        }
        // (On its stump, low enough and wide enough to bear one; on a tall one's top, if it lies there.)
        let on = (fell && !line.is_empty()).then(|| &last[line[(0.4 * line.len() as f64) as usize]]);
        self.perch = if top.p[1] < 2.6 && top.r > WIDE {
            Some([top.p[0], top.p[1] - 0.1 * top.r, top.p[2]])
        } else {
            on.filter(|on| on.r > WIDE).map(|on| [on.p[0], on.p[1] + 0.8 * on.r, on.p[2]])
        };
        self.last = last;
    }
}
/// Its boughs: the small ones go first, the great ones break; then its twigs. What is left, and its fate.
fn bared(t: &Skeleton, r: &mut Stream) -> (Vec<Joint>, Fate) {
    let joints = &t.joints;
    let ends = ends_of(joints);
    let (mut gone, mut broke) = (none(joints), none(joints));
    // How long it has been dead, 0 to 1; what has come of it.
    let long = r.share();
    let by = |soon: f64, late: f64| soon + (late - soon) * long;
    let fate = fate_of(long, r.share());
    for (i, j) in joints.iter().enumerate() {
        if j.parent < 0 || joints[j.parent as usize].main == i as At {
            continue;
        }
        let bears = ends[i];
        if r.share() < if bears < 4.0 { by(0.2, 0.95) } else { by(0.03, 0.5) } {
            gone[i] = true;
            continue;
        }
        if bears >= 4.0 && r.share() < by(0.15, 0.8) {
            let (mut at, mut k) = (i, 1 + (5.0 * r.share()) as u32);
            while k > 0 && joints[at].main >= 0 {
                (at, k) = (joints[at].main as usize, k - 1);
            }
            if joints[at].main >= 0 {
                for s in borne(&joints[at]) {
                    gone[s] = true;
                }
                broke[at] = true;
            }
        }
    }
    let bared = without(joints, &gone, &broke);
    let twigs: Marks = bared.iter().enumerate().map(|(i, j)| i > 0 && !j.broke && j.far < 2 && r.share() < by(0.25, 1.0)).collect();
    let mut last = without(&bared, &twigs, &none(&bared));
    // Where its trunk thins at once, all its great boughs gone: broken there, no whisker left standing on it.
    // (Not at the foot several trunks share: each is thinner than it.)
    let goes_on = |j: &Joint| power(borne(j).fold(0.0, |s, k| s + power(last[k].r, 2.35)), 1.0 / 2.35);
    let thins = trunk_of(&last, 0).into_iter().find(|i| *i > 0 && last[*i].main >= 0 && last[*i].r > THICK * last[0].r && goes_on(&last[*i]) < 0.6 * last[*i].r);
    if let Some(thins) = thins {
        let (gone, broke) = cut_at(&last, thins);
        last = without(&last, &gone, &broke);
    }
    (last, fate)
}
fn dead(t: &Skeleton, r: &mut Stream, seed: f64) -> Skeleton {
    let (last, fate) = bared(t, r);
    let a = ROUND * r.share();
    let long = trunk_of(&last, 0).len();
    let mut d = Dying { t, seed, foot: last[0].r, flat: [cos(a), 0.0, sin(a)], last, r, cuts: Vec::new(), lies: None, perch: None, end: None };
    if long > 6 {
        match fate {
            Fate::Whole => {}
            Fate::Fallen => d.fallen(),
            Fate::Split => d.split(),
            _ => d.snapped(fate),
        }
    }
    let Dying { last, mut cuts, lies, perch, end, foot, .. } = d;
    let all: Vec<Cut> = cuts.iter().copied().chain(cuts_of(&last, seed)).collect();
    let mut last = clear(last, &all);
    // (Its boughs gone, its wood does not thin at once where they left: so much a joint at most.)
    for i in 0..last.len() {
        last[i].bare = true;
        if last[i].main >= 0 {
            let (r, next) = (last[i].r, last[i].main as usize);
            last[next].r = if last[next].broke && r < THICK * foot { 0.3 * r } else { last[next].r.max(0.87 * r) };
        }
    }
    cuts.extend(cuts_of(&last, seed));
    Skeleton { cuts, lies, perch, end, ..standing(t, last) }
}

/// A skeleton as its age has left it: the others as they grew. `seed`: the tree's own number, as today's makes it (any size).
pub(crate) fn aged_by(t: Skeleton, age: Age, seed: f64) -> Skeleton {
    match age {
        Age::Dead => dead(&t, &mut Stream::new(whole(seed), 52), seed),
        Age::Ancient | Age::Relic => {
            let old = ancient(&t, &mut Stream::new(whole(seed), 51));
            if age == Age::Relic { dead(&old, &mut Stream::new(whole(seed), 53), seed) } else { Skeleton { cuts: cuts_of(&old.joints, seed), ..old } }
        }
        _ => t,
    }
}
