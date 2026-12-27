//! What the Tel'tak's inside, its bay and its hatch are put together of: flat pieces, blocks, bars, the set's gold plates, its borders of leaves, its boards.
use super::paint;
use super::shape::{SCALE, placed};
use crate::jumper::mesh::{Corner, How, Level, Mesh, add, cross, dot, mat, mul, sub, unit};
use crate::jumper::{P2, V3};
use base::sums::length;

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
    /// A four-cornered piece that need not be flat: two flat ones, what is drawn on them going on from one to the other.
    pub fn bent(&self, c: [V3; 4], within: V3, (col, stuff): (V3, f64)) {
        let along = unit(sub(c[1], c[0]));
        for t in [[c[0], c[1], c[2]], [c[0], c[2], c[3]]] {
            let n = facing(&t, within);
            let up = cross(n, along);
            let corners = t.map(|p| Corner { p, n, l: Some([dot(sub(p, c[0]), along), dot(sub(p, c[0]), up).abs()]), lit: None });
            self.to.poly(&corners, col, stuff, How::facing(n));
        }
    }
    /// A flat plate with a window sunk in it, by their corners, m, the window's each beside the plate's: every edge straight at every level. Where on it a place is goes
    /// on over all of it, in the unit.
    pub fn glazed(&self, [out, pane]: [[V3; 4]; 2], deep: f64, within: V3, [plate, sunk]: [(V3, f64); 2]) {
        let n = facing(&out, within);
        let along = unit(sub(out[1], out[0]));
        let up = cross(n, along);
        let face = |c: [V3; 4], (col, stuff): (V3, f64)| {
            let l = |p: V3| [dot(sub(p, out[0]), along), dot(sub(p, out[0]), up).abs()].map(|v| v / SCALE);
            self.to.poly(&c.map(|p| Corner { p, n, l: Some(l(p)), lit: None }), col, stuff, How::facing(n));
        };
        let floor = pane.map(|p| sub(p, mul(n, deep)));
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
            self.piece(&c, add(mid, sub(mid, from)), paint);
        }
        self.piece(&b, add(top.0, sub(top.0, foot.0)), paint);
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
    /// A gold strip with a row of pointed leaves on it, from one place to another, so high, seen from the side `within` is on: the set's border.
    pub fn leafed(&self, [a, b]: [V3; 2], up: V3, within: V3) {
        let far = add(b, up);
        self.piece(&[a, b, far, add(a, up)], within, (paint::GILT, mat::GILT));
        if self.level > 0 {
            return;
        }
        let along = sub(b, a);
        let n = facing(&[a, b, far], within);
        let many = (length(along) / (length(up) * 0.5)).round().max(1.0);
        for k in 0..many as usize {
            self.leaf(&|x, y| add(add(a, mul(along, (k as f64 + x) / many)), mul(up, y)), n, within);
        }
    }
    /// One leaf of a border: a pointed one in low relief, dark round it; where it is by its shares across and up, the way out of the face it lies on.
    pub fn leaf(&self, at: &dyn Fn(f64, f64) -> V3, out: V3, within: V3) {
        for (half, lo, hi, lift, tone) in [(0.40, 0.07, 0.94, 0.004, 0.36), (0.26, 0.13, 0.80, 0.008, 1.05)] {
            let c = [[-half, lo], [half, lo], [half, 0.55 * hi], [0.0, hi], [-half, 0.55 * hi]].map(|[x, y]| add(at(0.5 + x, y), mul(out, lift)));
            self.piece(&c, within, (mul(paint::GILT, tone), mat::GILT));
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
    /// A face of boards lying one over another, dark between them: from its foot to its top, so high each.
    pub fn boarded(&self, [a, b]: [V3; 2], up: V3, within: V3, paint: (V3, f64)) {
        let n = if self.level > 1 { 1 } else { (length(up) / 0.105).round().max(1.0) as usize };
        self.piece(&[a, b, add(b, up), add(a, up)], within, (paint::BLACK, mat::ROOM));
        let out = mul(facing(&[a, b, add(b, up)], within), 0.012);
        for k in 0..n {
            let [lo, hi] = [0.08, 0.96].map(|t| mul(up, (k as f64 + t) / n as f64));
            // (Each leans out to its foot: its edge shows.)
            self.piece(&[add(add(a, lo), out), add(add(b, lo), out), add(b, hi), add(a, hi)], within, paint);
        }
    }
}
/// A place of the unit's on one side of the ship, m.
pub fn on(side: f64, [x, y, z]: V3) -> V3 {
    placed([side * x, y, z])
}
