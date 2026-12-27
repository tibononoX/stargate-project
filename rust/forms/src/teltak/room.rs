//! The Tel'tak's inside (docs/TELTAK_PLAN.md, T4): one long room, its hold, and a step up out of it to its cockpit; from the show's set drawing, two stills and the
//! plan. Its walls stand up, then lean in to a dark ceiling, gold with signs between plated arches; the slatted platform of its rings in the middle, cocoons by the
//! walls. In the pictures' unit as the hull is, but for what is told in m.
use super::cockpit::cockpit;
use super::marks::REVEAL;
use super::paint;
use super::shape::{placed, shield_in};
use crate::jumper::mesh::{Corner, How, Level, Mesh, add, cross, dot, mat, mul, sub, unit};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use base::sums::length;
use std::f64::consts::PI;

/// Its floor, the cockpit's, where the step between them is, where the hold ends aft, in the unit.
pub const FLOOR: f64 = -1.02;
pub const UP: f64 = -0.86;
pub const STEP: f64 = 2.9;
const AFT: f64 = -4.3;
/// Its section at a few places along it: how far along, its floor's edge (across, up), where its wall begins to lean, where it meets the ceiling, the ceiling's
/// middle. Each a hand's breadth or more within the hull.
const SECTIONS: [(f64, [P2; 4]); 7] = [
    (AFT, HOLD),
    (-1.0, HOLD),
    (0.2, BY_HATCH),
    (1.5, BY_HATCH),
    (STEP, [[1.9, FLOOR], [1.38, 0.08], [0.74, 1.02], [0.0, 1.15]]),
    (4.4, [[1.45, FLOOR], [1.12, -0.05], [0.66, 0.82], [0.0, 1.08]]),
    (5.15, [[1.25, FLOOR], [0.88, -0.08], [0.6, 0.66], [0.0, 0.92]]),
];
const HOLD: [P2; 4] = [[2.1, FLOOR], [2.1, -0.15], [1.0, 1.25], [0.0, 1.25]];
const BY_HATCH: [P2; 4] = [[2.0, FLOOR], [1.9, -0.28], [0.85, 1.15], [0.0, 1.15]];
/// Its section anywhere along it.
fn section(z: f64) -> [P2; 4] {
    let k = SECTIONS.windows(2).position(|w| z <= w[1].0).unwrap_or(SECTIONS.len() - 2);
    let ((from, a), (to, b)) = (SECTIONS[k], SECTIONS[k + 1]);
    let t = ((z - from) / (to - from)).clamp(0.0, 1.0);
    std::array::from_fn(|i| [0, 1].map(|n| a[i][n] + (b[i][n] - a[i][n]) * t))
}
/// The front of it, behind the windshield: the ceiling's end, the windshield's lower corner and its foot's middle, the floor's corner.
const FRONT_TOP: V3 = [0.0, 0.75, 6.02];
const FRONT_LOW: V3 = [0.45, -0.06, 6.68];
const FRONT_MID: V3 = [0.0, 0.2, 6.6];
const FRONT_FLOOR: V3 = [0.9, FLOOR, 6.2];

