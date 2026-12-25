//! What closes a pod's bay at the hull's rear, the pod in (the owner, 2026-12-25: "needs to fully enclose on the back"): a block on the panel's inner
//! side, as wide as the mouth but a seam round it, its aft face a finger's breadth in from the rear's plane; and a wedge that stays in the mouth's
//! upper inner corner, where the raised engine's foot comes over the block once the pod is out.
use super::THICK;
use super::bay::{MOUTH_DEEP, mouth};
use crate::jumper::laid::Worn;
use crate::jumper::mesh::{Mesh, add, colour, cross, dot, mat, mul, sub, unit};
use crate::jumper::relief::{Surface, inset, triangles};
use crate::jumper::shape::{Round, Shape, ends};
use crate::jumper::side::{round_at, round_to};
use crate::jumper::{P2, V3};

/// The seam beside the block, at its foot and its head (these turn as it goes), m; how far in from the rear's plane its face is; the plate on that:
/// how far in from its edge, how thick.
const SEAM: P2 = [0.008, 0.014];
const SUNK: f64 = 0.012;
const PLATE: P2 = [0.035, 0.006];
/// Its corner cut off: from how high at its inner side, to how far across at its head.
const CUT: P2 = [1.075, 1.475];
/// How deep it is along the ship: at its foot, at its head.
const DEEP: P2 = [0.48, 0.3];

/// Across and up, so far aft of the rear's plane.
fn on_rear(s: &Shape) -> Surface<'static> {
    let e = ends(s);
    Surface::new(move |x, y, h| [x, y, e.rear_at(y) - h], move |_, _| e.rear_out, Vec::new())
}
/// A block from its aft face forward, so deep at each height: its face, its sides, its fore end dark.
fn block(mesh: &Mesh, on: &Surface, poly: &[P2], deep: &dyn Fn(f64) -> f64) {
    let hull = colour(mat::HULL);
    mesh.laid(on, poly, -SUNK, mul(hull, 0.97), mat::HULL, false, None);
    mesh.worn(on, poly, -SUNK, mul(hull, 0.97), Worn::default());
    let fore = |[x, y]: P2| on.at(x, y, -deep(y));
    let middle = mul(poly.iter().fold([0.0; 3], |m, p| add(m, fore(*p))), 1.0 / poly.len() as f64);
    for (i, &a) in poly.iter().enumerate() {
        let b = poly[(i + 1) % poly.len()];
        let quad = [on.at(a[0], a[1], -SUNK), on.at(b[0], b[1], -SUNK), fore(b), fore(a)];
        let n: V3 = unit(cross(sub(quad[2], quad[0]), sub(quad[3], quad[1])));
        let n = if dot(n, sub(quad[3], middle)) > 0.0 { n } else { mul(n, -1.0) };
        for half in [[0, 1, 2], [0, 2, 3]] {
            mesh.flat(&half.map(|k| quad[k]), n, mul(hull, 0.86), mat::HULL);
        }
    }
    for t in triangles(poly) {
        mesh.flat(&t.map(|k| fore(poly[k])), [0.0, 0.0, 1.0], mul(hull, 0.5), mat::HULL);
    }
}

/// The block, shut: the panel's.
pub fn closing(mesh: &Mesh, s: &Shape, flank: &[Round]) {
    let (on, all, [beside, over]) = (on_rear(s), mouth(flank), SEAM);
    let (foot, head) = (all[0][1] + over, all[all.len() - 1][1] - over);
    // (Out to just within the panel's inner face.)
    let out = |y: f64| {
        let q = round_at(flank, round_to(flank, y));
        [q.x - q.n[0] * (THICK - 0.005), y]
    };
    let mut poly = vec![out(foot), [all[1][0] + beside, foot]];
    poly.extend(all[2..all.len() - 2].iter().map(|p| [p[0] + beside, p[1]]));
    poly.extend([[all[all.len() - 2][0] + beside, CUT[0]], [CUT[1], head], out(head)]);
    block(mesh, &on, &poly, &|y| DEEP[0] + (DEEP[1] - DEEP[0]) * (y - foot) / (head - foot));
    let [within, thick] = PLATE;
    mesh.slab(&on, &inset(&poly, within), -SUNK - 0.001, thick - SUNK, colour(mat::HULL), mat::HULL, None);
}
/// The wedge in the mouth's corner: the hull's.
pub fn wedge(mesh: &Mesh, s: &Shape, flank: &[Round]) {
    let all = mouth(flank);
    let corner = all[all.len() - 2];
    block(mesh, &on_rear(s), &[[corner[0], CUT[0] + 0.003], [CUT[1] + 0.001, corner[1]], corner], &|_| MOUTH_DEEP);
}
