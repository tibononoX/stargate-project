//! A chevron (today's `gate3d/mesh.ts` `shoulder`, `arm`, `wedge`, `foot`): the shoulder beside it, the halves of its V with their slats and lamps,
//! the wedge between its arms with the big lamp, the notch down the V's foot.
use super::build::Build;
use super::carving::{SHOULDER_CUTS_LEFT, SHOULDER_CUTS_RIGHT};
use super::frame::{mirrored, on};
use super::layout::{ARM, SHOULDER, WEDGE, through};
use super::{V3, mix, moves, part, stone};

/// The shoulder beside the chevron: its face, leaning back over the gate's edge, the corner cut off it towards the wedge, the wall under its straight
/// front edge, cut back at its tip.
pub fn shoulder(b: &mut Build, side: f64) {
    let (low, tip, back, top, corner, end) = (SHOULDER.low, SHOULDER.tip, SHOULDER.back, SHOULDER.top, SHOULDER.corner, SHOULDER.end);
    let p = |at: V3| mirrored(at, side, 0.0);
    let deep = |[x, y, _]: V3, z: f64| -> V3 { [x * side, y, z] };
    b.face(&[p(low), p(tip), p(back[0]), p(back[1]), p(top)], stone::EDGE);
    b.face_as(&[p(low), p(top), p(corner), p(end)], stone::RIDGE, part::STONE, 0.0, [-side, 0.4, 1.0]);
    b.face_as(&[p(end), p(corner), deep(corner, 0.035), deep(end, 0.035)], stone::DEEP, part::STONE, 0.0, [-side, 0.0, 0.0]);
    b.face_as(&[p(low), p(tip), p(SHOULDER.under), deep(low, SHOULDER.under[2])], stone::DARK, part::STONE, 0.0, [0.0, -1.0, 0.0]);
    b.face_as(&[p(low), p(end), deep(end, 0.035), deep(low, 0.035)], stone::DARK, part::STONE, 0.0, [0.0, -1.0, 0.0]);
    // Its worn edges; the cuts across it, from its front edge to its back one.
    b.line(&[p(low), p(tip)], -0.0005, 1.45, 0.2);
    b.line(&[p(low), p(top)], 0.0004, 1.35, 0.4);
    let along = |t: f64, y: &dyn Fn(f64) -> f64| p([mix(low[0], tip[0], t), y(mix(low[0], tip[0], t)), mix(low[2], tip[2], t) + 0.0004]);
    let ahead = |x: f64| through(&[[low[0], low[1]], [tip[0], tip[1]]], x);
    let behind = |x: f64| through(&[[top[0], top[1]], [back[1][0], back[1][1]], [back[0][0], back[0][1]], [tip[0], tip[1]]], x);
    for [t0, t1] in if side > 0.0 { SHOULDER_CUTS_RIGHT } else { SHOULDER_CUTS_LEFT } {
        b.groove(&[along(t0, &ahead), along(t1, &behind)], -0.00045, 0.5, 0.2, 1.25);
    }
}

