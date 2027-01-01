//! A shrub grown bud by bud, as a crown is (`super`: the same room, buds, shared vigour and shade), but from the foot: its stems sprout there over the
//! years, near equals, each going its own way (straight up, out in a vase, arched over to the ground, along it) before its side shoots take the room in
//! the shrub's outline; some die and stay, grey and bare, among the living (docs/plant-maker-plan/09-bushes.md, "What a shrub is": basitony). Sizes in
//! metres, any size: its joints are as long as its room asks, some hundreds a shrub, a hand's breadth of heather as a hazel five metres high.
use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{cbrt, cos, power, sin};

use super::{Cells, Crown, GOLDEN, Room, fell};
use crate::grow::{At, ROUND, Skeleton, V3, add, joint, laid, mul, outline_at, unit};
use crate::species::Genes;

/// How far from upright's own line a place is, m.
fn off_line(p: V3) -> f64 {
    (p[0] * p[0] + p[2] * p[2]).sqrt()
}

/// How many joints' cubes its room is cut into (`Bush::fine` times as many): it grows a fifth to a quarter as many; the most it may have: past that it
/// stops growing.
const CUBES: f64 = 2600.0;
const MOST: usize = 1800;
/// Its wood's pipes, as the trees' (`super::super::thick`).
const PIPE: f64 = 2.35;

/// How one shrub grows. `high`, `wide`: m; its outline as a crown's (`outline_at`: where it is widest, how full under and over that, how flat); `base`:
/// the share of its height no shoot leaves its stems under.
///
/// Its stems: how many, how far out their feet stand (a share of its half width) and how much of its middle is empty of them (0 to 1); how far they lean
/// from upright, its middle's and its rim's, and how much farther their tips are turned, radians (under 0: up again); how long they go, times its height
/// (0: to its outline); how much of that by themselves, before they fork as the room has it.
///
/// Its shoots: how they leave (radians), two at a joint or one; how much its leaders have of its vigour, how they turn up or down, how much they wander;
/// how many times they fork; how many of its shoots end each year, in a flower or dead, those under their ends going on (a fork, or a crook); how dark a
/// bough may be before it falls; how fine its joints are; its years; how many of its stems are dead; how thick a stem
/// is at its foot, its radius a share of its height. `wind`: how much its side to -x is shorn and all of it blown to +x, 0 to 1; `cut`: how high it is
/// bitten level, a share of its height (1: not).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bush {
    pub high: f64,
    pub wide: f64,
    pub outline: [f64; 4],
    pub base: f64,
    pub stems: u32,
    pub feet: f64,
    pub hollow: f64,
    pub lean: [f64; 2],
    pub bend: f64,
    pub long: f64,
    pub reach: f64,
    pub angle: f64,
    pub pairs: bool,
    pub lead: f64,
    pub rise: f64,
    pub wander: f64,
    pub orders: u32,
    pub forks: f64,
    pub shed: f64,
    pub fine: f64,
    pub years: u32,
    pub dead: f64,
    pub thick: f64,
    pub wind: f64,
    pub cut: f64,
}
impl Bush {
    /// Its joints' length, m: so many of them fill its outline.
    fn step(&self) -> f64 {
        let g = self.genes();
        let mean = (0..16).fold(0.0, |s, i| s + power(outline_at(&g, (f64::from(i) + 0.5) / 16.0), 2.0)) / 16.0;
        let room = PI * power(0.5 * self.wide, 2.0) * self.high * (1.0 - self.base) * mean;
        cbrt(room / (CUBES * self.fine)).min(0.6 * self.high).max(self.high / 34.0)
    }
    /// What the crown's own parts read of it.
    fn genes(&self) -> Genes {
        let [widest, under, over, flat] = self.outline;
        Genes {
            tall: self.high,
            wide: self.wide,
            base: self.base,
            foot: self.thick * self.high,
            widest,
            under,
            over,
            flat,
            lead: self.lead,
            angle: self.angle,
            space: 0.5,
            rise: self.rise,
            rise_side: self.rise,
            shed: self.shed,
            stems: self.stems,
            bottle: 0.0,
            stilts: 0.0,
            planks: 0.0,
            wander: self.wander,
            crook: 0.0,
            lop: 0.6,
            years: f64::from(self.years),
            vigour: 3.5,
        }
    }
}

