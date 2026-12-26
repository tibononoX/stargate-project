//! A tree's climbers laid on its grown wood, once a level, between its wood and its leaves (`mesh::tree`): what they take of its triangles its leaves
//! give up. Each rope, string, card or shelf tells by its own number (0 to 1, over its material) which of its trees show it: those whose own draw is
//! under it (draw/shaders/climbers.wgsl).
use std::f64::consts::{PI, TAU};

use base::stream::Stream;
use base::sums::{asinh, cos, cosh, length, power, sin, sinh};

use super::{Climber, Climbers, Form, LAID, Leaf, Section, twining};
use crate::age::Age;
use crate::grow::{Skeleton, V3, add, cross, mul, sub, unit};
use crate::mesh::{Mesh, card, mat};
use crate::place::{clamp, lerp, within};

/// How much of a tree's triangles its climbers may take, all together.
pub const SHARE: f64 = 0.17;
/// A rope thinner than this is not drawn at the middle level, m (its radius): under a third of a pixel there.
const THIN: f64 = 0.018;
/// A creeper's card is so wide to each side against its length, as its shader cuts it.
pub(super) const HALF: f64 = 0.35;
/// How far under the ground a rope's foot goes, m, and more the farther out it stands: its tree's ground may slope.
const UNDER: [f64; 2] = [0.35, 0.3];

/// The wood as a climber takes it: its trunk from its foot up, each place and its radius; its boughs that could hold a rope, by their joints; its
/// shoots at its crown's skin; its crown's foot, its middle and its reach, m; the ball its leaves keep to, and no rope leaves.
struct Wood<'a> {
    t: &'a Skeleton,
    trunk: Vec<(V3, f64)>,
    boughs: Vec<usize>,
    shoots: Vec<usize>,
    base: f64,
    middle: V3,
    reach: f64,
    ball: f64,
}
impl<'a> Wood<'a> {
    fn of(t: &'a Skeleton) -> Wood<'a> {
        let j = &t.joints;
        let (mut trunk, mut i) = (Vec::new(), 0i32);
        while i >= 0 {
            let at = &j[i as usize];
            trunk.push((at.p, at.r));
            i = at.main;
        }
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in j.iter().map(|j| j.p) {
            for k in 0..3 {
                (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k]));
            }
        }
        let middle = mul(add(lo, hi), 0.5);
        let ball = j.iter().fold(0f64, |r, j| r.max(length(sub(j.p, middle))));
        // (Where its first bough with leaves stands off its trunk.)
        let base = j.iter().filter(|j| j.order > 0).map(|j| j.p[1]).fold(t.top, f64::min).max(0.12 * t.top);
        let off = |p: V3| length([p[0] - middle[0], p[2] - middle[2]]);
        let reach = j.iter().fold(0f64, |r, j| r.max(off(j.p)));
        let boughs = (1..j.len()).filter(|i| j[*i].order > 0 && j[*i].order < 3 && j[*i].r > 0.018 && j[*i].p[1] > 0.3 * t.top && !j[*i].broke).collect();
        let shoots = (1..j.len()).filter(|i| j[*i].far <= 1 && j[*i].order > 0 && !j[*i].bare).collect();
        Wood { t, trunk, boughs, shoots, base, middle, reach, ball }
    }
    /// Its trunk at a height: its middle, its radius.
    fn at(&self, y: f64) -> (V3, f64) {
        let k = self.trunk.iter().position(|(p, _)| p[1] >= y).unwrap_or(self.trunk.len() - 1).max(1).min(self.trunk.len() - 1);
        let Some([(a, ra), (b, rb)]) = self.trunk.get(k - 1..=k).and_then(|w| <[(V3, f64); 2]>::try_from(w).ok()) else { return self.trunk[0] };
        let u = clamp((y - a[1]) / (b[1] - a[1]).max(1e-3));
        // (Its foot flares into its roots.)
        let flare = 1.0 + 0.5 * power(clamp(1.0 - y / (4.0 * self.trunk[0].1).max(0.1)), 2.0);
        (add(a, mul(sub(b, a), u)), lerp(ra, rb, u) * flare)
    }
    /// How far out over the ground at a height one is still within its ball, m.
    fn room(&self, y: f64) -> f64 {
        (self.ball * self.ball - (y - self.middle[1]) * (y - self.middle[1])).max(0.0).sqrt()
    }
}

/// The climber's own number on what is laid of it: `part` 0 for what its every laden tree has, 1 for what the most laden alone have.
fn shown(c: &Climber, part: f64) -> f64 {
    within(c.load * (1.0 - 0.72 * part), 0.02, 1.0)
}

