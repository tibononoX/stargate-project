// A column laid out at an age: its stems, each from its foot (in the ground, or inside the stem it grows from) out, round its elbow and up to its dome,
// as rings along it, each with as many ribs as its girth bears, one more or one fewer than the ring before at most, closer where one is slipped in.
use std::f64::consts::{PI, TAU};

use base::stream::Stream;
use base::sums::{asin, cos, exp, length, sin, smooth};

use super::{FORMS, ColumnForm, Ribbed, Ribs, SALTS};
use crate::age::Age;
use crate::flora::{V3, add, cross, dot, mul, sub, unit};
use crate::place::lerp;
use crate::species::seed_in;

/// A ring round a stem: its middle, the way the stem runs there, the way its first crest faces from it; its crests' radius, m (0: its dome's tip); its
/// ribs; how far along the stem, m (over its dome, along its skin); how much its radius shrinks a metre further (its dome's, steeply).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub at: V3,
    pub way: V3,
    pub side: V3,
    pub r: f64,
    pub ribs: u32,
    pub along: f64,
    pub narrows: f64,
}
/// A stem: its rings, its foot first, its dome's tip last; the stem it grows from and how high it leaves it, m (none: from the ground).
#[derive(Clone, Debug, PartialEq)]
pub struct Stem {
    pub rings: Vec<Ring>,
    pub from: Option<(usize, f64)>,
}
/// A column at an age: its form, how deep its valleys (a share of its radius), its stems, its trunk (or its first stem) first.
#[derive(Clone, Debug, PartialEq)]
pub struct Laid {
    pub form: ColumnForm,
    pub deep: f64,
    pub stems: Vec<Stem>,
}
impl Laid {
    /// How far it reaches from the middle of its foot, m.
    pub fn reach(&self) -> f64 {
        self.stems.iter().flat_map(|s| s.rings.iter()).fold(0f64, |most, r| most.max(length([r.at[0], r.at[2]]) + r.r))
    }
    /// Its foot's radius, what stops a walker: its trunk's at the ground, or its stems' clump's, m.
    pub fn foot(&self) -> f64 {
        self.stems.iter().filter(|s| s.from.is_none()).fold(0f64, |most, s| most.max(length([s.rings[0].at[0], s.rings[0].at[2]]) + s.rings[0].r))
    }
}

/// A stem as it is planned: where it starts, the way it leaves, how far it runs so; the radius its elbow turns it upright on (0: none), how far up then,
/// m; its radius, how much of it at its foot; where it narrows to its stems' (m along it, a share); the stem it leaves, how high; its first crest's turn.
#[derive(Clone, Copy)]
struct Plan {
    start: V3,
    way: V3,
    out: f64,
    bend: f64,
    up: f64,
    r: f64,
    waist: f64,
    narrow: Option<(f64, f64)>,
    from: Option<(usize, f64)>,
    turn: f64,
}
impl Plan {
    /// A stem from the ground, so high, leaning its way.
    fn post(start: V3, way: V3, high: f64, r: f64, turn: f64) -> Plan {
        Plan { start, way, out: high - start[1], bend: 0.0, up: 0.0, r, waist: 0.9, narrow: None, from: None, turn }
    }
    /// How far its elbow turns it, radians: from the way it leaves to upright.
    fn turns(&self) -> f64 {
        if self.bend > 0.0 { 0.5 * PI - asin(self.way[1].clamp(-1.0, 1.0)) } else { 0.0 }
    }
    fn long(&self) -> f64 {
        self.out + self.bend * self.turns() + self.up
    }
    /// Where it is so far along, and the way it runs there.
    fn at(&self, s: f64) -> (V3, V3) {
        if s <= self.out || self.bend <= 0.0 {
            return (add(self.start, mul(self.way, s)), self.way);
        }
        let flat = unit([self.way[0], 0.0, self.way[2]]);
        let a0 = asin(self.way[1].clamp(-1.0, 1.0));
        let p1 = add(self.start, mul(self.way, self.out));
        let turned = |a: f64| add(p1, add(mul(flat, self.bend * (sin(a) - sin(a0))), [0.0, self.bend * (cos(a0) - cos(a)), 0.0]));
        let a = a0 + ((s - self.out) / self.bend).min(self.turns());
        let elbow = self.out + self.bend * self.turns();
        if s <= elbow {
            return (turned(a), add(mul(flat, cos(a)), [0.0, sin(a), 0.0]));
        }
        (add(turned(a), [0.0, s - elbow, 0.0]), [0.0, 1.0, 0.0])
    }
    /// Its radius so far along: narrower at its foot, a little narrower under its dome; to its stems' above where it parts (a cardon's).
    fn radius(&self, s: f64) -> f64 {
        let long = self.long();
        let foot = (3.0 * self.r).max(0.6);
        let narrow = self.narrow.map_or(1.0, |(at, to)| lerp(1.0, to, smooth(at, at + 1.0, s)));
        self.r * (self.waist + (1.0 - self.waist) * smooth(0.0, foot, s)) * narrow * (1.0 - 0.06 * smooth(0.7 * long, long, s))
    }
}