/// One of its stems as it grows: its foot, its end; which way it goes, how far from upright, how much more its tip; how many joints it means to grow, has
/// grown, gains a year; its year, the year it dies; whether it still goes its own way.
struct Stem {
    foot: usize,
    at: usize,
    out: V3,
    lean: f64,
    long: f64,
    done: u32,
    pace: u32,
    born: u32,
    dies: Option<u32>,
    goes: bool,
}

/// A shrub of its seed: its joints, the first a foot of nothing, each stem's own first joint with no parent; the dead ones bare.
pub fn grow(seed: u32, b: &Bush) -> Skeleton {
    let (g, step) = (b.genes(), b.step());
    let (high, half, y0) = ((b.high - 0.5 * step).max(0.6 * b.high), (0.5 * b.wide - 0.8 * step).max(0.6 * step), b.high * b.base);
    let room = Room { cell: 4.0 * step, cells: Cells::default(), at: Vec::new(), taken: 0 };
    let mut c = Crown { g: &g, r: Stream::new(seed, 7), step, high, half, y0, led: b.lead > 0.52, stems: b.stems, turn: 0.0, floor: (0.35 * step).min(0.3 * b.high), spurt: 2.0, n: Vec::new(), room };
    c.fill();
    let blown = |p: V3| b.wind * (0.5 - 0.5 * (p[0] / half).clamp(-1.0, 1.0));
    // (Shorn to a slope up the lee; bitten level, but for what got away in its middle.)
    let left = |p: V3| p[1] <= high * (1.0 - 0.7 * blown(p)) && (p[1] <= b.cut * high || off_line(p) < 0.18 * half);
    let at = &c.room.at;
    #[allow(clippy::iter_over_hash_type, reason = "each cell is thinned by itself: their order changes nothing")]
    for cell in c.room.cells.values_mut() {
        cell.retain(|i| left(at[*i as usize]));
    }
    joint(&mut c.n, [0.0; 3], [0.0, 1.0, 0.0], -1, 0, 0);
    c.n[0].tip = false;
    let (mut waits, mut stems) = (planted(&mut c.r, b, step, half), Vec::new());
    waits.reverse();
    for year in 0..b.years {
        while waits.last().is_some_and(|s| s.born <= year) {
            let Some(mut s) = waits.pop() else { break };
            c.sprout(&mut s, b);
            stems.push(s);
        }
        for s in stems.iter_mut().filter(|s| s.goes) {
            c.lengthen(s, b, year, left);
        }
        for s in stems.iter_mut().filter(|s| s.dies == Some(year)) {
            c.stopped(s.foot);
            s.goes = false;
        }
        let buds = c.seen(year as i32);
        let grown = c.shared(&buds);
        for (k, long) in grown {
            c.shoot(&buds[k], long, year as i32);
        }
        if b.forks > 0.0 {
            c.ended(b.forks, year as i32);
        }
        if b.orders < 9 {
            c.held(b.orders);
        }
        c.shaded(year as i32);
        if c.n.len() > MOST {
            break;
        }
    }
    let dead: Vec<usize> = stems.iter().filter(|s| s.dies.is_some_and(|y| y < b.years)).map(|s| s.foot).collect();
    done(c, b, &dead)
}

/// Its stems in the order they come: a third of them at once, the others over its years, round its foot by the golden angle, the later the more its
/// middle's; some to die before its last years.
fn planted(r: &mut Stream, b: &Bush, step: f64, half: f64) -> Vec<Stem> {
    let n = b.stems.max(1);
    let turn = r.share() * ROUND;
    let mut all: Vec<Stem> = (0..n)
        .map(|i| {
            let d: [f64; 7] = core::array::from_fn(|_| r.share());
            let along = (f64::from(i) + 0.15 + 0.7 * d[0]) / f64::from(n);
            let u = if n == 1 { 0.0 } else { (b.hollow * b.hollow + (1.0 - b.hollow * b.hollow) * along).sqrt() };
            let az = turn + GOLDEN * f64::from(i) + 0.6 * (d[1] - 0.5);
            let out = [cos(az), 0.0, sin(az)];
            let nth = (f64::from(i) * 0.618 + 0.3) % 1.0;
            let born = if n < 4 || nth < 0.4 { 0 } else { (0.75 * f64::from(b.years) * (nth - 0.4) / 0.6) as u32 };
            let dead = n > 3 && d[2] < b.dead;
            let foot = mul(out, u * half * b.feet);
            let long = if b.long > 0.0 { b.long * b.high * (0.7 + 0.45 * d[3]) } else { 1.35 * b.high } / step;
            Stem {
                foot: 0,
                at: 0,
                out: [foot[0], az, foot[2]],
                lean: (b.lean[0] + (b.lean[1] - b.lean[0]) * u) * (0.75 + 0.5 * d[4]),
                long,
                done: 0,
                pace: (long / (0.4 * f64::from(b.years))).ceil().max(1.0) as u32,
                born,
                dies: dead.then_some((f64::from(b.years) * (0.45 + 0.4 * d[5])) as u32).filter(|y| *y > born + 1),
                goes: true,
            }
        })
        .collect();
    // (However unlucky, most of its stems live.)
    let most = (all.len() - 1) / 2;
    all.iter_mut().filter(|s| s.dies.is_some()).skip(most).for_each(|s| s.dies = None);
    all.sort_by_key(|s| s.born);
    all
}
/// The way a stem goes at `t` along it: as far from upright as it leans, then as its tip turns; blown to the lee.
fn aim(s: &Stem, b: &Bush, t: f64) -> V3 {
    let a = s.lean + b.bend * power(t.clamp(0.0, 1.0), 1.4);
    unit([s.out[0] * sin(a) + 0.8 * b.wind * (0.3 + t), cos(a), s.out[2] * sin(a)])
}

