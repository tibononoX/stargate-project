//! What the Tel'tak's inside, its bay and its hatch are put together of: flat pieces, blocks, bars, the set's gold plates, its borders of leaves, its boards.
use super::paint;
use super::shape::{SCALE, placed};
use crate::jumper::mesh::{Corner, How, Level, Mesh, add, cross, dot, mat, mul, sub, unit};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use base::sums::length;
use std::f64::consts::PI;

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
/// The middle of four corners that lie in a plane; what goes round them, cut aslant at each as a window's frame is: how far from corner `k` a place of that is, so far outward across the two sides that
/// meet there and so far up from the plane, towards `eye`.
pub fn mitred(c: [V3; 4], eye: V3) -> (V3, impl Fn(usize, f64, f64) -> V3) {
    let middle = mul(c.into_iter().fold([0.0; 3], add), 0.25);
    // (The way out of its plane; the way outward across each side.)
    let out = facing(&c, eye);
    let sides: [V3; 4] = std::array::from_fn(|k| {
        let (a, b) = (c[k], c[(k + 1) % 4]);
        let mid = mul(add(a, b), 0.5);
        let side = unit(cross(sub(b, a), out));
        if dot(side, sub(mid, middle)) < 0.0 { mul(side, -1.0) } else { side }
    });
    let at = move |k: usize, wide: f64, high: f64| {
        let (s, t) = (sides[(k + 3) % 4], sides[k]);
        mul(add(mul(add(cross(t, out), cross(out, s)), wide), mul(cross(s, t), high)), 1.0 / dot(s, cross(t, out)))
    };
    (middle, at)
}
/// How long and how high a four-cornered face is, in the mean.
fn sides(c: &[V3; 4]) -> P2 {
    let far = |a: usize, b: usize| length(sub(c[a], c[b]));
    [(far(0, 1) + far(3, 2)) / 2.0, (far(0, 3) + far(1, 2)) / 2.0]
}
impl Fit<'_> {
    /// A flat piece, m, seen from the side `within` is on; where on it each place is: along its first side, and up from it.
    pub fn piece(&self, c: &[V3], within: V3, paint: (V3, f64)) {
        self.flat(c, within, paint, None);
    }
    /// One narrower at its top, what is cut in it upright all the same (a plate's is stretched to its corners, and leans with its sides): its sides cut that. It tells how long its foot
    /// is, and how high it is.
    pub fn upright(&self, c: [V3; 4], within: V3, paint: (V3, f64)) {
        self.flat(&c, within, paint, Some([length(sub(c[1], c[0])), length(sub(add(c[2], c[3]), add(c[0], c[1]))) / 2.0]));
    }
    fn flat(&self, c: &[V3], within: V3, (col, stuff): (V3, f64), size: Option<P2>) {
        let n = facing(c, within);
        let along = unit(sub(c[1], c[0]));
        let up = cross(n, along);
        let corners: Vec<Corner> = c.iter().map(|p| Corner { p: *p, n, l: Some([dot(sub(*p, c[0]), along), dot(sub(*p, c[0]), up).abs()]), lit: None }).collect();
        self.to.poly(&corners, col, stuff, How { size, ..How::facing(n) });
    }
    /// A four-cornered piece that need not be flat: two flat ones, what is drawn on them going on from one to the other, lit as one bent face.
    pub fn bent(&self, c: [V3; 4], within: V3, paint: (V3, f64)) {
        self.going_on(c, within, paint, 0.0);
    }
    /// One that goes on from another, so long already, m, by its foot: what is written on them is one writing.
    pub fn going_on(&self, c: [V3; 4], within: V3, (col, stuff): (V3, f64), from: f64) {
        let along = unit(sub(c[1], c[0]));
        // (How it faces at each of its corners, by its two edges there.)
        let faces = [0, 1, 2, 3].map(|k| facing(&[c[(k + 3) % 4], c[k], c[(k + 1) % 4]], within));
        for t in [[0, 1, 2], [0, 2, 3]] {
            let n = facing(&t.map(|k| c[k]), within);
            let up = cross(n, along);
            let corners = t.map(|k| Corner { p: c[k], n: faces[k], l: Some([from + dot(sub(c[k], c[0]), along), dot(sub(c[k], c[0]), up).abs()]), lit: None });
            self.to.poly(&corners, col, stuff, How::facing(n));
        }
    }
    /// A four-cornered plate, m, flat or not: how far in from its edges a place of it is is told, for its paint to wear them.
    pub fn plate(&self, c: [V3; 4], within: V3, paint: (V3, f64)) {
        let size = sides(&c);
        self.told(c, size, size, within, paint);
    }
    /// What is cut out of a plate: one as well where four corners are left of it.
    pub fn board(&self, c: &[V3], within: V3, paint: (V3, f64)) {
        match c {
            [a, b, d, e] => self.plate([*a, *b, *d, *e], within, paint),
            _ => self.piece(c, within, paint),
        }
    }
    /// Two flat pieces between four corners, that tell where on them a place is: from nought at the first one to `to` at the one across; and how large they are.
    fn told(&self, c: [V3; 4], [x, y]: P2, size: P2, within: V3, paint: (V3, f64)) {
        self.told_as(c, [[0.0, 0.0], [x, 0.0], [x, y], [0.0, y]], size, within, paint);
    }
    /// The same, each corner told what it is told.
    pub fn told_as(&self, c: [V3; 4], l: [P2; 4], size: P2, within: V3, (col, stuff): (V3, f64)) {
        for t in [[0, 1, 2], [0, 2, 3]] {
            let n = facing(&t.map(|k| c[k]), within);
            let corners = t.map(|k| Corner { p: c[k], n, l: Some(l[k]), lit: None });
            self.to.poly(&corners, col, stuff, How { size: Some(size), ..How::facing(n) });
        }
    }
    /// A flat plate with a window sunk in it, by their corners, m, the window's each beside the plate's: every edge straight at every level. Where on it a place is goes
    /// on over all of it, in the unit.
    pub fn glazed(&self, [out, pane]: [[V3; 4]; 2], deep: f64, within: V3, [plate, sunk]: [(V3, f64); 2]) {
        let n = facing(&out, within);
        let along = unit(sub(out[1], out[0]));
        let up = cross(n, along);
        // (A frame's side may lean from its pane's plane: by its own way out.)
        let face = |c: [V3; 4], (col, stuff): (V3, f64)| {
            let n = facing(&c, within);
            let l = |p: V3| [dot(sub(p, out[0]), along), dot(sub(p, out[0]), up).abs()].map(|v| v / SCALE);
            self.to.poly(&c.map(|p| Corner { p, n, l: Some(l(p)), lit: None }), col, stuff, How::facing(n));
        };
        let floor = pane.map(|p| sub(p, mul(facing(&pane, within), deep)));
        let mid = mul(pane.iter().fold([0.0; 3], |s, p| add(s, *p)), 0.25);
        for k in 0..4 {
            let j = (k + 1) % 4;
            face([out[k], out[j], pane[j], pane[k]], plate);
            self.piece(&[pane[k], pane[j], floor[j], floor[k]], mid, (paint::LET_IN, mat::STONE));
        }
        face(floor, sunk);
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
            self.plate(c, add(mid, sub(mid, from)), paint);
        }
        self.plate(b, add(top.0, sub(top.0, foot.0)), paint);
    }
    /// A block standing square between two corners of the unit's, on one side of the ship.
    pub fn stood(&self, side: f64, [lo, hi]: [V3; 2], paint: (V3, f64)) {
        let (a, b) = (on(side, lo), on(side, hi));
        let half = [(b[0] - a[0]).abs() / 2.0, (b[2] - a[2]).abs() / 2.0];
        let mid = |y: f64| [(a[0] + b[0]) / 2.0, y, (a[2] + b[2]) / 2.0];
        self.block((mid(a[1]), half), (mid(b[1]), half), paint);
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
            self.plate(c, add(mid, mul(off, 10.0)), paint);
        }
    }
    /// One closed at both its ends.
    pub fn closed(&self, ends: [V3; 2], size: P2, face: V3, paint: (V3, f64)) {
        let along = unit(sub(ends[1], ends[0]));
        let side = unit(cross(along, face));
        let out = cross(side, along);
        self.bar(ends, size, face, paint);
        for (p, way) in ends.into_iter().zip([-1.0, 1.0]) {
            let c = [[-1.0, 0.0], [1.0, 0.0], [1.0, 1.0], [-1.0, 1.0]].map(|[s, o]| add(p, add(mul(side, s * size[0] / 2.0), mul(out, o * size[1]))));
            self.plate(c, add(p, mul(along, way * 9.0)), paint);
        }
    }
    /// A board that goes from place to place, m, lying on a face at each stretch (the way out of that), so wide, so thick: cut aslant where it turns, closed at its ends, the last
    /// one cut along `cut` if it is told one.
    pub fn course(&self, (places, outs): (&[V3], &[V3]), cut: Option<V3>, [wide, thick]: P2, paint: (V3, f64)) {
        let last = outs.len() - 1;
        let sides: Vec<V3> = outs.iter().enumerate().map(|(k, n)| unit(cross(unit(sub(places[k + 1], places[k])), *n))).collect();
        let both = |a: V3, b: V3| mul(add(a, b), 1.0 / (1.0 + dot(a, b)));
        let at = |i: usize, s: f64, o: f64| {
            let (a, b) = (i.saturating_sub(1), i.min(last));
            let side = cut.filter(|_| i > last).map_or_else(|| both(sides[a], sides[b]), |c| mul(c, 1.0 / dot(c, sides[last])));
            add(places[i], add(mul(side, s * wide / 2.0), mul(both(outs[a], outs[b]), o)))
        };
        // (From a little within the face: that is not quite flat.)
        const UNDER: f64 = -0.012;
        for k in 0..=last {
            let mid = mul(add(places[k], places[k + 1]), 0.5);
            for (p, q, way) in [([-1.0, thick], [1.0, thick], outs[k]), ([1.0, thick], [1.0, UNDER], sides[k]), ([-1.0, UNDER], [-1.0, thick], mul(sides[k], -1.0))] {
                self.plate([at(k, p[0], p[1]), at(k + 1, p[0], p[1]), at(k + 1, q[0], q[1]), at(k, q[0], q[1])], add(mid, mul(way, 9.0)), paint);
            }
        }
        for (i, way) in [(0, sub(places[0], places[1])), (last + 1, sub(places[last + 1], places[last]))] {
            self.plate([at(i, -1.0, UNDER), at(i, 1.0, UNDER), at(i, 1.0, thick), at(i, -1.0, thick)], add(places[i], mul(unit(way), 9.0)), paint);
        }
    }
    /// A frame round these corners, flat on the plane they lie in, so far within them and beyond, so thick towards `eye`'s side of it and so deep on the other: cut aslant at each, as a
    /// window's is, any two of its bars sharing that cut; none goes further than `far` out past one.
    pub fn framed(&self, c: [V3; 4], ([within, beyond], [thick, deep], far): (P2, P2, f64), eye: V3, paint: (V3, f64)) {
        let (middle, at) = mitred(c, eye);
        // (At a corner: its outer edge's place and its inner one's, on the wall, then as high as it is thick: where both bars' edges are, so that each is as wide all along.)
        let cut: [[V3; 4]; 4] = std::array::from_fn(|k| {
            let outer = at(k, beyond, 0.0);
            let drawn = mul(outer, (far / length(outer)).min(1.0) - 1.0);
            [add(outer, drawn), at(k, -within, -deep), add(at(k, beyond, thick), drawn), at(k, -within, thick)].map(|p| add(c[k], p))
        });
        for k in 0..4 {
            let (a, b) = (cut[k], cut[(k + 1) % 4]);
            let mid = mul(add(c[k], c[(k + 1) % 4]), 0.5);
            let off = sub(mid, middle);
            self.plate([a[2], b[2], b[3], a[3]], eye, paint);
            self.plate([a[2], b[2], b[0], a[0]], add(mid, mul(off, 9.0)), paint);
            self.plate([a[3], b[3], b[1], a[1]], middle, paint);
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
            if self.level == 0 && wide > 0.18 {
                self.raised(at, [wide, thick], face);
            }
            // (Its two ends, seen in the joints.)
            let (way, side) = (unit(sub(at[1], at[0])), unit(cross(unit(sub(at[1], at[0])), face)));
            let out = cross(side, way);
            for (p, s) in [(at[0], -1.0), (at[1], 1.0)] {
                let c = [[-0.46, 0.0], [0.46, 0.0], [0.46, 1.0], [-0.46, 1.0]].map(|[x, y]| add(p, add(mul(side, x * wide), mul(out, y * thick))));
                self.piece(&c, add(p, mul(way, s)), (mul(paint::GILT, 0.6), mat::GILT));
            }
        }
    }
    /// What stands on a plate: a smaller one on its middle, two fine grooves along that.
    fn raised(&self, [a, b]: [V3; 2], [wide, thick]: P2, face: V3) {
        let along = |t: f64| add(a, mul(sub(b, a), t));
        self.bar([along(0.16), along(0.84)], [wide * 0.62, thick + 0.012], face, (mul(paint::GILT, 1.08), mat::GILT));
        let side = unit(cross(unit(sub(b, a)), face));
        for s in [-0.09, -0.02] {
            let off = mul(side, s * wide);
            self.bar([add(along(0.2), off), add(along(0.8), off)], [0.008, thick + 0.0135], face, (mul(paint::GILT, 0.25), mat::GILT));
        }
    }
    /// A gold strip with a row of pointed leaves in it, from one place to another, so high, seen from the side `within` is on: the set's border.
    pub fn leafed(&self, [a, b]: [V3; 2], up: V3, within: V3) {
        let (long, high) = (length(sub(b, a)), length(up));
        let many = (long / (high * 0.5)).round().max(1.0);
        self.leaves([a, b, add(b, up), add(a, up)], many, within);
    }
    /// So many leaves side by side on a four-cornered face, m, from its foot's two corners round to its top's: its paint cuts them in it, each standing between two rails.
    pub fn leaves(&self, c: [V3; 4], many: f64, within: V3) {
        let [wide, high] = sides(&c);
        // (Narrower to its top: a piece a leaf, or each would lean at the seam between the two.)
        let slanted = length(sub(sub(c[1], c[0]), sub(c[2], c[3]))) > 0.02 * wide;
        let n = if slanted { many as usize } else { 1 };
        let on = |a: V3, b: V3, k: usize| add(a, mul(sub(b, a), k as f64 / n as f64));
        for k in 0..n {
            let one = [on(c[0], c[1], k), on(c[0], c[1], k + 1), on(c[3], c[2], k + 1), on(c[3], c[2], k)];
            self.told(one, [many / n as f64, high], [wide / many, high], within, (paint::GILT, mat::LEAFED));
        }
    }
    /// A leaning beam from its foot's middle to its head's, m, so wide across the ship and so deep: plated on the two faces that look up and down; on the two that
    /// look inboard and outboard plated as well, or a dark panel there between two rows of plates.
    pub fn beam(&self, [foot, head]: [V3; 2], [wide, deep]: P2, panelled: bool) {
        let along = unit(sub(head, foot));
        let side = unit(sub([1.0, 0.0, 0.0], mul(along, along[0])));
        let up = cross(along, side);
        let ends = |off: V3| [add(foot, off), add(head, off)];
        for s in [1.0, -1.0] {
            self.bar([foot, head], [wide, deep / 2.0], mul(up, s), (paint::SMOKE, mat::ROOM));
            self.plated(ends(mul(up, s * (deep / 2.0 - 0.01))), [wide, 0.06], mul(up, s));
            let face = mul(side, s * (wide / 2.0 - 0.01));
            if panelled {
                for e in [1.0, -1.0] {
                    self.plated(ends(add(face, mul(up, e * (deep / 2.0 - 0.06)))), [0.13, 0.045], mul(side, s));
                }
            } else {
                self.plated(ends(face), [deep, 0.05], mul(side, s));
            }
        }
    }
    /// What is turned round an axis from a place: its outline, each place of it so far along that and so far from it, out of it to the left of the way that goes; of so many sides.
    pub fn turned(&self, (at, axis): (V3, V3), outline: &[P2], many: usize, paint: (V3, f64)) {
        let ways: Vec<V3> = (0..many).map(|k| across(axis, 2.0 * PI * k as f64 / many as f64)).collect();
        let place = |[along, wide]: P2, k: usize| add(at, add(mul(axis, along), mul(ways[k % many], wide)));
        for w in outline.windows(2) {
            let [a, b] = [w[0], w[1]];
            for k in 0..many {
                let out = add(mul(axis, a[1] - b[1]), mul(unit(add(ways[k], ways[(k + 1) % many])), b[0] - a[0]));
                let c = [place(a, k), place(a, k + 1), place(b, k + 1), place(b, k)];
                let seen = add(place([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], k), mul(unit(out), 9.0));
                // (Its end, where it closes, is of three corners.)
                match (a[1] == 0.0, b[1] == 0.0) {
                    (true, _) => self.piece(&[c[0], c[2], c[3]], seen, paint),
                    (_, true) => self.piece(&c[..3], seen, paint),
                    _ => self.piece(&c, seen, paint),
                }
            }
        }
    }
    /// A face of boards lying one over another, dark between them: from its foot to its top, so high each.
    pub fn boarded(&self, [a, b]: [V3; 2], up: V3, within: V3, paint: (V3, f64)) {
        let n = if self.level > 1 { 1 } else { (length(up) / 0.105).round().max(1.0) as usize };
        self.piece(&[a, b, add(b, up), add(a, up)], within, (paint::BLACK, mat::ROOM));
        let out = mul(facing(&[a, b, add(b, up)], within), 0.012);
        for k in 0..n {
            let [lo, hi] = [0.08, 0.96].map(|t| mul(up, (k as f64 + t) / n as f64));
            // (Each leans out to its foot: its edge shows.)
            self.plate([add(add(a, lo), out), add(add(b, lo), out), add(b, hi), add(a, hi)], within, paint);
        }
    }
}
/// A way across an axis, so far round it: from level, up first.
pub fn across(axis: V3, a: f64) -> V3 {
    let level = if axis[1].abs() > 0.99 { [1.0, 0.0, 0.0] } else { unit(cross([0.0, 1.0, 0.0], axis)) };
    let up = cross(axis, level);
    add(mul(level, cos(a)), mul(up, sin(a)))
}
/// A place of the unit's on one side of the ship, m.
pub fn on(side: f64, [x, y, z]: V3) -> V3 {
    placed([side * x, y, z])
}