/// A rope along points: `flat` how thin across it is against its width, turning `twist` times a metre; `aside`: its own line round them (a cable's
/// strand's distance and its share of a turn).
pub(super) struct Rope<'a> {
    pub pts: &'a [V3],
    pub radii: &'a [f64],
    pub sides: u32,
    pub flat: f64,
    pub twist: f64,
    pub aside: Option<[f64; 2]>,
}
pub(super) fn rope(m: &mut Mesh, l: &Rope<'_>, col: V3, stuff: f64) {
    let n = l.pts.len();
    if n < 2 {
        return;
    }
    let way = |i: usize| unit(sub(l.pts[(i + 1).min(n - 1)], l.pts[i.saturating_sub(1)]));
    let first = way(0);
    // (Its frame carried along it: none of its rings turns against the last.)
    let mut u = unit(cross(first, if first[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
    let (mut along, mut prev): (f64, Option<(Vec<V3>, V3, f64)>) = (0.0, None);
    for i in 0..n {
        let w = way(i);
        u = unit(sub(u, mul(w, u[0] * w[0] + u[1] * w[1] + u[2] * w[2])));
        let v = cross(w, u);
        if i > 0 {
            along += length(sub(l.pts[i], l.pts[i - 1]));
        }
        let turn = TAU * l.twist * along;
        let r = l.radii[i];
        let middle = l.aside.map_or(l.pts[i], |[off, at]| {
            let a = turn + TAU * at;
            add(l.pts[i], add(mul(u, cos(a) * off * r), mul(v, sin(a) * off * r)))
        });
        let ring: Vec<V3> = (0..=l.sides)
            .map(|k| {
                let a = TAU * f64::from(k) / f64::from(l.sides);
                let (x, y) = (cos(a) * r, sin(a) * r * l.flat);
                let (c, s) = if l.aside.is_some() { (1.0, 0.0) } else { (cos(turn), sin(turn)) };
                add(middle, add(mul(u, x * c - y * s), mul(v, x * s + y * c)))
            })
            .collect();
        if let Some((before, from, was)) = &prev {
            for k in 0..l.sides as usize {
                let (u0, u1) = (k as f64 / f64::from(l.sides), (k + 1) as f64 / f64::from(l.sides));
                let out = |p: V3, c: V3| unit(sub(p, c));
                let face = [before[k], before[k + 1], ring[k + 1], ring[k]];
                m.quad(face, [[u0, *was], [u1, *was], [u1, along], [u0, along]], col, stuff, [out(face[0], *from), out(face[1], *from), out(face[2], middle), out(face[3], middle)]);
            }
        }
        prev = Some((ring, middle, along));
    }
}

/// A rope from its foot on the ground up to where a bough holds it: a chain hung from there, its lowest point its foot: it comes out of the ground
/// leaning and climbs ever steeper. `n` pieces, evenly along it but closer near its foot.
fn hung(foot: V3, top: V3, n: usize) -> Vec<V3> {
    let (dx, dz, high) = (top[0] - foot[0], top[2] - foot[2], (top[1] - foot[1]).max(0.1));
    let far = length([dx, dz]).max(1e-3);
    // (a·(cosh(far / a) − 1) = high, one root: found by halving.)
    let (mut lo, mut hi) = (far / 40.0, 1e3f64.max(4.0 * far * far / high));
    for _ in 0..60 {
        let a = (lo * hi).sqrt();
        if a * (cosh(far / a) - 1.0) > high { lo = a } else { hi = a }
    }
    let a = (lo * hi).sqrt();
    let long = a * sinh(far / a);
    (0..=n)
        .map(|i| {
            let s = long * power(i as f64 / n as f64, 1.6);
            let x = a * asinh(s / a);
            let k = x / far;
            [foot[0] + dx * k, foot[1] + a * (cosh(x / a) - 1.0), foot[2] + dz * k]
        })
        .collect()
}
/// A loop between two holds, its lowest so far under them both, m.
fn looped(a: V3, b: V3, sag: f64, n: usize) -> Vec<V3> {
    (0..=n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let p = add(a, mul(sub(b, a), u));
            [p[0], p[1] - 4.0 * sag * u * (1.0 - u), p[2]]
        })
        .collect()
}
/// A rope never lies as a line drawn: a little aside of its curve, its two ends as they were.
fn wandering(pts: &mut [V3], much: f64, r: &mut Stream) {
    let (a, b, turn) = (r.share() * TAU, r.share() * TAU, r.share() * TAU);
    let n = pts.len() as f64 - 1.0;
    for (i, p) in pts.iter_mut().enumerate() {
        let u = i as f64 / n;
        let k = much * sin(PI * u);
        let (x, z) = (sin(2.0 * TAU * u + a) + 0.5 * sin(5.0 * TAU * u + b), cos(1.6 * TAU * u + b));
        *p = add(*p, [k * (x * cos(turn) - z * sin(turn)), 0.0, k * (x * sin(turn) + z * cos(turn))]);
    }
}

/// What one level of one tree's climbers is laid with.
struct Laying<'a> {
    w: Wood<'a>,
    seed: u32,
    age: Age,
    mid: bool,
    /// Its far level, the one after the middle one.
    far: bool,
}
impl Laying<'_> {
    /// The run of numbers of one thing laid: the same at both levels, whatever the rest of them drew.
    fn own(&self, c: &Climber, nth: usize) -> Stream {
        Stream::new(self.seed.wrapping_mul(73).wrapping_add(c.seed).wrapping_add(0x9e37_79b9_u32.wrapping_mul(nth as u32 + 1)), LAID)
    }
    fn bare(&self) -> bool {
        self.w.t.joints[0].bare || self.age.dead()
    }

    /// Lianas: ropes from its boughs to the ground, thicker at their foot, some looped from one bough to the next; then their leaves over its crown.
    fn ropes(&self, m: &mut Mesh, c: &Climber, most: f64) {
        let w = &self.w;
        if w.boughs.is_empty() {
            return;
        }
        let many = c.many.round() as usize;
        let n = if self.mid { 6 } else { 13 };
        let enough = 0.5 * (m.triangles() + most);
        for k in 0..many {
            let mut r = self.own(c, k);
            let own = shown(c, (k as f64 / many as f64) * 0.9);
            // (Its girth: the first the thickest, the rest far thinner, as they are counted: 8 of 100 over 5 cm.)
            let thick = c.girth * if k == 0 { 1.0 } else { lerp(0.35, 0.85, r.share()) };
            let hold = w.boughs[((r.share() * w.boughs.len() as f64) as usize).min(w.boughs.len() - 1)];
            let j = &w.t.joints[hold];
            let top = sub(j.p, [0.0, 0.5 * j.r, 0.0]);
            let loops = r.share() < 0.28 && k > 0;
            let (turn, far, lie) = (r.share() * TAU, r.share(), r.share());
            // (At the far one, seen from four times as far, the thick ones alone; and no more of them than leave as much for its leaves.)
            if self.mid && thick < if self.far { 2.5 * THIN } else { THIN } || self.far && m.triangles() + 48.0 > enough {
                continue;
            }
            let mut pts = if loops {
                let to = &w.t.joints[w.boughs[(lie * w.boughs.len() as f64) as usize]].p;
                let across = length(sub(*to, top));
                if across < 1.0 {
                    continue;
                }
                let sag = within(across * (0.35 + 0.8 * far), 0.6, 0.55 * top[1].min(to[1]));
                looped(top, *to, sag, n)
            } else {
                // (Its foot some way out from under its hold, never out of its tree's ball, nor in its trunk.)
                let out = lerp(0.3, 0.3 * w.reach + 1.2, far * far);
                let mut foot = [top[0] + cos(turn) * out, 0.0, top[2] + sin(turn) * out];
                let from = [foot[0] - w.middle[0], foot[2] - w.middle[2]];
                let k = (0.92 * w.room(0.0) / length(from).max(1e-3)).min(1.0);
                (foot[0], foot[2]) = (w.middle[0] + from[0] * k, w.middle[2] + from[1] * k);
                foot[1] = -UNDER[0] - UNDER[1] * length([foot[0], foot[2]]);
                hung(foot, top, n)
            };
            let long = pts.windows(2).map(|p| length(sub(p[1], p[0]))).sum::<f64>();
            wandering(&mut pts, 0.011 * long + 0.02, &mut r);
            let radii: Vec<f64> = (0..pts.len()).map(|i| thick * lerp(1.0, 0.72, i as f64 / n as f64)).collect();
            let stuff = mat::ROPE + 0.449 * own;
            let line = Rope { pts: &pts, radii: &radii, sides: if self.mid { 3 } else { 5 }, flat: 1.0, twist: 0.0, aside: None };
            match c.section {
                Section::Cable if !self.mid && thick > 0.02 => {
                    let strands: Vec<f64> = radii.iter().map(|r| 0.62 * r).collect();
                    for s in 0..3 {
                        rope(m, &Rope { radii: &strands, sides: 3, twist: c.hand * 0.7, aside: Some([0.95, f64::from(s) / 3.0]), ..line }, c.wood, stuff);
                    }
                }
                Section::Ribbon => {
                    let wide: Vec<f64> = radii.iter().map(|r| 1.7 * r).collect();
                    rope(m, &Rope { radii: &wide, sides: 4, flat: 0.3, twist: 0.16 * c.hand, ..line }, c.wood, stuff);
                }
                _ => rope(m, &line, c.wood, stuff),
            }
        }
        if !self.bare() {
            self.cloak(m, c, most);
        }
    }
    /// Its leaves on its host's crown: strings of them over its skin and hanging from its edge, as curtains.
    fn cloak(&self, m: &mut Mesh, c: &Climber, most: f64) {
        let w = &self.w;
        if w.shoots.is_empty() {
            return;
        }
        // (So many that they cover that much of its crown's side, its triangles allowing.)
        let (a_string, long) = match (self.mid, self.far) {
            (false, _) => (4, c.long),
            (_, false) => (2, 1.9 * c.long),
            _ => (1, 2.9 * c.long),
        };
        let skin = PI * w.reach * (w.t.top - w.base).max(1.0) * 0.5;
        let room = ((most - m.triangles()).max(0.0) / (2.0 * a_string as f64)).floor();
        let asked = 2.2 * c.cover * skin / (4.0 * c.long * 2.0 * HALF * c.long);
        let strings = if self.mid { (0.5 * asked).min(room) } else { asked.min(room) } as usize;
        for k in 0..strings {
            let mut r = self.own(c, 100 + k);
            let nth = ((k as f64 * 0.618_034 + 0.11) % 1.0 * w.shoots.len() as f64) as usize;
            let j = &w.t.joints[w.shoots[nth]];
            let from = sub(j.p, w.middle);
            let side = [from[0], 0.0, from[2]];
            let out = if length(side) < 0.2 { [cos(k as f64), 0.0, sin(k as f64)] } else { unit(side) };
            let own = shown(c, r.share());
            let tone = r.share();
            let mut a = add(j.p, add(mul(out, 0.12 + 0.25 * r.share()), [0.0, 0.1, 0.0]));
            for q in 0..a_string {
                let (sway, lean) = (r.share() - 0.5, r.share() - 0.5);
                // (Its first leaves lie over the crown, the next hang.)
                let fall = if q == 0 { 0.7 } else { 0.12 };
                let to = unit(add(add(mul(out, fall), [0.0, -1.0, 0.0]), mul(cross(out, [0.0, 1.0, 0.0]), 0.35 * sway)));
                let b = add(a, mul(to, long));
                let face = unit(add(out, add([0.0, 0.25 + 0.3 * lean, 0.0], mul(cross(out, [0.0, 1.0, 0.0]), 0.8 * lean))));
                self.creeper(m, c, [a, b], face, (0.6 * tone + 0.4 * r.share(), 1.0 - 0.14 * f64::from(q)), own);
                a = add(a, mul(to, 0.86 * long));
            }
        }
    }
    /// A card of its leaves, from a to b, facing one way; `tone`: which of its two tones, how light.
    fn creeper(&self, m: &mut Mesh, c: &Climber, [a, b]: [V3; 2], face: V3, (tone, light): (f64, f64), own: f64) {
        let col = mul(add(mul(c.cols[0], tone), mul(c.cols[1], 1.0 - tone)), light);
        let stuff = if c.falls { mat::CREEPER_FALLS } else { mat::CREEPER } + 0.449 * own;
        let from = m.out.len();
        let wide = if c.leaf == Leaf::Strap { 0.13 } else { HALF } * length(sub(b, a));
        card(m, [a, b], wide, face, col, stuff, |_| unit(add(face, [0.0, 0.3, 0.0])));
        // (Its leaf's shape, as its shader reads it: 2 more along the card for each.)
        for corner in m.out[from..].chunks_exact_mut(crate::mesh::STRIDE) {
            corner[10] += 2.0 * f64::from(c.leaf as u8);
        }
    }

    /// A stem or some winding up its trunk, at the angle its thickness gives, or straight up one too thick to be wound; its leaves along them.
    fn twined(&self, m: &mut Mesh, c: &Climber, most: f64) {
        let w = &self.w;
        let (many, high) = (c.many.round() as usize, c.high * w.t.top);
        let leaves = ((most - m.triangles()).max(0.0) * 0.7 / 2.0 / many as f64).min(c.cover * 170.0).floor();
        for k in 0..many {
            let mut r = self.own(c, k);
            let own = shown(c, 0.8 * k as f64 / many as f64);
            let (a0, up) = (r.share() * TAU, high * (0.75 + 0.25 * r.share()));
            let round = |y: f64, a: f64, off: f64| {
                let (p, rad) = w.at(y);
                add(p, mul([cos(a), 0.0, sin(a)], rad + off))
            };
            // (Its line: so much higher each step, turned as its angle and its trunk's girth there ask.)
            let (mut line, mut y, mut a) = (Vec::new(), -0.25, a0);
            let step = if self.far { 1.0 } else if self.mid { 0.5 } else { 0.16 };
            while y < up && line.len() < 90 {
                line.push((y, a));
                let rad = w.at(y).1 + c.girth;
                // (Some 8 cm thick is wound; a thicker one is climbed, its stem wandering.)
                let wound = clamp((0.22 - 2.0 * rad) / 0.1);
                let tilt = twining(2.0 * rad);
                let turn = c.hand * step / (rad * sin(tilt) / cos(tilt));
                a -= wound * turn.clamp(-1.3, 1.3) + (1.0 - wound) * 0.5 * (r.share() - 0.5);
                y += step;
            }
            if !(self.mid && c.girth < if self.far { 2.5 * THIN } else { THIN }) {
                let pts: Vec<V3> = line.iter().map(|(y, a)| round(*y, *a, 0.8 * c.girth)).collect();
                let radii: Vec<f64> = line.iter().map(|(y, _)| c.girth * lerp(1.0, 0.45, clamp(y / up))).collect();
                rope(m, &Rope { pts: &pts, radii: &radii, sides: 3, flat: 1.0, twist: 0.0, aside: None }, c.wood, mat::ROPE + 0.449 * own);
            }
            if self.bare() && c.falls {
                continue;
            }
            let cards = if self.mid { 0.4 * leaves } else { leaves } as usize;
            for q in 0..cards {
                let u = (q as f64 + r.share()) / cards as f64;
                let (y, a) = line[((0.12 + 0.88 * u) * (line.len() - 1) as f64) as usize];
                let a = a + 0.7 * (r.share() - 0.5);
                self.leafed(m, c, (y, a), if self.mid { 1.5 } else { 1.0 }, own, &mut r);
            }
        }
    }
    /// A card of leaves on its trunk's skin at a height and a side, hanging a little off it.
    fn leafed(&self, m: &mut Mesh, c: &Climber, (y, a): (f64, f64), bigger: f64, own: f64, r: &mut Stream) {
        let (p, rad) = self.w.at(y);
        let out = [cos(a), 0.0, sin(a)];
        let along = [-sin(a), 0.0, cos(a)];
        let long = c.long * bigger * (0.8 + 0.4 * r.share());
        let (sway, tone) = (r.share() - 0.5, r.share());
        // (Its middle at that height, its tip lower and farther off the bark.)
        let to = unit(add(add([0.0, -1.0, 0.0], mul(out, 0.22)), mul(along, 0.8 * sway)));
        // (A coat has a depth: some of its leaves on the bark, others a forearm off it.)
        let off = 0.03 + if matches!(c.form, Form::Ivy | Form::Shingles) { 0.24 * r.share() * r.share() } else { 0.05 };
        let foot = add(p, add(mul(out, rad + off), [0.0, 0.5 * long, 0.0]));
        let face = unit(add(out, [0.0, 0.35, 0.0]));
        self.creeper(m, c, [foot, add(foot, mul(to, long))], face, (tone, 0.8 + 0.3 * r.share()), own);
    }
    /// A coat of leaves on its trunk, thicker on one side, from its foot up: each of its trees' ends at its own height, as its lowest are the most shown;
    /// its stems under it.
    fn coat(&self, m: &mut Mesh, c: &Climber, most: f64) {
        let w = &self.w;
        let up = c.high * if c.form == Form::Ivy { w.t.top * 0.85 } else { w.base.max(0.5 * w.t.top) };
        let mut r = self.own(c, 0);
        let side = r.share() * TAU;
        let stems = c.many.round() as usize;
        let high = |n: usize| (0..=n).map(move |i| i as f64 / n as f64);
        for k in 0..stems {
            let mut r = self.own(c, 1 + k);
            let (a0, sway, end) = (side + 2.2 * (r.share() - 0.5) * 1.4, r.share() * TAU, 0.6 + 0.4 * r.share());
            if self.mid && c.girth < THIN {
                continue;
            }
            let pts: Vec<V3> = high(if self.mid { 5 } else { 14 })
                .map(|u| {
                    let y = lerp(-0.25, up * end, u);
                    let (p, rad) = w.at(y);
                    let a = a0 + 0.5 * sin(5.0 * u + sway) + 0.2 * sin(13.0 * u + 2.0 * sway);
                    add(p, mul([cos(a), 0.0, sin(a)], rad + 0.4 * c.girth))
                })
                .collect();
            let radii: Vec<f64> = (0..pts.len()).map(|i| c.girth * lerp(1.0, 0.35, i as f64 / (pts.len() - 1) as f64)).collect();
            // (Its stem shown on every tree that has its lowest leaves.)
            rope(m, &Rope { pts: &pts, radii: &radii, sides: 3, flat: 1.0, twist: 0.0, aside: None }, c.wood, mat::ROPE + 0.449 * shown(c, 0.25));
        }
        // (Its cards by its trunk's skin, so that they lie over each other; fewer and bigger where its triangles ask.)
        let skin = (0..16).map(|i| TAU * (w.at(up * (f64::from(i) + 0.5) / 16.0).1 + 0.14) * up / 16.0).sum::<f64>();
        let each = 2.0 * HALF * c.long * c.long;
        let asked = 2.4 * c.cover * skin / each;
        let room = ((most - m.triangles()).max(0.0) / 2.0).floor();
        let cards = (if self.mid { 0.4 * asked } else { asked }).min(room).max(0.0);
        let bigger = (asked / cards.max(1.0)).sqrt().min(1.75);
        for k in 0..cards as usize {
            let mut r = self.own(c, 40 + k);
            let u = (k as f64 + r.share()) / cards;
            // (Closest at its foot, thin at its top; one side of its trunk the most.)
            let t = 1.0 - (1.0 - u).sqrt();
            let round = TAU * ((k as f64 * 0.618_034) % 1.0);
            let a = side + (round - PI) * lerp(1.0, 0.62, t * (1.0 - 0.5 * c.cover));
            self.leafed(m, c, (0.05 + t * up, a), bigger, shown(c, t), &mut r);
        }
    }

    /// Beards and moss: cards of strands hung from its boughs, longer the lower and the older.
    fn beards(&self, m: &mut Mesh, c: &Climber, most: f64) {
        let w = &self.w;
        let j = &w.t.joints;
        // (Moss trails from its boughs' ends, out in the light; a beard sits all along them.)
        let long_ = c.form == Form::Moss;
        let from: Vec<usize> = (1..j.len()).filter(|i| j[*i].order > 0 && j[*i].p[1] > 0.12 * w.t.top && if long_ { j[*i].far <= 3 } else { j[*i].far >= 1 }).collect();
        if from.is_empty() {
            return;
        }
        let room = ((most - m.triangles()).max(0.0) / 2.0).floor();
        let asked = c.cover * (1.3 * from.len() as f64).min(if long_ { 420.0 } else { 520.0 });
        let cards = (if self.mid { 0.45 * asked } else { asked }).min(room);
        for k in 0..cards as usize {
            let mut r = self.own(c, k);
            let nth = (k as f64 * 0.618_034 + 0.37) % 1.0 * from.len() as f64;
            let (b, up) = (&j[from[nth as usize]], j[from[nth as usize]].parent.max(0) as usize);
            let at = add(b.p, mul(sub(j[up].p, b.p), r.share()));
            let low = 1.0 - clamp(at[1] / w.t.top);
            let long = within(c.long * (0.45 + 0.75 * r.share()) * (0.7 + 0.6 * low), 0.08, (0.85 * at[1]).max(0.1));
            // (Along the bough, so that it hangs from its whole length.)
            let way = sub(b.p, j[up].p);
            let level = unit([way[0] + 1e-4, 0.0, way[2]]);
            let aside = cross(level, [0.0, 1.0, 0.0]);
            let face = unit(add(if long_ && k % 2 == 1 { add(level, mul(aside, 0.4)) } else { aside }, [0.0, 0.05, 0.0]));
            let wide = long * within(0.85 - 0.2 * long, 0.24, 0.8) * if self.mid { 1.5 } else { 1.0 };
            let tone = r.share();
            let col = mul(add(mul(c.cols[0], tone), mul(c.cols[1], 1.0 - tone)), 0.85 + 0.25 * r.share());
            let top = sub(at, [0.0, 0.6 * b.r, 0.0]);
            let out = unit([at[0] - w.middle[0], 0.35, at[2] - w.middle[2] + 1e-4]);
            card(m, [top, sub(top, [0.0, long, 0.0])], wide, face, col, mat::BEARD + 0.449 * shown(c, 0.8 * r.share()), |_| out);
        }
    }

    /// Rosettes where its boughs leave its trunk, and on its thick boughs: long leaves up and out round one heart.
    fn nests(&self, m: &mut Mesh, c: &Climber, most: f64) {
        let w = &self.w;
        let j = &w.t.joints;
        let mut forks: Vec<usize> = (1..j.len()).filter(|i| j[*i].order > 0 && j[*i].r > 0.03 && j[*i].p[1] > 0.25 * w.t.top && j[j[*i].parent.max(0) as usize].order < 2).collect();
        // (The thickest holds first.)
        forks.sort_by(|a, b| j[*b].r.total_cmp(&j[*a].r));
        forks.truncate(24);
        let many = (c.many.round() as usize).min(forks.len());
        let blades = if self.mid { 6 } else { 13 };
        for k in 0..many {
            let mut r = self.own(c, k);
            let b = &j[forks[(k * 7 + 3) % forks.len()]];
            let (size, turn, own) = (c.long * (0.6 + 0.5 * r.share()), r.share() * TAU, shown(c, 0.9 * k as f64 / many as f64));
            // (Every other one on its trunk's side, under its crown: seen from the ground.)
            let heart = if k % 2 == 1 {
                let (p, rad) = w.at(lerp(0.22, 0.95, (k as f64 * 0.37 + r.share() * 0.3) % 1.0) * w.base);
                add(p, mul([cos(turn), 0.0, sin(turn)], rad + 0.02))
            } else {
                add(b.p, [0.0, 0.75 * b.r, 0.0])
            };
            for q in 0..blades {
                if m.triangles() + 4.0 > most {
                    return;
                }
                let a = turn + TAU * 0.618_034 * f64::from(q);
                // (The inner ones steeper and shorter.)
                let u = f64::from(q) / f64::from(blades);
                let (rise, long) = (lerp(0.35, 1.25, u), size * lerp(1.0, 0.65, u));
                let out = [cos(a), 0.0, sin(a)];
                let mid = add(heart, add(mul(out, 0.55 * long * cos(rise)), [0.0, 0.55 * long * sin(rise), 0.0]));
                let droop = rise - 0.75;
                let tip = add(mid, add(mul(out, 0.45 * long * cos(droop)), [0.0, 0.45 * long * sin(droop), 0.0]));
                let (tone, light) = (r.share(), lerp(0.85, 1.1, u));
                self.blade(m, c, [heart, mid, tip], 0.11 * size + 0.025, mul(add(mul(c.cols[0], tone), mul(c.cols[1], 1.0 - tone)), light), own);
            }
        }
    }
    /// A leaf of a rosette, bent once: from its heart, past its bend, to its tip.
    fn blade(&self, m: &mut Mesh, c: &Climber, [a, b, tip]: [V3; 3], wide: f64, col: V3, own: f64) {
        let side = unit(cross(sub(b, a), [0.0, 1.0, 0.0]));
        let up = unit(add(cross(side, unit(sub(tip, a))), [0.0, 0.4, 0.0]));
        let (stuff, x) = (mat::CREEPER + 0.449 * own, 2.0 * f64::from(c.leaf as u8));
        for (p, q, u) in [(a, b, [0.0, 0.55]), (b, tip, [0.55, 1.0])] {
            let at = |p: V3, s: f64| add(p, mul(side, s * wide));
            m.quad([at(p, -1.0), at(p, 1.0), at(q, 1.0), at(q, -1.0)], [[x + u[0], -1.0], [x + u[0], 1.0], [x + u[1], 1.0], [x + u[1], -1.0]], col, stuff, [up; 4]);
        }
    }

    /// Shelves of fungus on an old trunk or a dead one, in tiers, one over the next.
    fn shelves(&self, m: &mut Mesh, c: &Climber, most: f64) {
        let w = &self.w;
        let many = c.many.round() as usize * if self.bare() { 2 } else { 1 };
        let round = if self.mid { 4 } else { 8 };
        let mut r = self.own(c, 0);
        let (side, low, high) = (r.share() * TAU, 0.3, c.high * w.t.top.min(14.0));
        for k in 0..many {
            if m.triangles() + 8.0 * f64::from(round) > most {
                return;
            }
            let mut r = self.own(c, 1 + k);
            // (In clusters of three or so, one side of it.)
            let tier = (k / 3) as f64;
            let y = low + (high - low) * ((tier * 0.618_034 + 0.2) % 1.0) + 0.16 * (k % 3) as f64 + 0.05 * r.share();
            let a = side + 4.2 * ((tier * 0.41) % 1.0 - 0.5) + 0.25 * (r.share() - 0.5);
            let (p, rad) = w.at(y);
            let size = (c.long * (0.55 + 0.6 * r.share())).min(1.6 * rad);
            let (out, along) = ([cos(a), 0.0, sin(a)], [-sin(a), 0.0, cos(a)]);
            let heart = add(p, mul(out, 0.82 * rad));
            let (own, tone) = (0.449 * shown(c, 0.8 * k as f64 / many as f64), 0.8 + 0.35 * r.share());
            let rim = |i: u32| {
                let q = PI * f64::from(i) / f64::from(round);
                add(heart, add(add(mul(along, cos(q) * size), mul(out, sin(q) * size * 0.85 + 0.18 * rad)), [0.0, -0.06 * size, 0.0]))
            };
            // (A hoof's shape: thick at its heart, its rim a rounded edge a seventh of it deep.)
            let (over, under) = (add(heart, [0.0, 0.34 * size, 0.0]), sub(heart, [0.0, 0.5 * size, 0.0]));
            let deep = [0.0, 0.15 * size, 0.0];
            for i in 0..round {
                let (p, q) = (rim(i), rim(i + 1));
                let n = unit(add([0.0, 1.0, 0.0], mul(out, 0.35)));
                m.tri([over, q, p], [[0.0, 0.0], [1.0, 0.0], [1.0, 0.0]], mul(c.cols[0], tone), mat::SHELF + own, [n; 3]);
                let (low_p, low_q) = (sub(p, deep), sub(q, deep));
                let (np, nq) = (unit(sub(p, heart)), unit(sub(q, heart)));
                m.quad([p, q, low_q, low_p], [[0.95, 0.0], [0.95, 0.0], [1.0, 0.0], [1.0, 0.0]], mul(c.cols[0], tone), mat::SHELF + own, [np, nq, nq, np]);
                m.tri([under, low_p, low_q], [[0.0, 1.0], [1.0, 1.0], [1.0, 1.0]], mul(c.cols[1], tone), mat::SHELF + own, [[0.0, -1.0, 0.0]; 3]);
            }
        }
    }

    /// Aerial roots: cords plumb from its boughs, some to the ground, some ending in the air.
    fn cords(&self, m: &mut Mesh, c: &Climber, most: f64) {
        let w = &self.w;
        if w.boughs.is_empty() || (self.mid && c.girth < 0.5 * THIN) {
            return;
        }
        // (In curtains: some four boughs bear them all.)
        let many = c.many.round() as usize;
        for k in 0..many {
            let mut r = self.own(c, k);
            let mut from = self.own(c, 900 + k % 4);
            let j = &w.t.joints;
            let b = &j[w.boughs[(from.share() * w.boughs.len() as f64) as usize]];
            let at = add(b.p, mul(sub(j[b.parent.max(0) as usize].p, b.p), r.share()));
            let ends = if r.share() < 0.6 { -0.3 } else { at[1] * (0.15 + 0.5 * r.share()) };
            let (thin, sway) = (c.girth * (0.6 + 0.8 * r.share()), r.share() * TAU);
            if (self.mid && k % 2 == 1) || m.triangles() + 24.0 > most {
                continue;
            }
            let n = if self.mid { 2 } else { 4 };
            let pts: Vec<V3> = (0..=n)
                .map(|i| {
                    let u = f64::from(i) / f64::from(n);
                    let off = 0.05 * sin(PI * u);
                    [at[0] + off * cos(sway), lerp(at[1], ends, u), at[2] + off * sin(sway)]
                })
                .collect();
            let radii = vec![thin * if self.mid { 1.4 } else { 1.0 }; pts.len()];
            rope(m, &Rope { pts: &pts, radii: &radii, sides: 3, flat: 1.0, twist: 0.0, aside: None }, c.wood, mat::ROPE + 0.449 * shown(c, 0.85 * k as f64 / many as f64));
        }
    }
}

