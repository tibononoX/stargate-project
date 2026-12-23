//! The nose (today's `ships/jumper.ts` `face`): the face set back from the nose's plane out to the hull's edge, the windshield and its frame, the
//! pocket under it and its slot, the one over it, the line round the face; the brow over it; the cheeks either side, standing forward of it along
//! the hull. Its edge is the sides' own all the way up: their channels run out at it, open.
use super::super::laid::{Light, Worn, every};
use super::super::mesh::{Corner, How, Mesh, WALL, add, colour, cross, dot, mat, mul, sub, unit, with_holes};
use super::super::relief::Surface;
use super::super::shape::Round;
use super::super::windshield::{frame, smooth, windshield};
use super::super::{P2, V3};
use super::daylight::{Daylight, Screen};
use super::drawn::{CHEEK_EDGE, OVER, POCKET};
use super::measures::{CHEEK_TIP, FORWARD, Hull, NoseZone, POCKET_DEEP, SLOT, SUNK, TIP, face_surface, headlight, shell_deep};
use super::plates::SHOULDER;

/// How far apart the day's light on the face and its pockets is worked out, m.
const FACE_CELL: f64 = 0.13;
/// How thick the cheeks are at their top, from the hull's surface in.
const CHEEK_RIM: f64 = 0.115;
/// Which of a cheek's edges (each by its first corner, its tip's the first) are its lower panel, its notch and its upper panel: green (a patina).
fn panel(i: usize) -> Option<V3> {
    match i {
        6 | 7 => Some([0.25, 0.28, 0.23]),
        9 => Some([0.2, 0.25, 0.21]),
        11 => Some([0.22, 0.29, 0.25]),
        _ => None,
    }
}
const OVER_DEEP: f64 = 0.05;
/// Where a seam crosses the brow's front, a plate's edge running out at it (so far round, m).
const BROW_SEAM: f64 = 4.405;
/// The line round the face, from the port cheek's lower ledge up and over, under the brow, to the middle (the starboard half the same).
fn edge_line() -> Vec<P2> {
    let line = smooth(
        &[
            [1.498, 1.131],
            [1.48, 1.3],
            [1.465, 1.5],
            [1.467, 1.7],
            [1.472, 1.95],
            [1.47, 2.2],
            [1.45, 2.5],
            [1.395, 2.84],
            [1.285, 3.25],
            [1.07, 3.665],
            [0.86, 4.02],
            [0.6, 4.26],
            [0.3, 4.42],
            [0.0, 4.47],
            [-0.3, 4.42],
        ],
        3,
    );
    line[..line.len() - 3].to_vec()
}
fn mirror(pts: &[P2]) -> Vec<P2> {
    pts.iter().map(|&[x, v]| [-x, v]).collect()
}
fn turn(pts: &[P2]) -> Vec<P2> {
    pts.iter().rev().copied().collect()
}

/// What the nose's parts are all made on: the face's plane and the same forward along the hull; a place of the section on the face; the brow's
/// inside, from its end to the middle (where on the face, the way out of the hull there); a cheek's inner edge on the face.
struct Nose<'a> {
    hull: &'a Hull,
    flank: &'a [Round],
    surf: Surface<'static>,
    along: Surface<'static>,
    up: V3,
    out: V3,
    inside: Vec<(P2, P2)>,
    inner: Vec<P2>,
}
impl Nose<'_> {
    fn flat(&self, [x, y]: P2) -> P2 {
        [x, (y - self.hull.s.lip + SUNK * self.out[1]) / self.up[1]]
    }
    fn edge(&self, lo: f64, hi: f64) -> Vec<P2> {
        self.hull.side_edge(self.flank, true, lo, hi)
    }
    fn lip(&self) -> Vec<P2> {
        self.inside.iter().map(|c| c.0).collect()
    }
}
fn nose<'a>(hull: &'a Hull, flank: &'a [Round]) -> Nose<'a> {
    let s = &hull.s;
    let (surf, set_back) = (face_surface(s), face_surface(s));
    let out = hull.e.face_out;
    let along = Surface::new(move |x, v, h| add(set_back.at(x, v, -SUNK), [0.0, 0.0, h]), move |_, _| out, Vec::new());
    let mut n = Nose { hull, flank, surf, along, up: unit([0.0, s.tall - s.lip, -s.nose_run]), out, inside: Vec::new(), inner: Vec::new() };
    n.inside = flank.iter().filter(|c| c.p[1] >= hull.brow_from - 1e-9).map(|c| (n.flat([c.p[0] - c.n[0] * shell_deep(c.s), c.p[1] - c.n[1] * shell_deep(c.s)]), c.n)).collect();
    // A cheek's inner edge on the face, from its tip up to its top (that square to the hull's surface, as the recess's wall beside it is).
    let tip = n.flat([0.0, TIP])[1];
    n.inner = vec![[CHEEK_TIP, tip]];
    n.inner.extend(CHEEK_EDGE);
    if let Some(high) = flank.iter().find(|c| (c.p[1] - hull.cheek_to).abs() < 1e-6) {
        n.inner.push(n.flat([high.p[0] - high.n[0] * CHEEK_RIM, high.p[1] - high.n[1] * CHEEK_RIM]));
    }
    n
}

