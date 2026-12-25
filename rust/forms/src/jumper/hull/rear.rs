//! The rear: in the ramp's plane the rim round it, the ramp's face set in it, the doorway cut in that, the hinge
//! and the slot under it, the shapes cut beside it; either side the mouths of the pods' bays, open as on the show; under it the sides' and the tray's own ends, in its plane too; past it the tail. The rim's
//! edge is the sides' own: their channels run out at it, open. The ramp is a mesh of its own (`ramp`), shut.
use super::super::laid::{Light, Worn, every};
use super::super::mesh::{Corner, How, Mesh, WALL, colour, mat, mul, unit, with_holes};
use super::super::pods::{MOUTH_DEEP, mouth};
use super::super::ramp::{REAR_SUNK, SLOT_UNDER, door, doorway, hinge, ramp, rear_surface};
use super::super::relief::{Surface, inset, least, most, plain};
use super::super::shape::{Round, SKIRT, TRAY};
use super::super::{P2, V3};
use super::daylight::{Daylight, Screen};
use super::drawn::{HINGE_POSTS, REAR_CUTS};
use super::measures::{Hull, ROOF_FROM, TailZone, WING, shell_deep};
use base::sums::length;

/// The same as the face's, on its rear and its rim.
pub const REAR_CELL: f64 = 0.16;
const REAR_RIM: f64 = 0.2;
const REAR_CUT_DEEP: f64 = 0.05;
/// How far behind the rear's plane a dark sheet closes it: past its cuts, before the cabin's wall.
const BEHIND: f64 = 0.13;
/// Over the door a band standing out of the set-back rear round the door's head, from so far to so far off the door's edge, from so far under
/// where its corners are cut; over it, in the middle, a flat hexagon (its half width, the half width of its top and foot, its half height, how far
/// over the band). Both stand out so far.
const LINTEL: [f64; 3] = [0.03, 0.11, 0.12];
const HEXAGON: [f64; 4] = [0.17, 0.11, 0.06, 0.06];
const RAISED: f64 = 0.02;
/// Today's `LINTEL_PLATE` and `HEXAGON_PLATE`.
pub fn lintel() -> (Vec<P2>, Vec<P2>) {
    let door = door();
    let (inner, outer) = (inset(&door, -LINTEL[0]), inset(&door, -LINTEL[1]));
    let end = door[2][1] - LINTEL[2];
    // (The door's head, from its port side's top over to its starboard side's: its outline's corners after its foot's two.)
    let mut band = vec![[outer[2][0], end]];
    band.extend(&outer[2..]);
    band.extend([[outer[9][0], end], [inner[9][0], end]]);
    band.extend(inner[2..].iter().rev());
    band.push([inner[2][0], end]);
    let top = most(outer.iter().map(|p| p[1]));
    let [half, flat, high, over] = HEXAGON;
    let v = top + over + high;
    (band, vec![[-half, v], [-flat, v - high], [flat, v - high], [half, v], [flat, v + high], [-flat, v + high]])
}

/// The tail: the roof's and the side plates' own ends, between what they lie at and their inside; that inside, straight back along the hull from
/// the ramp's plane, dark as the brow's. Gives the walls that hide the day's light from the rear.
fn tail<'a>(solid: &Mesh, hull: &'a Hull, flank: &[Round]) -> Vec<Screen<'a>> {
    let (e, col) = (hull.e, colour(mat::HULL));
    let mut screens = Vec::new();
    let lean = unit([0.0, -WING[2], -1.0]);
    for (zone, lo, hi) in [(TailZone::Roof, ROOF_FROM, f64::INFINITY), (TailZone::Wing, WING[0], WING[1])] {
        let run: Vec<Round> = flank.iter().filter(|c| c.s > lo - 1e-3 && c.s < hi + 1e-3).copied().collect();
        let end = move |y: f64| hull.tail_end(y, zone);
        for side in [1.0, -1.0] {
            let place = |c: &Round, h: f64| [side * (c.p[0] + c.n[0] * h), c.p[1] + c.n[1] * h];
            for w in run.windows(2) {
                let (a, b) = (&w[0], &w[1]);
                let level = hull.level_at([end((a.p[1] + b.p[1]) / 2.0) + 0.01 - e.rear, (a.s + b.s) / 2.0]);
                let far = |c: &Round, h: f64| -> V3 {
                    let [x, y] = place(c, h);
                    [x, y, end(y)]
                };
                let faces = if zone == TailZone::Roof { [0.0, 0.0, -1.0] } else { lean };
                solid.flat(&[far(a, level), far(b, level), far(b, -shell_deep(b.s)), far(a, -shell_deep(a.s))], faces, mul(col, 1.03), mat::HULL);
                let inside = |c: &Round, t: f64| {
                    let [x, y] = place(c, -shell_deep(c.s));
                    Corner { p: [x, y, if t > 0.0 { end(y) } else { e.rear_at(y) }], n: [-side * c.n[0], -c.n[1], 0.0], l: Some([0.0, t]), lit: None }
                };
                let how = How { facing: None, size: Some([1.0, 1.0]), edges: Some(WALL) };
                solid.poly(&[inside(a, 0.0), inside(b, 0.0), inside(b, 1.0), inside(a, 1.0)], mul(col, 0.55), mat::HULL, how);
            }
            let line = (0..run.len()).filter(|k| k % 3 == 0 || *k == run.len() - 1).map(|k| place(&run[k], -shell_deep(run[k].s))).collect();
            screens.push(Screen { line, end: Box::new(end) });
        }
    }
    screens
}