impl Crown<'_> {
    /// A new stem at its foot.
    fn sprout(&mut self, s: &mut Stem, b: &Bush) {
        let ([x, az, z], first) = (s.out, self.n[0].main < 0);
        s.out = [cos(az), 0.0, sin(az)];
        let way = aim(s, b, 0.0);
        let i = joint(&mut self.n, [x, 0.0, z], way, 0, 0, s.born as i32);
        self.n[i].tip = false;
        if first {
            self.n[0].main = i as At;
        } else {
            self.n[0].sides.push(i as At);
        }
        (s.foot, s.at) = (i, i);
    }
    /// A year of a stem that goes its own way: till its length, or its outline's edge; then its end is a bud among the others.
    fn lengthen(&mut self, s: &mut Stem, b: &Bush, year: u32, left: impl Fn(V3) -> bool) {
        for _ in 0..s.pace {
            let t = f64::from(s.done) / s.long;
            // (One that goes to its outline, not before it is in its crown's room: under that, no bud finds any. Never without end.)
            if t >= b.reach && (b.long > 0.0 || self.roomy(self.n[s.at].p) || t > 1.6) {
                (s.goes, self.n[s.at].tip) = (false, b.reach < 1.0);
                return;
            }
            let wild = self.wild(self.g.wander);
            let way = unit(add(add(mul(self.n[s.at].way, 0.5), aim(s, b, t)), wild));
            let from = self.n[s.at].p;
            let mut p = add(from, mul(way, self.step));
            p[1] = p[1].max(self.floor);
            // (At its outline's side before it bears any shoot: up along it, to the light.)
            if b.long <= 0.0 && p[1] < self.y0 && off_line(p) > self.half {
                p = [from[0], from[1] + self.step, from[2]];
            }
            if (b.long <= 0.0 && !self.within(p)) || !left(p) {
                s.goes = false;
                return;
            }
            let i = joint(&mut self.n, p, way, s.at as At, 0, year as i32);
            self.n[s.at].main = i as At;
            self.n[i].tip = false;
            (s.at, s.done) = (i, s.done + 1);
            if p[1] >= self.y0 {
                self.budded(i, b.pairs);
            }
        }
    }
    /// Whether a place is in its outline, or under it: a stem goes its way under where it is widest.
    fn within(&self, p: V3) -> bool {
        let t = (p[1] - self.y0) / (self.high - self.y0);
        t <= 1.0 && off_line(p) <= 1.08 * self.half * if t > self.g.widest { outline_at(self.g, t) } else { 1.0 }
    }
    /// Whether a place is in its crown's own room, where its buds find some to grow into.
    fn roomy(&self, p: V3) -> bool {
        let t = (p[1] - self.y0) / (self.high - self.y0);
        t >= 0.0 && off_line(p) <= self.half * outline_at(self.g, t.min(1.0)) + 2.0 * self.step
    }
    /// A joint's bud, or its two, one across from the other, each pair across the last.
    fn budded(&mut self, i: usize, pairs: bool) {
        self.bud(i);
        if pairs {
            let was = self.turn;
            self.turn = was + 0.5 * ROUND - GOLDEN;
            self.bud(i);
            self.turn = was + 0.25 * ROUND - GOLDEN;
        }
    }
    /// A stem dead: nothing of it grows any more.
    fn stopped(&mut self, foot: usize) {
        let mut left = vec![foot];
        while let Some(i) = left.pop() {
            let n = &mut self.n[i];
            n.tip = false;
            n.buds.clear();
            left.extend(n.sides.iter().chain((n.main >= 0).then_some(&n.main)).map(|c| *c as usize));
        }
    }
    /// So many of the shoots grown this year stop at their ends: the buds beside them take over.
    fn ended(&mut self, share: f64, year: i32) {
        for n in self.n.iter_mut().filter(|n| n.tip && n.born > year) {
            n.tip = self.r.share() >= share;
        }
    }
    /// No shoot forks more often than so many times.
    fn held(&mut self, orders: u32) {
        for n in self.n.iter_mut().filter(|n| n.order >= orders) {
            n.buds.clear();
        }
    }
}