/// The nose. `flank`: the side's corners, from its foot up.
pub fn face(solid: &Mesh, glass: &Mesh, hull: &Hull, flank: &[Round]) {
    let n = nose(hull, flank);
    let (surf, col) = (&n.surf, colour(mat::HULL));
    let lip = n.lip();
    // The face: from the middle of its foot out to the port cheek, up its inner edge, up the hull's edge to the brow, along its inside to the
    // middle; the same to starboard; the frame's opening, the pocket with its slot and the one over the windshield cut out of it.
    let mut port = vec![[0.0, n.inner[0][1]]];
    port.extend(&n.inner);
    port.extend(n.edge(hull.cheek_to, hull.brow_from).iter().map(|p| n.flat(*p)));
    port.extend(&lip);
    let mut poly = port.clone();
    poly.extend(turn(&mirror(&port)).into_iter().filter(|p| p[0] < -1e-9));
    let slot_at = POCKET.iter().position(|p| p[0] == SLOT.x && p[1] == SLOT.to).unwrap_or(0);
    let hole = [&POCKET[..=slot_at], &[[SLOT.x, SLOT.from], [-SLOT.x, SLOT.from]], &POCKET[slot_at + 1..]].concat();
    // (Darker the more of the sky the brow and the cheeks hide from it.)
    let place = |x: f64, v: f64| [x, surf.at(x, v, -SUNK)[1]];
    let kept: Vec<P2> = (0..lip.len()).filter(|k| k % 3 == 0 || *k == lip.len() - 1).map(|k| lip[k]).collect();
    let stands: Vec<Vec<P2>> = [kept, n.inner.clone()].iter().map(|line| line.iter().map(|&[x, v]| place(x, v)).collect()).collect();
    let screens = stands.iter().cloned().chain(stands.iter().map(|l| mirror(l))).map(|line| Screen { line, end: Box::new(|y| hull.nose_end(y, NoseZone::Brow)) }).collect();
    let day = Daylight::new(n.out, place, |y| hull.nose_end(y, NoseZone::Face), screens);
    let light = |x: f64, v: f64| day.lit(x, v);
    solid.shaded(surf, &with_holes(&poly, &[frame(), hole.clone(), OVER.to_vec()]), -SUNK, col, mat::HULL, &light, FACE_CELL);
    // (The edges of what is cut in it, and its foot, rubbed.)
    for cut in [&hole[..], OVER] {
        solid.worn(surf, cut, -SUNK, col, Worn { light: Some(&light), hole: true, ..Worn::default() });
    }
    solid.worn(surf, &poly, -SUNK, col, Worn { light: Some(&light), keep: Some(&|i| i == 0 || i == poly.len() - 1), ..Worn::default() });
    windshield(solid, glass, surf, SUNK);
    pockets(solid, &n, &light, slot_at);
    brow(solid, &n);
    cheeks(solid, &n, &light);
}

/// The pockets, their walls but where the slot opens under the one; the slot, its floor sloping in, dark; the headlight on its back wall.
fn pockets(solid: &Mesh, n: &Nose, light: Light, slot_at: usize) {
    let (surf, col, up, out) = (&n.surf, colour(mat::HULL), n.up, n.out);
    solid.shaded(surf, OVER, -SUNK - OVER_DEEP, mul(col, 0.97), mat::ROUGH, light, FACE_CELL);
    for (i, &[x, v]) in OVER.iter().enumerate() {
        let [x1, v1] = OVER[(i + 1) % OVER.len()];
        solid.wall(surf, OVER, [-SUNK - OVER_DEEP, -SUNK], mul(col, 0.8 * light((x + x1) / 2.0, (v + v1) / 2.0)), mat::HULL, true, &|k| k == i);
    }
    solid.shaded(surf, POCKET, -SUNK - POCKET_DEEP, mul(col, 0.97), mat::ROUGH, light, FACE_CELL);
    solid.wall(surf, POCKET, [-SUNK - POCKET_DEEP, -SUNK], mul(col, 0.8), mat::HULL, true, &|i| i != slot_at);
    let p = |x: f64, v: f64, h: f64| surf.at(x, v, h);
    let (sx, s0, s1) = (SLOT.x, SLOT.from, SLOT.to);
    let slope = unit(cross(sub(p(sx, s0, -SUNK), p(-sx, s0, -SUNK)), sub(p(-sx, s1, -SLOT.deep), p(-sx, s0, -SUNK))));
    let faces = if dot(slope, out) > 0.0 { slope } else { mul(slope, -1.0) };
    solid.flat(&[p(-sx, s0, -SUNK), p(sx, s0, -SUNK), p(sx, s1, -SLOT.deep), p(-sx, s1, -SLOT.deep)], faces, mul(col, 0.75), mat::HULL);
    solid.flat(&[p(-sx, s1, -SLOT.deep), p(sx, s1, -SLOT.deep), p(sx, s1, -SUNK - POCKET_DEEP), p(-sx, s1, -SUNK - POCKET_DEEP)], mul(up, -1.0), mul(col, 0.45), mat::HULL);
    for side in [-1.0, 1.0] {
        solid.flat(&[p(side * sx, s0, -SUNK), p(side * sx, s1, -SLOT.deep), p(side * sx, s1, -SUNK)], [-side, 0.0, 0.0], mul(col, 0.5), mat::HULL);
    }
    // (The headlight, on its back wall, facing forward.)
    let h = headlight();
    let (hx, d0, d1) = (h.half, h.deep, h.shallow);
    solid.flat(&[p(-hx, s1 - 0.004, d0), p(hx, s1 - 0.004, d0), p(hx, s1 - 0.004, d1), p(-hx, s1 - 0.004, d1)], mul(up, -1.0), colour(mat::HEAD), mat::HEAD);
}