/// How much of the day's light reaches a place on the rear, under the tail (across, up it): `screens`, the tail's walls.
fn day_on<'a>(hull: &'a Hull, screens: Vec<Screen<'a>>) -> Daylight<'a> {
    let (e, up) = (hull.e, unit([0.0, hull.s.tall, -hull.s.rear_run]));
    Daylight::new(e.rear_out, move |x, v| [x, up[1] * v], move |y| e.rear_at(y), screens)
}
/// The same for what closes a pod's bay there, made with the pod.
pub fn rear_day<'a>(hull: &'a Hull, flank: &[Round]) -> Daylight<'a> {
    day_on(hull, tail(&Mesh::new(0), hull, flank))
}
/// The rim's inner edge up the port side, across and up, from the hull's foot to where the roof begins (`rear`'s own, by the pods' bays).
pub fn rim_inside(flank: &[Round], up: f64) -> Vec<P2> {
    let port: Vec<P2> = flank.iter().map(|c| [c.p[0], c.p[1] / up]).collect();
    let ring: Vec<P2> = port.iter().copied().chain(port.iter().rev().filter(|p| p[0] > 1e-9).map(|&[x, v]| [-x, v])).collect();
    let edge = inset(&plain(&ring), REAR_RIM);
    let mut out: Vec<P2> = Vec::new();
    for p in edge.iter().filter(|p| p[0] > 1.0).map(|&[x, v]| [x, v * up]) {
        if out.last().is_none_or(|last| p[1] > last[1] + 1e-6) {
            out.push(p);
        }
    }
    out
}