/// Across the V at a height: its outer edge, its ridge, its inner edge.
struct Across {
    o: V3,
    m: V3,
    i: V3,
}
/// Half of the V as it is made: which side, whether its lamps shine.
struct Half {
    side: f64,
    lamps: bool,
}
/// (Its own thickness: more at its head.)
fn thick(y: f64) -> f64 {
    0.003 + 0.035 * (y - ARM.outer[1][1])
}
fn under([x, y, z]: V3, thick: f64) -> V3 {
    [x, y, z - thick]
}
fn worn(b: &mut Build, points: &[V3], light: f64) {
    b.line(points, 0.00045, light, 0.2);
}
impl Half {
    /// Across it at a height, so much sunk, so much narrower.
    fn across(&self, y: f64, low: f64, more: f64) -> Across {
        let (o, m, i) = (on(ARM.outer, y), on(ARM.ridge, y), on(ARM.inner, y));
        Across {
            o: mirrored([o[0] + more, y, o[2] - low], self.side, 0.0),
            m: mirrored([m[0], y, m[2] - low], self.side, 0.0),
            i: mirrored([i[0] - more, y, i[2] - low], self.side, 0.0),
        }
    }
    fn walls(&self, b: &mut Build, [o0, o1, i0, i1]: [V3; 4], stone: f64) {
        b.face_as(&[o0, o1, under(o1, thick(o1[1])), under(o0, thick(o0[1]))], stone, part::STONE, 0.0, [self.side, -0.5, 0.0]);
        b.face_as(&[i0, i1, under(i1, 0.012), under(i0, 0.012)], stone::DEEP, part::STONE, 0.0, [-self.side, 0.0, 0.0]);
    }
    /// A slat, or the lamp under it.
    fn piece(&self, b: &mut Build, y0: f64, y1: f64, lamp: bool) {
        let (low, more) = if lamp { (0.0014, 0.0) } else { (0.0, 0.0004) };
        let (u, d) = (self.across(y0, low, more), self.across(y1, low, more));
        let (stone, part) = if !lamp {
            (stone::STEEL, part::STONE)
        } else if self.lamps {
            (stone::SLAT, part::SLAT)
        } else {
            (stone::SLAB, part::STONE)
        };
        b.face_as(&[u.o, u.m, d.m, d.o], stone, part, self.side, [0.0, 0.0, 1.0]);
        b.face_as(&[u.m, u.i, d.i, d.m], stone, part, self.side, [0.0, 0.0, 1.0]);
        self.walls(b, [u.o, d.o, u.i, d.i], if lamp { stone::DEEP } else { stone::DARK });
        if lamp {
            return;
        }
        worn(b, &[u.m, d.m], 1.35);
        // (A slat's own thickness, over the lamp below it.)
        b.face_as(&[d.o, d.m, under(d.m, 0.0015), under(d.o, 0.0015)], stone::DEEP, part::STONE, 0.0, [0.0, -1.0, 0.0]);
        b.face_as(&[d.m, d.i, under(d.i, 0.0015), under(d.m, 0.0015)], stone::DEEP, part::STONE, 0.0, [0.0, -1.0, 0.0]);
    }
}

/// Half of the V: a slab over the ring, leaning as the gate does, its broad side falling away outwards from a ridge, the other down to the wedge; its
/// slats, a lamp between two (`lamps`: none on the gate's back).
pub fn arm(b: &mut Build, side: f64, lamps: bool) {
    b.moves = moves::ARMS;
    let half = Half { side, lamps };
    let (head, end) = (ARM.outer[0][1], ARM.lamps);
    let slat = (head - end) / ARM.slats as f64;
    for i in 0..ARM.slats {
        let y = head - i as f64 * slat;
        half.piece(b, y, y - slat / 2.0, false);
        half.piece(b, y - slat / 2.0, y - slat, true);
    }
    // Solid from there to its foot; its foot, half of it: its face falling away to the edge, a slope up from the wedge.
    let u = half.across(end, 0.0, 0.0);
    let (o, m, i) = (mirrored(ARM.outer[1], side, 0.0), mirrored(ARM.ridge[1], side, 0.0), mirrored(ARM.inner[1], side, 0.0));
    let middle = |[_, y, z]: V3| -> V3 { [0.0, y, z] };
    b.face(&[u.o, u.m, m, o], stone::STEEL);
    b.face(&[u.m, u.i, i, m], stone::STEEL);
    b.face(&[m, o, middle(o), middle(m)], stone::STEEL);
    b.face(&[i, m, middle(m), middle(i)], stone::STEEL);
    half.walls(b, [u.o, o, u.i, i], stone::DARK);
    b.face_as(&[o, middle(o), under(middle(o), thick(o[1])), under(o, thick(o[1]))], stone::DARK, part::STONE, 0.0, [0.0, -1.0, 0.0]);
    // The edges that wear bright.
    worn(b, &[u.m, m, middle(m)], 1.35);
    worn(b, &[m, o], 1.3);
    worn(b, &[u.o, o, middle(o)], 1.45);
    b.moves = moves::NONE;
}

