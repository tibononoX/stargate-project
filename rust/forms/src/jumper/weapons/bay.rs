//! A weapon bay and its arm (today's `ships/weapons.ts` `weaponBay`, `stage`): the bay straight in from its edge to its back, dark, the less lit
//! the further in; the arm's three stages along its floor, one on another, the first fixed in the bay.
use super::{Opening, PANEL_TOP, THICK, opening, plate_aft, seam_at, steel};
use crate::jumper::mesh::{Corner, How, Mesh, colour, mat, mul};
use crate::jumper::pods::SIDE_DEEP;
pub use crate::jumper::pods::bay::Open;
use crate::jumper::pods::bay::{Strip, aft_way, back_of};
use crate::jumper::relief::{Surface, triangles};
use crate::jumper::shape::{Round, Shape};
use crate::jumper::side::side_surface;
use crate::jumper::{P2, V3};

/// Its arm: its aft edge along the ship; each stage's width along the ship and its thickness; two ribs along the last's top, so high, so wide; its
/// foot up the panel's inner face, so high (today's `ARM`).
pub const ARM_AFT: f64 = 0.712;
pub const ARM_THICK: [f64; 3] = [0.03, 0.025, 0.025];
pub const ARM_RIB: [f64; 2] = [0.012, 0.016];
pub const ARM_FOOT: f64 = 0.07;
pub fn arm_wide(o: &Opening) -> [f64; 3] {
    let wide = 0.7 * (seam_at(o.low) - plate_aft(o.low));
    [wide, wide - 0.04, wide - 0.08]
}

/// The bay's floor and head where they meet the base, across and up, as the hull's section gives them.
pub(crate) struct Edges {
    floor: f64,
    floor_out: f64,
}
pub(crate) fn edges_of(surf: &Surface, o: &Opening) -> Edges {
    let floor = surf.at(0.0, o.low, -SIDE_DEEP);
    Edges { floor: floor[1], floor_out: floor[0] }
}
/// How high the top of the arm's last stage is.
pub(crate) fn arm_top(edges: &Edges) -> f64 {
    edges.floor + ARM_THICK.iter().sum::<f64>()
}
/// A bar between two corners, its six faces.
fn bar(mesh: &Mesh, [x0, x1]: P2, [y0, y1]: P2, [z0, z1]: P2, col: V3) {
    let q = |a: V3, b: V3, c: V3, d: V3, n: V3| mesh.flat(&[a, b, c, d], n, col, mat::BELLY);
    q([x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], [0.0, -1.0, 0.0]);
    q([x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1], [0.0, 1.0, 0.0]);
    q([x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0], [0.0, 0.0, -1.0]);
    q([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [0.0, 0.0, 1.0]);
    q([x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1], [-1.0, 0.0, 0.0]);
    q([x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1], [1.0, 0.0, 0.0]);
}
/// One of the arm's stages (0 the fixed one, 1 the middle, 2 the last), shut; the last reaches the panel's inner face (`inner`: how far out that is
/// so high up), its ribs on it, its foot up the panel.
pub(crate) fn stage(mesh: &Mesh, o: &Opening, edges: &Edges, k: usize, inner: Option<&dyn Fn(f64) -> f64>) {
    let [t0, t1, _] = ARM_THICK;
    let wide = arm_wide(o);
    let middle = ARM_AFT + wide[0] / 2.0;
    let from = edges.floor + [0.0, t0, t0 + t1][k];
    let top = from + ARM_THICK[k];
    let zs = [middle - wide[k] / 2.0, middle + wide[k] / 2.0];
    let col = mul(steel(), 1.15 - 0.15 * k as f64);
    let last = inner.filter(|_| k == 2);
    let reach = last.map_or(edges.floor_out - 0.01, |inner| inner((from + top) / 2.0) + 0.003);
    bar(mesh, [o.back + 0.005 * (k + 1) as f64, reach], [from, top], zs, col);
    let Some(inner) = last else { return };
    for z in [zs[0] + 0.03, zs[1] - 0.03 - ARM_RIB[1]] {
        bar(mesh, [o.back + 0.03, reach - 0.03], [top, top + ARM_RIB[0]], [z, z + ARM_RIB[1]], mul(col, 1.1));
    }
    bar(mesh, [inner(from) - 0.035, inner(top + ARM_FOOT) + 0.003], [from, top + ARM_FOOT], zs, mul(col, 0.95));
}

/// How far out the panel's inner face is so high up, as the hull's section curves.
pub(crate) fn inner_of<'a>(surf: &'a Surface<'a>, flank: &'a [Round]) -> impl Fn(f64) -> f64 + 'a {
    move |y| {
        let at = |r: f64| {
            let p = surf.at(0.0, r, -THICK);
            [p[0], p[1]]
        };
        for w in flank.windows(2) {
            let (a, b) = (at(w[0].s), at(w[1].s));
            if (a[1] - y) * (b[1] - y) <= 0.0 && a[1] != b[1] {
                return a[0] + ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]);
            }
        }
        at(PANEL_TOP)[0]
    }
}

/// The bay, and what in it stays: straight in from its edge to its back, dark, the less lit the further in; the arm's fixed stage.
pub fn weapon_bay(mesh: &Mesh, s: &Shape, flank: &[Round]) {
    let surf = side_surface(s, flank, 1.0);
    let o = opening();
    let dark = mul(colour(mat::BELLY), 0.75);
    let at = |u: f64, r: f64, back: bool| -> V3 {
        let p = surf.at(u, r, -SIDE_DEEP);
        if back { [o.back, p[1], p[2]] } else { p }
    };
    let face = |line: [(f64, f64, bool); 4], n: V3| {
        let c = line.map(|(u, r, back)| Corner { p: at(u, r, back), n, l: None, lit: Some(if back { 0.22 } else { 0.8 }) });
        mesh.poly(&c, dark, mat::BELLY, How::facing(n));
    };
    let strips: Vec<Strip> =
        flank.windows(2).filter_map(|w| o.open_at(w[0].s, w[1].s).and_then(|open| Some(Strip { lo: w[0].s, hi: w[1].s, aft: open.aft?, fore: open.fore }))).collect();
    for (k, &Strip { lo, hi, aft, fore }) in strips.iter().enumerate() {
        face([(aft[0], lo, false), (aft[1], hi, false), (aft[1], hi, true), (aft[0], lo, true)], aft_way(at(aft[0], lo, true), at(aft[1], hi, true), 1.0));
        face([(fore[0], lo, false), (fore[1], hi, false), (fore[1], hi, true), (fore[0], lo, true)], aft_way(at(fore[0], lo, true), at(fore[1], hi, true), -1.0));
        if k == 0 {
            face([(aft[0], lo, false), (fore[0], lo, false), (fore[0], lo, true), (aft[0], lo, true)], [0.0, 1.0, 0.0]);
        }
        if k == strips.len() - 1 {
            face([(aft[1], hi, false), (fore[1], hi, false), (fore[1], hi, true), (aft[1], hi, true)], [0.0, -1.0, 0.0]);
        }
    }
    // (Its back, in one: up its aft edge and down its fore one, along the ship and up.)
    let outline = back_of(&strips, &at);
    for tri in triangles(&outline) {
        let c = tri.map(|i| Corner { p: [o.back, outline[i][1], outline[i][0]], n: [1.0, 0.0, 0.0], l: None, lit: Some(0.22) });
        mesh.poly(&c, dark, mat::BELLY, How::facing([1.0, 0.0, 0.0]));
    }
    stage(mesh, &o, &edges_of(&surf, &o), 0, None);
}