/// A tree's climbers, at a level, in `most` triangles at the most: none on one that lies, nor on a young one (a half-grown one its ivy and its beards).
pub(crate) fn lay(m: &mut Mesh, t: &Skeleton, c: &Climbers, (seed, age): (u32, Age), level: usize, most: f64) {
    if t.lies.is_some() || t.joints.len() < 4 || age == Age::Young {
        return;
    }
    let on = |c: &Climber| match c.form {
        Form::Shelf => matches!(age, Age::Old | Age::Ancient | Age::Dead | Age::Relic),
        Form::Ivy | Form::Beard | Form::Moss | Form::Twiner => !(age.dead() && c.form == Form::Moss),
        Form::Nest | Form::Shingles => !age.dead() && age != Age::Half,
        Form::Liana | Form::Cords => age != Age::Half,
    };
    let its: Vec<&Climber> = c.all.iter().flatten().filter(|c| on(c)).collect();
    if its.is_empty() {
        return;
    }
    let l = Laying { w: Wood::of(t), seed, age, mid: level > 0, far: level > 1 };
    let (had, mut left) = (m.triangles(), its.len() as f64);
    for c in its {
        // (Each its share of what is left: what one leaves the next has.)
        let upto = m.triangles() + (had + most - m.triangles()) / left;
        left -= 1.0;
        match c.form {
            Form::Liana => l.ropes(m, c, upto),
            Form::Twiner => l.twined(m, c, upto),
            Form::Ivy | Form::Shingles => l.coat(m, c, upto),
            Form::Beard | Form::Moss => l.beards(m, c, upto),
            Form::Nest => l.nests(m, c, upto),
            Form::Shelf => l.shelves(m, c, upto),
            Form::Cords => l.cords(m, c, upto),
        }
    }
}