/// What it is all made with: a mesh, and how fine.
pub struct Fit<'a> {
    pub to: &'a Mesh,
    pub level: Level,
}
/// The way across a flat piece's face, on the side of `within`.
fn facing(c: &[V3], within: V3) -> V3 {
    let n = unit(cross(sub(c[1], c[0]), sub(c[2], c[0])));
    if dot(n, sub(within, c[0])) < 0.0 { mul(n, -1.0) } else { n }
}
impl Fit<'_> {
    /// A flat piece, m, seen from the side `within` is on; where on it each place is: along its first side, and up from it.
    pub fn piece(&self, c: &[V3], within: V3, (col, stuff): (V3, f64)) {
        let n = facing(c, within);
        let along = unit(sub(c[1], c[0]));
        let up = cross(n, along);
        let corners: Vec<Corner> = c.iter().map(|p| Corner { p: *p, n, l: Some([dot(sub(*p, c[0]), along), dot(sub(*p, c[0]), up).abs()]), lit: None }).collect();
        self.to.poly(&corners, col, stuff, How::facing(n));
    }
    /// A block, m: its foot's middle and half its width and depth, then its top's; all its sides but its foot.
    pub fn block(&self, foot: (V3, P2), top: (V3, P2), paint: (V3, f64)) {
        let ring = |(at, [w, d]): (V3, P2)| [[-w, -d], [w, -d], [w, d], [-w, d]].map(|[x, z]| add(at, [x, 0.0, z]));
        let (a, b) = (ring(foot), ring(top));
        for k in 0..4 {
            let j = (k + 1) % 4;
            let c = [a[k], a[j], b[j], b[k]];
            let mid = mul(c.iter().fold([0.0; 3], |s, p| add(s, *p)), 0.25);
            let from = mul(add(foot.0, top.0), 0.5);
            self.piece(&c, add(mid, sub(mid, from)), paint);
        }
        self.piece(&b, add(top.0, sub(top.0, foot.0)), paint);
    }
    /// A bar between two places, m, so wide and so thick, its face towards `face`; closed at neither end.
    pub fn bar(&self, [a, b]: [V3; 2], [wide, thick]: P2, face: V3, paint: (V3, f64)) {
        let along = unit(sub(b, a));
        let side = unit(cross(along, face));
        let out = cross(side, along);
        let at = |p: V3, s: f64, o: f64| add(p, add(mul(side, s * wide / 2.0), mul(out, o * thick)));
        let mid = mul(add(a, b), 0.5);
        for [p, q] in [[[-1.0, 1.0], [1.0, 1.0]], [[1.0, 1.0], [1.0, 0.0]], [[-1.0, 0.0], [-1.0, 1.0]]] {
            let c = [at(a, p[0], p[1]), at(b, p[0], p[1]), at(b, q[0], q[1]), at(a, q[0], q[1])];
            let off = add(mul(side, p[0] + q[0]), mul(out, p[1] + q[1] - 1.0));
            self.piece(&c, add(mid, mul(off, 10.0)), paint);
        }
    }
    /// A bar plated with gold as the set's beams are: plates in a row on it, dark between them.
    pub fn plated(&self, ends: [V3; 2], [wide, thick]: P2, face: V3) {
        self.bar(ends, [wide, thick * 0.6], face, (paint::ROOM, mat::ROOM));
        if self.level > 1 {
            return self.bar(ends, [wide * 0.9, thick], face, (paint::GILT, mat::GILT));
        }
        let long = length(sub(ends[1], ends[0]));
        let many = (long / 0.27).round().max(1.0);
        let along = |t: f64| add(ends[0], mul(sub(ends[1], ends[0]), t));
        for k in 0..many as usize {
            let at = [k as f64 + 0.05, k as f64 + 0.95].map(|t| along(t / many));
            self.bar(at, [wide * 0.92, thick], face, (paint::GILT, mat::GILT));
            // (Its two ends, seen in the joints.)
            let (way, side) = (unit(sub(at[1], at[0])), unit(cross(unit(sub(at[1], at[0])), face)));
            let out = cross(side, way);
            for (p, s) in [(at[0], -1.0), (at[1], 1.0)] {
                let c = [[-0.46, 0.0], [0.46, 0.0], [0.46, 1.0], [-0.46, 1.0]].map(|[x, y]| add(p, add(mul(side, x * wide), mul(out, y * thick))));
                self.piece(&c, add(p, mul(way, s)), (mul(paint::GILT, 0.6), mat::GILT));
            }
        }
    }
}
/// A place of the unit's on one side of the ship, m.
pub fn on(side: f64, [x, y, z]: V3) -> V3 {
    placed([side * x, y, z])
}
/// The middle of it, for what faces in.
fn middle(z: f64) -> V3 {
    placed([0.0, 0.1, z])
}