/// The brow: its front, from one end over the top to the other, a seam across it where the roof's shoulder begins; its inside, straight back
/// along the hull to the face, dark. (Its ends are the roof's own walls, run on to its front.)
fn brow(solid: &Mesh, n: &Nose) {
    let (along, col, hull) = (&n.along, colour(mat::HULL), n.hull);
    let lid: Vec<P2> = n.edge(hull.brow_from, hull.s.tall).iter().map(|p| n.flat(*p)).collect();
    let lip = n.lip();
    let front = [lid.clone(), turn(&mirror(&lid))[1..].to_vec(), mirror(&lip), turn(&lip)[1..].to_vec()].concat();
    solid.laid(along, &front, FORWARD, mul(col, 1.03), mat::HULL, false, None);
    solid.worn(along, &front, FORWARD, mul(col, 1.03), Worn::default());
    for side in [1.0, -1.0] {
        let back = |&(at, c): &(P2, P2), h: f64| Corner { p: along.at(side * at[0], at[1], h), n: [-side * c[0], -c[1], 0.0], l: Some([0.0, h]), lit: None };
        for w in n.inside.windows(2) {
            let how = How { facing: None, size: Some([1.0, FORWARD]), edges: Some(WALL) };
            solid.poly(&[back(&w[0], 0.0), back(&w[1], 0.0), back(&w[1], FORWARD), back(&w[0], FORWARD)], mul(col, 0.55), mat::HULL, how);
        }
        let Some(seam) = n.flank.iter().find(|c| c.s > BROW_SEAM - 1e-3) else { continue };
        let across = [0.006 - SHOULDER, shell_deep(seam.s) - 0.004].map(|d| n.flat([side * (seam.p[0] - seam.n[0] * d), seam.p[1] - seam.n[1] * d]));
        solid.groove(along, &across, 0.012, FORWARD, None);
    }
}

/// The cheeks: their front, cut where the sides' channel runs out at it; their inner side, its two panels green, its top; under their tip the
/// slope back to the floor, and what is left of their inner side over that. The line round the face from each up and over.
fn cheeks(solid: &Mesh, n: &Nose, light: Light) {
    let (along, col, hull) = (&n.along, colour(mat::HULL), n.hull);
    let port: Vec<P2> = n.edge(TIP, hull.cheek_to).iter().map(|p| n.flat(*p)).collect();
    let under = n.edge(0.0, TIP);
    let line = edge_line();
    for side in [1.0, -1.0] {
        let sided = |pts: &[P2]| if side > 0.0 { pts.to_vec() } else { mirror(pts) };
        let cheek = sided(&[n.inner.clone(), turn(&port)].concat());
        solid.laid(along, &cheek, FORWARD, mul(col, 1.03), mat::HULL, false, None);
        solid.worn(along, &cheek, FORWARD, mul(col, 1.03), Worn::default());
        for i in 0..n.inner.len() {
            solid.wall(along, &cheek, [0.0, FORWARD], panel(i).unwrap_or(mul(col, 0.92)), mat::HULL, false, &|k| k == i);
        }
        let z = |y: f64| hull.nose_end(y, NoseZone::Cheek);
        let at = |y: f64, along: f64| [side * CHEEK_TIP, y, along];
        let chin = hull.chin_at();
        solid.flat(&[at(TIP, z(TIP)), at(0.0, z(0.0)), at(0.0, chin), at(TIP, chin), at(TIP, hull.nose_end(TIP, NoseZone::Face))], [-side, 0.0, 0.0], mul(col, 0.8), mat::HULL);
        let mut slope = vec![at(0.0, z(0.0))];
        slope.extend(under.iter().map(|&[x, y]| [side * x, y, z(y)]));
        slope.push(at(TIP, z(TIP)));
        solid.flat(&slope, unit([0.0, z(0.0) - z(TIP), TIP]), mul(col, 0.9), mat::HULL);
        solid.groove(&n.surf, &sided(&line), 0.016, -SUNK, Some(light));
    }
    let _ = every;
}