/// Its places along, m, to its dome's foot: so many spans out, round its elbow (one every 26° or so) and up; one more where it widens over its foot.
fn places(p: &Plan, body: f64, c: f64) -> Vec<f64> {
    let step = c * (p.long() / 7.0).clamp(0.5, 1.1);
    let elbow = p.out + p.bend * p.turns();
    let mut at = vec![0.0];
    let mut from = 0.0;
    for (k, to) in [p.out.min(body), elbow.min(body), body].into_iter().enumerate() {
        if to - from > 1e-6 {
            let n = if k == 1 { (to - from) / p.bend / (0.45 * c) } else { (to - from) / step };
            let n = n.ceil().max(1.0);
            at.extend((1..=n as u32).map(|i| from + (to - from) * f64::from(i) / n));
            from = to;
        }
    }
    if p.waist < 1.0 && p.from.is_none() && c < 2.0 && at.len() > 1 && at[1] > 0.6 {
        at.insert(1, 0.3);
    }
    at
}
/// Its rings: its ribs by its girth, no more than `most`, never one more or fewer than the ring before (rings put in between where they would jump);
/// its dome's (`c`: coarser, fewer) and its tip.
fn rings(p: &Plan, ribs: &Ribs, most: u32, c: f64) -> Vec<Ring> {
    let long = p.long();
    let dome = (0.85 * p.radius(long)).min(0.4 * long);
    let body = long - dome;
    let own = |s: f64| ribs.of(TAU * p.radius(s)).min(most);
    let mut at = places(p, body, c);
    for _ in 0..4 {
        let mut more = Vec::with_capacity(at.len());
        for (k, s) in at.iter().enumerate() {
            if k > 0 && own(*s).abs_diff(own(at[k - 1])) > 1 {
                more.push(0.5 * (at[k - 1] + s));
            }
            more.push(*s);
        }
        at = more;
    }
    let top = p.radius(body);
    let tips: &[f64] = if c < 1.6 {
        &[0.55, 0.95, 1.3]
    } else if c < 3.0 {
        &[0.75, 1.2]
    } else {
        &[1.05]
    };
    // (Each place: how far along, how wide, how far along its skin.)
    let mut all: Vec<(f64, f64, f64)> = at.iter().map(|s| (*s, p.radius(*s), *s)).collect();
    all.extend(tips.iter().map(|a| (body + dome * sin(*a), top * cos(*a), body + top * a)));
    all.push((long, 0.0, body + top * 0.5 * PI));
    let way0 = p.at(0.0).1;
    let up = if way0[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let mut side = turned(unit(cross(way0, up)), way0, p.turn);
    let mut out: Vec<Ring> = Vec::with_capacity(all.len());
    for (k, (s, r, along)) in all.iter().enumerate() {
        let (centre, way) = p.at(*s);
        side = unit(sub(side, mul(way, dot(side, way))));
        let mut n = if k < at.len() { own(*s) } else { out[k - 1].ribs };
        if let Some(last) = out.last() {
            n = n.clamp(last.ribs.saturating_sub(1).max(1), last.ribs + 1);
            // (A rib slipped in, or lost: its first crest turned so that the new one rises from its last valley, `tube`.)
            let fewer = f64::from(n.min(last.ribs));
            let shift = PI * (fewer - 1.0) / (fewer * (fewer + 1.0));
            if n != last.ribs {
                side = turned(side, way, if n > last.ribs { shift } else { -shift });
            }
        }
        out.push(Ring { at: centre, way, side, r: *r, ribs: n, along: *along, narrows: 0.0 });
    }
    for k in 0..out.len() - 1 {
        let (a, b) = (k.saturating_sub(1), k + 1);
        out[k].narrows = (all[a].1 - all[b].1) / (all[b].0 - all[a].0).max(1e-6);
    }
    out
}
/// A way round a stem turned so far about it (towards its second: `way` × `side`).
fn turned(side: V3, way: V3, by: f64) -> V3 {
    add(mul(side, cos(by)), mul(cross(way, side), sin(by)))
}

/// How many arms or stems at an age (a woolly's all of them): none on a young one but a woolly's first, few half-grown, more old.
fn many(g: &Ribbed, age: Age, r: &mut Stream, tree: u32) -> u32 {
    let own = f64::from(g.stems) + if tree == 0 { 0.0 } else { (2.0 * r.share() - 1.0).round() };
    let n = own.max(0.0);
    let k = match (age, g.form) {
        (Age::Young, ColumnForm::Woolly) => 1.0,
        (Age::Young, _) | (Age::Half, ColumnForm::Saguaro) => 0.0,
        (Age::Half, ColumnForm::Woolly) => (0.5 * n).ceil(),
        (Age::Half, _) => (0.4 * n).round().max(2.0),
        (Age::Grown | Age::Dead, _) => n,
        (Age::Old, _) => n + 1.0 + (0.15 * n).round(),
        (Age::Ancient | Age::Relic, _) => n + 2.0 + (0.3 * n).round(),
    };
    let k = k.min(f64::from(FORMS[g.form as usize].most));
    (if g.form == ColumnForm::Woolly { k.max(1.0) } else { k }) as u32
}
/// A stem off another: from its middle so high (m along it), its way out (around, how steeply up), how far out, its elbow's radius, its top, m.
fn arm(on: &Plan, k: usize, (high, around, rise): (f64, f64, f64), (out, bend, top): (f64, f64, f64), r: f64, turn: f64) -> Plan {
    let (start, _) = on.at(high);
    let way = [cos(rise) * cos(around), sin(rise), cos(rise) * sin(around)];
    let elbow = start[1] + out * sin(rise) + bend * cos(rise);
    let up = (top - elbow).max(0.9 * r + 0.3);
    Plan { start, way, out, bend, up, r, waist: 0.85, narrow: None, from: Some((k, start[1])), turn }
}

/// Its stems planned at an age (`tree`: one of its kind, 0 the species as described): a saguaro's trunk and its arms from 2.4 m up, out a hand's
/// breadth then up; a cardon's trunk going on as its middle stem, the others from low on it; an organ pipe's stems from its short trunk, a clump; a tree
/// cactus's crown of stems on its trunk; a woolly's stems from the ground, side by side.
fn plans(g: &Ribbed, seed: u32, tree: u32, age: Age) -> Vec<Plan> {
    let own = if tree == 0 { seed } else { seed_in(seed, tree) };
    let mut r = Stream::new(own, SALTS[2]);
    let (tall, girth) = match age {
        Age::Young => (0.18, 0.6),
        Age::Half => (0.45, 0.82),
        Age::Grown | Age::Dead => (1.0, 1.0),
        Age::Old => (1.12, 1.08),
        Age::Ancient | Age::Relic => (1.25, 1.16),
    };
    let one = if tree == 0 { 1.0 } else { exp(0.12 * (r.share() + r.share() + r.share() - 1.5)) };
    let tall = (g.tall * tall * one).max(0.5);
    let (trunk, n) = (g.trunk * girth, many(g, age, &mut r, tree));
    let stem = trunk * g.stem;
    let a0 = TAU * r.share();
    let lean = [sin(g.lean) * cos(a0), cos(g.lean), sin(g.lean) * sin(a0)];
    let foot = [0.0, -0.2, 0.0];
    let mut out = vec![Plan::post(foot, lean, tall, trunk, TAU * r.share())];
    let around = |i: u32, r: &mut Stream| a0 + TAU * f64::from(i) / f64::from(n.max(1)) + 0.5 * (r.share() - 0.5);
    match g.form {
        ColumnForm::Saguaro => {
            out[0].waist = 0.86;
            // (Its first arm from 2.4 to 6 m up, the others over it, spread up to seven tenths of its height.)
            let (lo, hi) = (g.part.max(2.4), 0.7 * tall);
            for i in 0..if lo + 0.2 < hi { n } else { 0 } {
                let high = lerp(lo, hi, (f64::from(i) + 0.8 * r.share()) / f64::from(n)) + 0.2;
                let way = (a0 + 2.4 * f64::from(i) + 0.6 * (r.share() - 0.5), lerp(0.05, 0.45, r.share()));
                let reach = (trunk + lerp(0.15, 0.45, r.share()), lerp(1.8, 3.0, r.share()) * stem + 0.15);
                let top = (high + (tall - high) * lerp(0.4, 0.85, r.share())).min(tall - 0.4);
                out.push(arm(&out[0], 0, (high, way.0, way.1), (reach.0, reach.1, top), stem, TAU * r.share()));
            }
        }
        ColumnForm::Woolly => {
            for i in 1..n {
                let (rr, a) = (trunk * lerp(0.75, 0.95, r.share()), around(i, &mut r));
                let (dist, tilt) = (0.8 * (trunk + rr), lerp(0.04, 0.14, r.share()));
                let start = [dist * cos(a), -0.2, dist * sin(a)];
                let way = [sin(tilt) * cos(a), cos(tilt), sin(tilt) * sin(a)];
                out.push(Plan::post(start, way, tall * lerp(0.55, 0.95, r.share()), rr, TAU * r.share()));
            }
        }
        _ if n == 0 => {}
        form => {
            // (Where its stems part: a cardon's trunk goes on as its middle stem, a little stouter than the rest.)
            let (part, low, rise, reach, tops) = match form {
                ColumnForm::Cardon => (g.part.min(0.3 * tall), (0.0, 0.15 * tall), (0.3, 0.9), (0.3, 1.0, 0.8, 2.0), (0.55, 0.95)),
                ColumnForm::OrganPipe => (g.part.min(0.2 * tall), (-0.2 * g.part, 0.0), (0.75, 1.35), (0.1, 0.45, 0.4, 1.2), (0.6, 0.98)),
                _ => (g.part.min(0.55 * tall), (-0.6, 0.0), (0.25, 0.8), (0.2, 0.6, 0.3, 0.9), (0.8, 0.98)),
            };
            if form == ColumnForm::Cardon {
                out[0].narrow = Some((part + 0.3, (1.15 * g.stem).min(1.0)));
            } else {
                out[0].out = part + 0.5 * trunk + 0.2;
            }
            for i in 0..n {
                let high = (part + lerp(low.0, low.1, r.share() * r.share())).max(0.5 * part) + 0.2;
                let (a, up) = (around(i, &mut r), lerp(rise.0, rise.1, r.share()));
                let (mut out_, mut bend) = (0.5 * trunk + lerp(reach.0, reach.1, r.share()), lerp(reach.2, reach.3, r.share()));
                // (An organ pipe's clump no wider than 3.5 m.)
                let wide = out_ * cos(up) + bend * (1.0 - sin(up));
                if form == ColumnForm::OrganPipe && wide > 1.75 - stem {
                    (out_, bend) = (out_ * (1.75 - stem) / wide, bend * (1.75 - stem) / wide);
                }
                let top = tall * if i == 0 && form != ColumnForm::Cardon { 1.0 } else { lerp(tops.0, tops.1, r.share()) };
                out.push(arm(&out[0], 0, (high, a, up), (out_, bend, top), stem, TAU * r.share()));
            }
        }
    }
    out
}

/// A column laid out at an age, its rings as its full level has them.
pub fn laid(g: &Ribbed, seed: u32, tree: u32, age: Age) -> Laid {
    laid_at(g, seed, tree, age, 1.0)
}
/// The same, `c` times coarser along (its elbows and its domes too): what a level is made at till it is within its triangles.
pub(super) fn laid_at(g: &Ribbed, seed: u32, tree: u32, age: Age, c: f64) -> Laid {
    let ribs = FORMS[g.form as usize].ribs;
    let mut stems: Vec<Stem> = Vec::new();
    for p in plans(g, seed, tree, age) {
        // (An arm or a stem has fewer ribs than its trunk where it leaves it.)
        let most = p.from.map_or(u32::MAX, |(k, high)| {
            let near = stems[k].rings.iter().fold((f64::INFINITY, 0), |best, r| if (r.at[1] - high).abs() < best.0 { ((r.at[1] - high).abs(), r.ribs) } else { best });
            near.1.saturating_sub(1).max(3)
        });
        stems.push(Stem { rings: rings(&p, &ribs, most, c), from: p.from });
    }
    Laid { form: g.form, deep: g.deep, stems }
}