/// All of it, both sides.
pub fn room(to: &Mesh, level: Level) {
    let f = Fit { to, level };
    shell(&f);
    if level < 3 {
        for z in [1.08, -1.2, -4.08] {
            arch(&f, z);
        }
        hold(&f);
        cockpit(&f);
    }
}
fn shell(f: &Fit) {
    let (dark, script) = ((paint::ROOM, mat::ROOM), (paint::GILT, mat::SCRIPT));
    let floor = (paint::DECK, mat::DECKED);
    for side in [1.0, -1.0] {
        for w in SECTIONS.windows(2) {
            let ((za, a), (zb, b)) = (w[0], w[1]);
            let quad =
                |i: usize, j: usize| [on(side, [a[i][0], a[i][1], za]), on(side, [b[i][0], b[i][1], zb]), on(side, [b[j][0], b[j][1], zb]), on(side, [a[j][0], a[j][1], za])];
            let within = middle((za + zb) / 2.0);
            let hold = zb < STEP + 0.01;
            for (i, j, paint) in [(0, 1, if hold { script } else { dark }), (1, 2, if zb < 1.6 { script } else { dark }), (2, 3, dark)] {
                // (Not flat where its sections differ: as two pieces.)
                let c = quad(i, j);
                f.piece(&[c[0], c[1], c[2]], within, paint);
                f.piece(&[c[0], c[2], c[3]], within, paint);
            }
            if hold {
                f.piece(&[on(0.0, [0.0, FLOOR, za]), on(0.0, [0.0, FLOOR, zb]), on(side, [b[0][0], FLOOR, zb]), on(side, [a[0][0], FLOOR, za])], within, floor);
            }
        }
        // The cockpit's floor, its step; the front of it.
        let edge = [on(side, [1.84, UP, STEP]), on(side, [1.4, UP, 4.4]), on(side, [1.2, UP, 5.15]), on(side, [0.88, UP, 6.2])];
        f.piece(&[on(0.0, [0.0, UP, STEP]), edge[0], edge[1], edge[2], edge[3], on(0.0, [0.0, UP, 6.2])], middle(4.5), floor);
        let last = SECTIONS[6].1;
        let of = |k: usize| on(side, [last[k][0], last[k][1], 5.15]);
        let [top, low, mid, foot] = [FRONT_TOP, FRONT_LOW, FRONT_MID, FRONT_FLOOR].map(|p| on(side, p));
        for c in [&[of(2), of(3), top][..], &[of(1), of(2), low], &[of(0), of(1), low, foot]] {
            f.piece(c, middle(5.4), dark);
        }
        // (And from there to the frame's own edges.)
        let [high, out, down] = shield_in(REVEAL).map(|p| on(side, p));
        for c in [[of(2), top, high], [of(2), high, out], [of(2), out, down], [of(2), down, low]] {
            f.piece(&c, middle(5.4), dark);
        }
        f.piece(&[foot, low, mid, on(0.0, [0.0, FLOOR, 6.2])], middle(5.0), dark);
        let riser = |x: f64, y: f64| on(side, [x, y, STEP]);
        f.piece(&[riser(0.0, FLOOR), riser(1.88, FLOOR), riser(1.82, UP), riser(0.0, UP)], middle(0.0), dark);
        // (Plated along its edge, as the drawing has it.)
        f.plated([riser(0.02, FLOOR + 0.08), riser(1.82, FLOOR + 0.08)], [0.145, 0.05], [0.0, 0.0, -1.0]);
    }
    let s = SECTIONS[0].1;
    let end = |x: f64, k: usize| on(x, [s[k][0], s[k][1], AFT]);
    f.piece(&[end(-1.0, 0), end(1.0, 0), end(1.0, 1), end(1.0, 2), end(-1.0, 2), end(-1.0, 1)], middle(0.0), dark);
    if f.level < 3 {
        aft_door(f);
    }
}
/// The door in its aft wall, shut: eight-sided as its hatch is, a plated frame round it, a seam down its middle.
fn aft_door(f: &Fit) {
    let at = |x: f64, y: f64, h: f64| add(on(1.0, [x, y, AFT]), [0.0, 0.0, h]);
    let o = [[0.62, FLOOR], [0.78, -0.65], [0.78, 0.35], [0.42, 0.88], [-0.42, 0.88], [-0.78, 0.35], [-0.78, -0.65], [-0.62, FLOOR]];
    let leaf = |s: f64, h: f64| [at(0.0, FLOOR, h), at(0.62 * s, FLOOR, h), at(0.78 * s, -0.65, h), at(0.78 * s, 0.35, h), at(0.42 * s, 0.88, h), at(0.0, 0.88, h)];
    for s in [1.0, -1.0] {
        f.piece(&leaf(s, 0.04), middle(0.0), (mul(paint::STEEL, 0.55), mat::ROOM));
    }
    f.bar([at(0.0, FLOOR, 0.041), at(0.0, 0.88, 0.041)], [0.025, 0.004], [0.0, 0.0, 1.0], (paint::DARK, mat::ROOM));
    for w in o.windows(2) {
        f.plated([at(w[0][0], w[0][1], 0.0), at(w[1][0], w[1][1], 0.0)], [0.2, 0.12], [0.0, 0.0, 1.0]);
    }
}
/// An arch round the hold: up a wall, in along its lean, across the ceiling, plated all along.
fn arch(f: &Fit, z: f64) {
    let [foot, knee, top, _] = section(z);
    for side in [1.0, -1.0] {
        let of = |p: P2| on(side, [p[0], p[1], z]);
        let mid = on(0.0, [0.0, top[1], z]);
        f.plated([of(foot), of(knee)], [0.3, 0.13], [-side, 0.0, 0.0]);
        let lean = unit(cross(sub(of(top), of(knee)), [0.0, 0.0, side]));
        let lean = if lean[0] * side > 0.0 { mul(lean, -1.0) } else { lean };
        f.plated([of(knee), of(top)], [0.3, 0.13], lean);
        f.plated([of(top), mid], [0.3, 0.13], [0.0, -1.0, 0.0]);
    }
}
fn hold(f: &Fit) {
    platform(f);
    for side in [1.0, -1.0] {
        // The two leaning beams the drawing has before the step.
        for way in [1.0, -1.0] {
            f.plated([on(side, [1.7, FLOOR, 0.35]), on(side, [0.32, 1.15, 0.35])], [0.3, 0.09], [0.0, 0.0, way]);
        }
        for z in [-3.35, -2.2, -0.45] {
            cocoon(f, on(side, [section(z)[0][0] - 0.38, FLOOR, z]), side);
        }
        // A lamp along each side of the ceiling.
        for z in [-2.7, -0.3] {
            let at = |x: f64, z: f64| add(on(side, [x, section(z)[2][1], z]), [0.0, -0.012, 0.0]);
            f.piece(&[at(0.62, z - 0.4), at(0.74, z - 0.4), at(0.74, z + 0.4), at(0.62, z + 0.4)], middle(z), (paint::LIT, mat::LIT));
        }
    }
    // By the hatch, on the wall aft of it: what opens it.
    let wall = on(-1.0, [1.93, -0.52, 0.72]);
    let at = |x: f64, y: f64, z: f64| add(wall, [x, y, z]);
    f.piece(&[at(0.03, -0.2, -0.12), at(0.03, -0.2, 0.12), at(0.03, 0.14, 0.12), at(0.03, 0.14, -0.12)], middle(1.0), (paint::GILT, mat::GILT));
    for k in 0..6 {
        let (y, z) = (-0.13 + 0.09 * f64::from(k / 2), -0.045 + 0.09 * f64::from(k % 2));
        let c = [[-0.028, -0.026], [0.028, -0.026], [0.028, 0.026], [-0.028, 0.026]].map(|[a, b]| at(0.036, y + b, z + a));
        f.piece(&c, middle(1.0), if k == 5 { (paint::RED, mat::LIT) } else { (paint::ROOM, mat::ROOM) });
    }
}
/// The platform its rings come up round: slats in a steel rim, a hand high, a post at each corner.
fn platform(f: &Fit) {
    let ([w, d], at) = ([0.78, 1.32], placed([0.0, FLOOR, -1.75]));
    let steel = (paint::STEEL, mat::ROOM);
    let up = |h: f64| add(at, [0.0, h, 0.0]);
    f.block((up(0.0), [w, d]), (up(0.05), [w - 0.02, d - 0.02]), steel);
    let many = if f.level == 0 { 14 } else { 7 };
    for k in 0..many {
        let z = -d + 0.1 + (2.0 * d - 0.2) * (f64::from(k) + 0.5) / f64::from(many);
        let half = (2.0 * d - 0.2) / f64::from(many) / 2.0 - 0.012;
        f.block((add(at, [0.0, 0.05, z]), [w - 0.09, half]), (add(at, [0.0, 0.07, z]), [w - 0.1, half - 0.01]), (mul(paint::STEEL, 0.6), mat::ROOM));
    }
    for (x, z) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let foot = add(at, [x * (w - 0.05), 0.05, z * (d - 0.05)]);
        let high = (1.25 - FLOOR) * super::shape::SCALE - 0.05;
        f.block((foot, [0.08, 0.08]), (add(foot, [0.0, 0.14, 0.0]), [0.06, 0.06]), steel);
        f.block((add(foot, [0.0, 0.14, 0.0]), [0.038, 0.038]), (add(foot, [0.0, high * 0.42, 0.0]), [0.038, 0.038]), steel);
        f.block((add(foot, [0.0, high * 0.42, 0.0]), [0.055, 0.055]), (add(foot, [0.0, high, 0.0]), [0.055, 0.055]), (paint::GILT, mat::GILT));
    }
}
/// A cocoon standing by the wall, as the still by the hatch has them: ringed with bands from its foot to its head, on a stepped base, leaning in with the wall; a
/// ribbed pipe goes from its head up into that.
fn cocoon(f: &Fit, foot: V3, side: f64) {
    let steel = (paint::STEEL, mat::ROOM);
    let groove = (mul(paint::STEEL, 0.35), mat::ROOM);
    f.block((foot, [0.34, 0.4]), (add(foot, [-0.02 * side, 0.26, 0.0]), [0.27, 0.32]), (mul(paint::STEEL, 0.7), mat::ROOM));
    let (bands, round) = if f.level == 0 { (7, 14) } else { (4, 8) };
    // (How wide it is so far up it, how far in from its foot its middle is; its head rounded over.)
    let long = 1.22;
    let wide = |t: f64| (0.2 + 0.12 * sin(PI * (0.14 + 0.72 * t.min(1.0)))) * if t > 0.86 { cos((t - 0.86) / 0.18 * 1.25) } else { 1.0 };
    let ring = |t: f64, less: f64| -> Vec<(V3, V3)> {
        let middle = add(foot, [-side * 0.34 * t * t, 0.24 + long * t, 0.0]);
        (0..=round)
            .map(|k| {
                let a = 2.0 * PI * f64::from(k) / f64::from(round);
                let out = [cos(a), 0.0, sin(a)];
                // (It leans, and draws in at its head: the way out of it is square to the way up it.)
                let up = unit(add([-side * 0.68 * t, long, 0.0], mul(out, (wide(t + 0.01) - wide(t - 0.01)) / 0.02)));
                (add(middle, [out[0] * (wide(t) - less), 0.0, out[2] * (wide(t) * 1.12 - less)]), unit(sub(out, mul(up, dot(out, up)))))
            })
            .collect()
    };
    let strip = |a: &[(V3, V3)], b: &[(V3, V3)], paint: (V3, f64)| {
        for k in 0..a.len() - 1 {
            let c = [a[k], a[k + 1], b[k + 1], b[k]].map(|(p, n)| Corner { p, n, l: None, lit: None });
            f.to.poly(&c, paint.0, paint.1, How::default());
        }
    };
    for k in 0..bands {
        let at = |t: f64| (f64::from(k) + t) / f64::from(bands);
        strip(&ring(at(0.0), 0.0), &ring(at(0.88), 0.0), steel);
        if k + 1 < bands {
            // (A groove in it: down, along, up; but a dark line from further off.)
            if f.level == 0 {
                strip(&ring(at(0.88), 0.0), &ring(at(0.9), 0.025), groove);
                strip(&ring(at(0.9), 0.025), &ring(at(0.98), 0.025), groove);
                strip(&ring(at(0.98), 0.025), &ring(at(1.0), 0.0), groove);
            } else {
                strip(&ring(at(0.88), 0.0), &ring(at(1.0), 0.0), groove);
            }
        }
    }
    let over = 1.0 - 0.12 / f64::from(bands);
    strip(&ring(over, 0.0), &ring(1.04, 0.0), steel);
    if f.level > 1 {
        return;
    }
    // (Its pipe: rings along a bend, every other narrower.)
    let head = add(foot, [-side * 0.34, 0.24 + long * 1.0, 0.0]);
    let many = if f.level == 0 { 12 } else { 6 };
    let bend = |t: f64| {
        let a = t * PI * 0.62;
        (add(head, [side * 0.17 * (1.0 - cos(a)), 0.02 + 0.2 * sin(a), 0.0]), unit([side * 0.17 * sin(a), 0.2 * cos(a), 0.0]))
    };
    let turn = |t: f64, r: f64| -> Vec<(V3, V3)> {
        let (at, way) = bend(t);
        let across = [-way[1], way[0], 0.0];
        (0..=8)
            .map(|k| PI * f64::from(k) / 4.0)
            .map(|a| {
                let out = add(mul(across, cos(a)), [0.0, 0.0, sin(a)]);
                (add(at, mul(out, r)), out)
            })
            .collect()
    };
    for k in 0..many {
        let (a, b) = (f64::from(k) / f64::from(many), f64::from(k + 1) / f64::from(many));
        let dark = k % 2 == 1;
        let r = if dark { 0.075 } else { 0.09 };
        strip(&turn(a, r), &turn(b, r), if dark { groove } else { steel });
    }
}