/// Its living joints and its dead stems' bare ones, each stem from its own foot; how thick: by what each bears, a stem the thicker the more it does.
fn done(mut c: Crown<'_>, b: &Bush, dead: &[usize]) -> Skeleton {
    // (A dead stem has lost its top, and half of its twigs.)
    for foot in dead {
        let mut line = vec![*foot];
        while let Some(next) = line.last().map(|i| c.n[*i].main).filter(|i| *i >= 0) {
            line.push(next as usize);
        }
        let at = ((0.4 + 0.45 * c.r.share()) * line.len() as f64) as usize;
        if at > 1 && at < line.len() {
            fell(&mut c.n, line[at]);
            c.n[line[at - 1]].main = -1;
        }
    }
    let mut bare = vec![false; c.n.len()];
    let mut left: Vec<usize> = dead.to_vec();
    while let Some(i) = left.pop() {
        bare[i] = true;
        let n = &c.n[i];
        left.extend(n.sides.iter().chain((n.main >= 0).then_some(&n.main)).map(|k| *k as usize));
    }
    for (i, _) in bare.iter().enumerate().skip(1).filter(|(_, bare)| **bare) {
        let on = c.n[i].parent as usize;
        if !c.n[i].dead && c.n[i].order > c.n[on].order && c.n[i].order > 1 && c.r.share() < 0.5 {
            fell(&mut c.n, i);
        }
    }
    let mut places = vec![-1 as At; c.n.len()];
    let mut living = Vec::with_capacity(c.n.len());
    for (i, n) in c.n.iter().enumerate().filter(|(_, n)| !n.dead) {
        places[i] = living.len() as At;
        living.push(n);
    }
    let mut joints = laid(&living, &places);
    for (j, old) in joints.iter_mut().zip((0..c.n.len()).filter(|i| !c.n[*i].dead)) {
        j.bare = bare[old];
        if j.parent == 0 {
            j.parent = -1;
        }
    }
    (joints[0].main, joints[0].bare) = (-1, true);
    joints[0].sides.clear();
    let mut most = 0f64;
    for i in (1..joints.len()).rev() {
        let j = &mut joints[i];
        j.r = if j.main < 0 && j.sides.is_empty() { 1.0 } else { power(j.r, 1.0 / PIPE) };
        let (parent, r, far) = (j.parent, j.r, j.far);
        if parent >= 0 {
            let on = &mut joints[parent as usize];
            on.r += power(r, PIPE);
            on.far = on.far.max(far + 1);
        } else {
            most = most.max(r);
        }
    }
    // (Each stem's foot, from half as thick as its thickest's.)
    let foot = b.thick * b.high;
    let mut of = vec![1.0; joints.len()];
    for i in 1..joints.len() {
        of[i] = if joints[i].parent < 0 { foot * (0.45 + 0.55 * joints[i].r / most) / joints[i].r } else { of[joints[i].parent as usize] };
    }
    for (j, k) in joints.iter_mut().zip(&of) {
        j.r = (j.r * k).max(0.12 * foot);
    }
    joints[0].r = 0.0;
    let top = joints.iter().fold(0f64, |s, j| s.max(j.p[1]));
    let reach = joints.iter().fold(0f64, |s, j| s.max(off_line(j.p)));
    let ends = joints.iter().skip(1).filter(|j| j.main < 0).count() as f64;
    let full = c.room.taken as f64 / c.room.at.len().max(1) as f64;
    Skeleton { joints, slim: None, props: None, twigs: None, cuts: Vec::new(), lies: None, perch: None, end: None, top, base: b.base * b.high, full, ends, off: 0.0, reach: 2.0 * reach / b.wide, emptiest: 1.0, back: 0.0 }
}