/// Half of the wedge: a deep block, a broad rail each side of the big lamp, level then sloping in to it, folded back over the gate's edge; the stud
/// in the hollow at its crook, the spike under it. `lamps`: whether its lamp shines; `under`: how high what it stands on is.
pub fn wedge(b: &mut Build, side: f64, lamps: bool, under: &dyn Fn(f64) -> f64) {
    b.moves = moves::WEDGE;
    let p = |at: V3| mirrored(at, side, 0.0);
    let middle = |[_, y, z]: V3, up: f64| -> V3 { [0.0, y, z + up] };
    let floor = |[x, y, _]: V3| -> V3 { [x, y, under(y).min(0.058)] };
    let (glass, shines) = if lamps { (stone::GLASS, part::LAMP) } else { (stone::SLAB, part::STONE) };
    let (top, fold, end) = (p(WEDGE.outer[0]), p(WEDGE.outer[1]), p(WEDGE.outer[2]));
    let (glass_top, glass_fold, glass_end) = (p(WEDGE.lamp[0]), p(WEDGE.lamp[1]), p(WEDGE.lamp[2]));
    let hollow = p(WEDGE.hollow);
    // Where a rail begins to slope in to the lamp.
    let turn = |[gx, gy, _]: V3, [ox, oy, oz]: V3| -> V3 { [mix(gx, ox, 0.3), mix(gy, oy, 0.3), oz] };
    let (turn_top, turn_fold) = (turn(glass_top, top), turn(glass_fold, fold));
    b.face(&[top, turn_top, turn_fold, fold], stone::STEEL);
    b.face(&[fold, turn_fold, hollow, end], stone::STEEL);
    b.face(&[hollow, end, middle(end, 0.0), middle(hollow, 0.0)], stone::STEEL);
    b.face_as(&[turn_top, glass_top, glass_fold, turn_fold], stone::STEEL, part::STONE, 0.0, [-side, 0.0, 1.0]);
    b.face_as(&[turn_fold, glass_fold, glass_end, hollow], stone::STEEL, part::STONE, 0.0, [-side, 0.0, 1.0]);
    b.face_as(&[hollow, glass_end, middle(glass_end, -0.002), middle(hollow, -0.003)], stone::DARK, part::STONE, 0.0, [0.0, 1.0, 1.0]);
    b.face_as(&[middle(glass_top, 0.0), glass_top, glass_fold, middle(glass_fold, 0.0)], glass, shines, 0.0, [0.0, 0.0, 1.0]);
    b.face_as(&[middle(glass_fold, 0.0), glass_fold, glass_end, middle(glass_end, 0.0)], glass, shines, 1.0, [0.0, 0.0, 1.0]);
    for (a, c) in [(top, fold), (fold, end)] {
        b.face_as(&[a, c, floor(c), floor(a)], stone::DARK, part::STONE, 0.0, [side, -0.3, 0.0]);
    }
    b.face_as(&[end, middle(end, 0.0), floor(middle(end, 0.0)), floor(end)], stone::DARK, part::STONE, 0.0, [0.0, -1.0, 0.0]);
    // The stud, an arrowhead from the lamp's foot to its tip; the spike, the same, on the wall under it.
    let at = |x: f64, y: f64, up: f64| -> V3 { [x * side, y, on([WEDGE.outer[1], WEDGE.outer[2]], y)[2] + up] };
    let (peak, tip, shoulder) = (at(0.0, 0.9345, 0.0034), at(0.0, 0.921, -0.0009), at(0.0088, 0.9355, -0.0032));
    b.face(&[peak, shoulder, at(0.0075, 0.927, -0.0021), tip], stone::SLATE);
    b.face_as(&[peak, shoulder, at(0.0, 0.937, -0.0034)], stone::RIDGE, part::STONE, 0.0, [0.0, 1.0, 0.3]);
    b.face(&[at(0.0, 0.91, -0.003), at(0.0065, 0.91, -0.0085), [0.0, 0.8985, end[2] - 0.0085]], stone::SLATE);
    // The edges that wear bright.
    b.line(&[turn_top, turn_fold, hollow, middle(hollow, 0.0)], 0.00045, 1.45, 0.2);
    b.line(&[top, fold, end, middle(end, 0.0)], 0.00045, 1.35, 0.2);
    b.line(&[fold, turn_fold], 0.00045, 1.3, 0.2);
    b.moves = moves::NONE;
}

/// The notch down the V's foot, dark, its far side lit.
pub fn foot(b: &mut Build) {
    b.moves = moves::ARMS;
    let ([_, y0, z0], [_, y1, z1]) = (ARM.ridge[1], ARM.outer[1]);
    b.line(&[[-0.0005, y0 + 0.002, z0 - 0.002], [-0.0005, y0, z0], [-0.0005, y1, z1]], 0.0014, 0.3, 0.0);
    b.line(&[[0.0013, y0, z0], [0.0013, y1, z1]], 0.0005, 1.5, 0.0);
    b.moves = moves::NONE;
}