/// The rear. `ring`: the hull's section all round; `flank`: its port side, from its foot up; `door`: the ramp's mesh.
pub fn rear(solid: &Mesh, door_mesh: &Mesh, hull: &Hull, ring: &[P2], flank: &[Round]) {
    let (s, e) = (&hull.s, hull.e);
    let up = unit([0.0, s.tall, -s.rear_run]);
    let surf = rear_surface(s);
    let col = colour(mat::HULL);
    let screens = tail(solid, hull, flank);
    let day = day_on(hull, screens);
    let light = |x: f64, v: f64| day.lit(x, v);
    let flat = |[x, y]: P2| [x, y / up[1]];
    // (The rim's inner edge, its foot open to the slot the ramp's root turns in.)
    let [wide, from] = SLOT_UNDER;
    let edge = inset(&ring.iter().map(|p| flat(*p)).collect::<Vec<P2>>(), REAR_RIM);
    let foot = least(edge.iter().map(|p| p[1]));
    let mut inner = vec![[wide, from], [wide, foot]];
    inner.extend(edge.iter().filter(|p| p[1] > foot + 1e-6 || p[0].abs() > wide));
    inner.extend([[-wide, foot], [-wide, from]]);
    let inner = plain(&inner);
    // (From the tray's foot up its port side to the middle of the roof, and down the other.)
    let mut port = vec![[TRAY.half, -TRAY.deep], [TRAY.top, -SKIRT], flank[0].p];
    port.extend(hull.side_edge(flank, false, -SKIRT, s.tall));
    let port: Vec<P2> = port.into_iter().map(flat).collect();
    let mut all = port.clone();
    all.extend(port.iter().rev().map(|&[x, v]| [-x, v]).filter(|p| p[0] < -1e-9));
    // (The pods' bays open at it either side: the rim in two, over them and under them.)
    let mouth = mouth(flank);
    let (foot, head) = (mouth[0][1] / up[1], mouth[mouth.len() - 1][1] / up[1]);
    let ([out_port, _, out_star], [in_port, _, in_star]) = (parted(&all, foot), parted(&inner, foot));
    let ([_, out_over, _], [_, in_over, _]) = (parted(&all, head), parted(&inner, head));
    let back = |line: &[P2]| line.iter().rev().copied().collect::<Vec<P2>>();
    for rim in [[out_star, out_port, back(&in_port), back(&in_star)].concat(), [out_over, back(&in_over)].concat()] {
        solid.shaded(&surf, &plain(&rim), 0.0, col, mat::HULL, &light, REAR_CELL);
    }
    let rim = [&in_port[..], &in_over, &in_star].concat();
    let kept = |i: usize| {
        let v = (rim[i][1] + rim[(i + 1) % rim.len()][1]) / 2.0;
        v < foot || v > head
    };
    solid.worn(&surf, &rim, 0.0, col, Worn { light: Some(&light), hole: true, keep: Some(&kept), ..Worn::default() });
    // (Set back it lies a little higher: straight along the ship, the mouths are as high there. The step down to it ends level with their foot.)
    let higher = -REAR_SUNK * e.rear_out[1];
    let level_foot = foot - higher / up[1];
    let ([low_port, _, _], [_, _, low_star]) = (parted(&inner, level_foot), parted(&inner, level_foot));
    let step = [&low_port[..], &in_over, &low_star].concat();
    let kept_step = |i: usize| {
        let v = (step[i][1] + step[(i + 1) % step.len()][1]) / 2.0;
        v < level_foot || v > head
    };
    solid.wall(&surf, &step, [-REAR_SUNK, 0.0], mul(col, 0.8), mat::HULL, true, &kept_step);
    if let (Some(&[x, v]), Some(&[a, b])) = (low_port.last(), in_port.last()) {
        for side in [1.0, -1.0] {
            let corners = [surf.at(side * x, v, 0.0), surf.at(side * x, v, -REAR_SUNK), surf.at(side * a, b, 0.0)];
            solid.flat(&corners, [-side, 0.0, 0.0], mul(col, 0.8), mat::HULL);
        }
    }
    // (And over the mouths the step ends short of their head, where it leans: a triangle there too.)
    let ([_, over_head, _], [_, over_sunk, _]) = (parted(&inner, head), parted(&inner, head - higher / up[1]));
    let ([a, b], [c, d]) = (over_head[0], over_sunk[0]);
    for side in [1.0, -1.0] {
        solid.flat(&[surf.at(side * a, b, 0.0), surf.at(side * a, b, -REAR_SUNK), surf.at(side * c, d, -REAR_SUNK)], [-side, 0.0, 0.0], mul(col, 0.8), mat::HULL);
    }
    for line in [&low_port[1..], &in_over, &low_star[..low_star.len() - 1]] {
        solid.groove(&surf, line, 0.03, -REAR_SUNK, Some(&light));
    }
    // (What is within the rim, but the mouths, so far behind the rear.)
    let within = |deep: f64| {
        let sunk = mouth.iter().map(|[x, y]| [*x, (y + deep * e.rear_out[1]) / up[1]]).collect::<Vec<P2>>();
        let ([port, _, star], [_, over, _]) = (parted(&inner, sunk[0][1]), parted(&inner, sunk[sunk.len() - 1][1]));
        let notch = &sunk[1..sunk.len() - 1];
        let other = back(notch).iter().map(|[x, v]| [-x, *v]).collect::<Vec<P2>>();
        plain(&[&port[..], notch, &over, &other, &star].concat())
    };
    set_back(solid, &surf, &within(REAR_SUNK), &light);
    // (Behind it a dark sheet: the night's sky came through between its pieces, a pixel here and there.)
    let sheet = with_holes(&within(BEHIND), &[doorway(super::super::ramp::FOOT)]);
    solid.laid(&surf, &sheet, -BEHIND, colour(mat::GAP), mat::GAP, false, None);
    jambs(solid, hull, &mouth, [in_over[0][0], in_port[in_port.len() - 1][0]]);
    ramp(door_mesh, s, &light);
    // The slot its root turns in, dark, under the doorway's foot; its hinge along that, a post at each end.
    let low = door()[0][1];
    solid.laid(&surf, &[[-wide, from], [wide, from], [wide, low], [-wide, low]], -REAR_SUNK + 0.002, colour(mat::GAP), mat::GAP, false, None);
    let [high, far] = hinge();
    solid.rod([-wide - 0.01, high, far], [wide + 0.01, high, far], 0.014, mul(col, 1.15), mat::DECK);
    for post in HINGE_POSTS {
        solid.slab(&surf, post, 0.0, 0.05, mul(col, 0.9), mat::HULL, None);
    }
}
/// A line that goes up and comes down again, over and under so high: what of it is under that on its way up, over it, under it on its way down.
fn parted(line: &[P2], v: f64) -> [Vec<P2>; 3] {
    let mut out: [Vec<P2>; 3] = Default::default();
    let mut on = 0;
    for (i, &p) in line.iter().enumerate() {
        let above = p[1] > v;
        if above != (on == 1) {
            if let Some(q) = i.checked_sub(1).map(|k| line[k]) {
                let cut = [q[0] + ((p[0] - q[0]) * (v - q[1])) / (p[1] - q[1]), v];
                out[on].push(cut);
                out[(on + 1).min(2)].push(cut);
            }
            on = (on + 1).min(2);
        }
        out[on].push(p);
    }
    // (A corner just at that height, once.)
    out.map(|mut part| {
        part.dedup_by(|a, b| length([a[0] - b[0], a[1] - b[1]]) < 1e-6);
        part
    })
}
/// The edges of the pods' bays' mouths, straight along the ship from the rim, or by the door from what is set back. `inner`: how far across the
/// rim's inner edge is at their head and at their foot. (Their sill dark, though it looks up: with the pod in it is the foot of the seam round it.)
fn jambs(solid: &Mesh, hull: &Hull, mouth: &[P2], inner: P2) {
    let col = colour(mat::HULL);
    let sunk = REAR_SUNK / -hull.e.rear_out[2];
    for side in [1.0, -1.0] {
        let wall = |a: P2, b: P2, from: f64, n: V3, k: f64| {
            let at = |[x, y]: P2, by: f64| [side * x, y, hull.e.rear_at(y) + by];
            let (paint, kind) = if n[1] > 0.9 { (colour(mat::GAP), mat::GAP) } else { (mul(col, k), mat::HULL) };
            solid.flat(&[at(a, from), at(b, from), at(b, MOUTH_DEEP), at(a, MOUTH_DEEP)], n, paint, kind);
        };
        let (last, up, down) = (mouth.len() - 1, [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]);
        for (edge, x, n, k) in [([mouth[0], mouth[1]], inner[1], up, 1.0), ([mouth[last], mouth[last - 1]], inner[0], down, 0.6)] {
            let step = [x, edge[0][1]];
            wall(edge[0], step, 0.0, n, k);
            wall(step, edge[1], sunk, n, k);
        }
        for w in mouth[1..last].windows(2) {
            let l = length([w[1][0] - w[0][0], w[1][1] - w[0][1]]);
            wall(w[0], w[1], sunk, [(side * (w[1][1] - w[0][1])) / l, -(w[1][0] - w[0][0]) / l, 0.0], 0.8);
        }
    }
}
/// The rear, set back, the doorway cut in it, a dark line where the door's edge comes; the shapes cut beside the door; the band and the hexagon
/// over it.
fn set_back(solid: &Mesh, surf: &Surface, inner: &[P2], light: Light) {
    let col = colour(mat::HULL);
    let cuts: Vec<Vec<P2>> = REAR_CUTS.iter().map(|c| c.to_vec()).collect();
    let holes = [vec![doorway(super::super::ramp::FOOT)], cuts.clone()].concat();
    solid.shaded(surf, &with_holes(inner, &holes), -REAR_SUNK, mul(col, 0.97), mat::HULL, light, REAR_CELL);
    for cut in &cuts {
        solid.worn(surf, cut, -REAR_SUNK, mul(col, 0.97), Worn { light: Some(light), hole: true, ..Worn::default() });
        solid.wall(surf, cut, [-REAR_SUNK - REAR_CUT_DEEP, -REAR_SUNK], mul(col, 0.75), mat::HULL, true, &every);
        solid.shaded(surf, cut, -REAR_SUNK - REAR_CUT_DEEP, mul(col, 0.85), mat::ROUGH, light, REAR_CELL);
    }
    let door = door();
    solid.groove(surf, &[&door[1..], &door[..1]].concat(), 0.025, -REAR_SUNK, Some(light));
    let (band, hexagon) = lintel();
    for plate in [band, hexagon] {
        solid.slab(surf, &plate, -REAR_SUNK, -REAR_SUNK + RAISED, mul(col, 0.97), mat::HULL, Some(light));
    }
}
