//! The Tel'tak's meshes (docs/TELTAK_PLAN.md): as big as it was measured, the same either side, every corner sound, coarser the further off it is seen.
use forms::jumper::hull::Jumper;
use forms::jumper::mesh::{STRIDE, mat};
use forms::jumper::pods::put;
use forms::teltak::bulkhead::{DOOR, DOOR_HIGH};
use forms::teltak::hatch::{PARTS, doorway};
use forms::teltak::moves::{Moves, place_of, stands_lower};
use forms::teltak::room::FLOOR;
use forms::teltak::shape::{SCALE, placed};
use forms::teltak::{make_teltak, size};

/// All its corners: its hull's, its inside's, its panes', what moves.
fn corners(j: &Jumper) -> impl Iterator<Item = &[f32]> {
    [&j.outside, &j.fore, &j.glass].into_iter().chain(j.moved.iter().map(|m| &m.data)).flat_map(|d| d.chunks_exact(STRIDE))
}
fn triangles(j: &Jumper) -> usize {
    corners(j).count() / 3
}
#[test]
fn it_is_as_big_as_measured_and_the_same_either_side() {
    let all = [0, 1, 2, 3].map(make_teltak);
    println!("sizes {:?}, triangles {:?}", all.each_ref().map(size), all.each_ref().map(triangles));
    let [long, wide, high] = size(&all[0]);
    assert!((23.0..24.0).contains(&long) && (15.0..16.3).contains(&wide) && (11.0..12.5).contains(&high), "{long} {wide} {high}");
    for (k, j) in all.iter().enumerate() {
        assert!((j.lo[0] + j.hi[0]).abs() < 1e-3, "level {k}: as wide to port as to starboard");
        assert!(corners(j).all(|c| c.iter().all(|v| v.is_finite())), "level {k}");
        let out = |c: &[f32]| c[3].hypot(c[4]).hypot(c[5]);
        assert!(corners(j).all(|c| (out(c) - 1.0).abs() < 1e-3), "level {k}: every way out one long");
        let of = |m: f64| corners(j).any(|c| f64::from(c[13]) == m);
        assert!(of(mat::STONE) && of(mat::GOLD) && of(mat::PLATES) && of(mat::SIGNS) && !j.glass.is_empty(), "level {k}: its hull, its gold, its windows");
    }
    let many = all.each_ref().map(triangles);
    assert!(many[0] < 150_000 && many.windows(2).all(|w| w[1] * 3 < w[0] * 2), "{many:?}");
}
/// Its gold covers as much of it whatever the level: nothing of an inlay is lost or laid twice as its net gets coarser.
#[test]
fn an_inlay_is_as_large_at_every_level() {
    let area = |j: &Jumper| {
        let corner = |t: &[f32], k: usize| [0, 1, 2].map(|n| f64::from(t[k * STRIDE + n]));
        let all: Vec<f32> = corners(j).flatten().copied().collect();
        all.chunks_exact(3 * STRIDE).filter(|t| [mat::GOLD, mat::PLATES].contains(&f64::from(t[13]))).fold(0.0, |s, t| {
            let [a, b, c] = [0, 1, 2].map(|k| corner(t, k));
            let (p, q) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            s + ((p[1] * q[2] - p[2] * q[1]).powi(2) + (p[2] * q[0] - p[0] * q[2]).powi(2) + (p[0] * q[1] - p[1] * q[0]).powi(2)).sqrt() / 2.0
        })
    };
    let all = [0, 1, 2, 3].map(|k| area(&make_teltak(k)));
    println!("gold, m²: {all:?}");
    assert!(all.iter().all(|a| (a / all[0] - 1.0).abs() < 0.12), "{all:?}");
}
type Box3 = [[f64; 3]; 2];
/// Its corners of one part once it is there, and the box round them.
fn there(j: &Jumper, what: Moves, [wings, hatch, door]: [f64; 3]) -> (Vec<[f64; 3]>, Box3) {
    let place = place_of(what, wings, hatch, door);
    let all: Vec<[f64; 3]> = j.moved.iter().filter(|m| m.what == what).flat_map(|m| m.data.chunks_exact(STRIDE)).map(|c| put(&place, [0, 1, 2].map(|k| f64::from(c[k])))).collect();
    assert!(!all.is_empty(), "{what:?}");
    let bounds = all.iter().fold([[f64::MAX; 3], [f64::MIN; 3]], |[lo, hi], p| [[0, 1, 2].map(|k| lo[k].min(p[k])), [0, 1, 2].map(|k| hi[k].max(p[k]))]);
    (all, bounds)
}
/// How far out of the ship its wings are, its hatch's leaves and its hold's door open: landed, its hatch's housing out and shut; all open; as it flies.
const LANDED: [f64; 3] = [0.0, 0.0, 0.0];
const OPEN: [f64; 3] = [0.0, 1.0, 1.0];
const ALOFT: [f64; 3] = [1.0, 0.0, 0.0];
/// Its hull with these parts where they then are, as triangles.
fn whole(j: &Jumper, parts: &[Moves], when: [f64; 3]) -> Vec<[f64; 3]> {
    j.outside.chunks_exact(STRIDE).map(|c| [0, 1, 2].map(|k| f64::from(c[k]))).chain(parts.iter().flat_map(|w| there(j, *w, when).0)).collect()
}
/// Whether a way from a place, along one of the ship's three, meets a triangle: by the two others.
fn meets(hull: &[[f64; 3]], p: [f64; 3], (axis, sign): (usize, f64)) -> bool {
    let [a, b] = [(axis + 1) % 3, (axis + 2) % 3];
    hull.chunks_exact(3).any(|t| {
        let q = |k: usize| [t[k][a] - p[a], t[k][b] - p[b]];
        let of = |m: [f64; 2], n: [f64; 2]| m[0] * n[1] - m[1] * n[0];
        let w = [of(q(1), q(2)), of(q(2), q(0)), of(q(0), q(1))];
        let all = w[0] + w[1] + w[2];
        (w.iter().all(|v| *v >= 0.0) || w.iter().all(|v| *v <= 0.0)) && all.abs() > 1e-12 && {
            let at = (w[0] * t[0][axis] + w[1] * t[1][axis] + w[2] * t[2][axis]) / all;
            (at - p[axis]) * sign > 0.0
        }
    })
}
/// Those of some places that nothing of a hull is before, one of these ways.
fn bare(hull: &[[f64; 3]], all: &[[f64; 3]], ways: &[(usize, f64)]) -> Vec<[f64; 3]> {
    all.iter().filter(|p| !ways.iter().all(|w| meets(hull, **p, *w))).copied().collect()
}
/// Landed, it stands on its skids, all else clear of the ground, its wings in under its hull; its panels, to starboard alone, are aft of where the hatch comes out.
#[test]
fn it_stands_on_its_skids_its_wings_in_and_its_panels_out_of_the_hatchs_way() {
    let j = make_teltak(1);
    let foot = stands_lower();
    let low = j.outside.chunks_exact(STRIDE).map(|c| f64::from(c[1])).fold(f64::INFINITY, f64::min);
    assert!(low > foot + 0.03, "its hull, {low}, is off the ground, {foot}");
    let (_, [keel, _]) = there(&j, Moves::Keel, LANDED);
    assert!(keel[1] > foot + 0.02 && there(&j, Moves::Keel, ALOFT).1[0][1] < foot - 0.5, "its keel, down as it flies, is up");
    let (_, [frame, _]) = there(&j, Moves::Frame, OPEN);
    assert!(j.moved.iter().filter(|m| matches!(m.what, Moves::Panel | Moves::Tongue)).all(|m| m.data.chunks_exact(STRIDE).all(|c| c[0] < 0.0)), "no door to port, no panel");
    for side in [1.0, -1.0] {
        let (_, [skid, _]) = there(&j, Moves::Skid(side), LANDED);
        assert!((skid[1] - foot).abs() < 0.01, "{skid:?} {foot}");
        let panels: &[Moves] = if side < 0.0 { &[Moves::Panel, Moves::Tongue] } else { &[] };
        for what in [Moves::Wing(side), Moves::WingFore(side)].iter().chain(panels).copied() {
            let (all, [lo, hi]) = there(&j, what, LANDED);
            println!("{what:?} landed {lo:.2?} {hi:.2?}");
            assert!(all.iter().all(|p| p[1] > foot + 0.05 && p[0] * side > 0.0 && p[0] * side < 7.1), "{what:?}: {lo:?} {hi:?}");
            assert!(side > 0.0 || hi[2] < frame[2] + 0.02, "{what:?}: clear of the hatch's frame, {} {}", hi[2], frame[2]);
        }
        let (out, _) = there(&j, Moves::Wing(side), ALOFT);
        assert!(out.iter().any(|p| p[1] < 0.1) && out.iter().all(|p| p[0] * side > 4.1));
    }
}
/// Its skids, as it flies, are drawn up into it: nothing of them is seen from under it, over it or beside it.
#[test]
fn its_skids_draw_up_into_it_as_it_flies() {
    let j = make_teltak(2);
    let hull = whole(&j, &[Moves::Panel, Moves::Tongue, Moves::Wing(1.0), Moves::WingFore(1.0), Moves::Wing(-1.0), Moves::WingFore(-1.0), Moves::Keel], ALOFT);
    for side in [1.0, -1.0] {
        let (all, bounds) = there(&j, Moves::Skid(side), ALOFT);
        let seen = bare(&hull, &all, &[(0, side), (1, 1.0), (1, -1.0), (2, -1.0)]);
        println!("its skid drawn up {bounds:.2?}: {} of {} seen, {:.2?}", seen.len(), all.len(), &seen[..seen.len().min(6)]);
        assert!(seen.is_empty());
    }
}
/// Its rooms are within its hull: no corner of a floor, a wall or a pod is out of it, over or under; but by the hatch's passage.
#[test]
fn its_rooms_are_within_its_hull() {
    let j = make_teltak(2);
    let mut hull = whole(&j, &[Moves::Panel, Moves::Tongue, Moves::Keel], ALOFT);
    hull.extend(j.glass.chunks_exact(STRIDE).map(|c| [0, 1, 2].map(|k| f64::from(c[k]))));
    // (On its very middle, a hair to port: its two halves meet there.)
    let all: Vec<[f64; 3]> = j
        .fore
        .chunks_exact(STRIDE)
        .map(|c| [0, 1, 2].map(|k| f64::from(c[k])))
        .filter(|p| p[0] > -1.955 || (p[2] - 3.1).abs() > 1.4)
        .map(|[x, y, z]| [if x.abs() < 1e-3 { 2e-3 } else { x }, y, z])
        .collect();
    let out = bare(&hull, &all, &[(1, 1.0), (1, -1.0)]);
    let [lo, hi] = out.iter().fold([[f64::MAX; 3], [f64::MIN; 3]], |[lo, hi], p| [[0, 1, 2].map(|k| lo[k].min(p[k])), [0, 1, 2].map(|k| hi[k].max(p[k]))]);
    assert!(out.is_empty(), "{} of {}, {lo:.2?} {hi:.2?}, {:.2?}", out.len(), all.len(), out.iter().step_by(1 + out.len() / 12).collect::<Vec<_>>());
}
/// Slid in, no place of a wing can be seen from beside it, over it, under it or behind it: the hull is all round it. On its way, its fore half goes into its aft one.
#[test]
fn its_wings_slide_up_into_its_hull() {
    let j = make_teltak(2);
    let hull = whole(&j, &[Moves::Panel, Moves::Tongue, Moves::Skid(1.0), Moves::Skid(-1.0), Moves::Keel], LANDED);
    for (what, side) in [1.0, -1.0].into_iter().flat_map(|s| [(Moves::Wing(s), s), (Moves::WingFore(s), s)]) {
        let (all, bounds) = there(&j, what, LANDED);
        let seen = bare(&hull, &all, &[(0, side), (1, 1.0), (1, -1.0), (2, -1.0)]);
        println!("{what:?} in {bounds:.2?}: {} of {} seen, {:.2?}", seen.len(), all.len(), &seen[..seen.len().min(6)]);
        assert!(seen.is_empty(), "{what:?}");
    }
    // (Its length with its fore half in it, against both out.)
    let long = |wings: f64| {
        let [a, b] = [Moves::Wing(1.0), Moves::WingFore(1.0)].map(|w| there(&j, w, [wings, 0.0, 0.0]).1);
        a[1][2].max(b[1][2]) - a[0][2].min(b[0][2])
    };
    assert!(long(0.0) < 0.7 * long(1.0), "{} {}", long(0.0), long(1.0));
}
/// On their way in, no place of its wings comes out through its skin: over the line they go in under, all of them is within it, but for a few centimetres.
#[test]
fn its_wings_go_in_through_nothing() {
    let j = make_teltak(1);
    let hull = whole(&j, &[Moves::Panel, Moves::Tongue], ALOFT);
    // (How high that line is: along the brow's foot, then along the lip.)
    let rim = |z: f64| -1.62 - 0.21 * ((z + 2.1) / 3.67).clamp(0.0, 1.0);
    let mut worst = Vec::new();
    for k in 1..=14 {
        let wings = 1.0 - 0.46 * f64::from(k) / 14.0;
        for what in [Moves::Wing(1.0), Moves::WingFore(1.0)] {
            let over: Vec<[f64; 3]> = there(&j, what, [wings, 0.0, 0.0]).0.into_iter().filter(|p| p[1] / SCALE - 3.3 > rim(p[2] / SCALE - 1.15) + 0.05).collect();
            // (Each a little further in than it is.)
            let near = |by: f64| over.iter().map(|p| [p[0] - by, p[1], p[2]]).collect::<Vec<_>>();
            let out = bare(&hull, &near(0.09), &[(0, 1.0)]);
            println!("{what:?} at {wings:.2}: {} over the line, {} by 5 cm out, {} by 9: {:.2?}", over.len(), bare(&hull, &near(0.05), &[(0, 1.0)]).len(), out.len(), out.first());
            worst.extend(out);
        }
    }
    assert!(worst.is_empty(), "{} places out", worst.len());
}
/// Whether a place, along the ship and up, is in a way through, all but a finger's breadth round its edge.
fn in_way(ring: &[[f64; 2]; 6], p: [f64; 3]) -> bool {
    let ring = ring.map(|[z, y]| [placed([0.0, y, z])[2], placed([0.0, y, z])[1]]);
    (0..6).all(|k| {
        let (a, b) = (ring[k], ring[(k + 1) % 6]);
        let off = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[2] - a[0]);
        off / (b[0] - a[0]).hypot(b[1] - a[1]) > 0.025
    })
}
/// Its hatch's housing, in, is within its hull; out, it is as big as it was, a hand off the ground, its floor the rooms' own; a grown one goes in upright. Its leaves part first at the top
/// and the bottom; at the end all of them are in its walls, and through it one sees into the pod room.
#[test]
fn its_hatch_slides_out_whole_and_opens() {
    let j = make_teltak(1);
    let foot = stands_lower();
    let floor = placed([0.0, FLOOR, 0.0])[1];
    let parts = || std::iter::once(Moves::Frame).chain((0..PARTS).map(Moves::Leaf));
    for what in parts() {
        let ([lo, hi], [low, high]) = (there(&j, what, ALOFT).1, there(&j, what, LANDED).1);
        assert!(lo[0] > placed([-2.28, 0.0, 0.0])[0], "{what:?}: within its hull, {lo:?} {hi:?}");
        assert!(
            (0..3).all(|k| ((hi[k] - lo[k]) - (high[k] - low[k])).abs() < 1e-6) && (low[1] - lo[1]).abs() < 1e-6 && lo[0] - low[0] > 0.8,
            "{what:?}: as big out as in, straight out: {low:?} {high:?}"
        );
    }
    let (_, [lo, hi]) = there(&j, Moves::Frame, OPEN);
    println!("its housing out {lo:.2?} {hi:.2?}, the ground {foot:.2}, its floor {floor:.2}");
    assert!((0.1..0.35).contains(&(lo[1] - foot)) && lo[0] < -3.7 && floor - foot < 0.35, "{lo:?} {hi:?}");
    let deck = |d: &[f32]| {
        d.chunks_exact(STRIDE).filter(|c| f64::from(c[13]) == mat::DECKED && c[0] < -2.0).map(|c| f64::from(c[1])).fold([f64::MAX, f64::MIN], |[a, b], y| [a.min(y), b.max(y)])
    };
    for d in j.moved.iter().filter(|m| m.what == Moves::Frame).map(|m| &m.data).chain([&j.fore]) {
        assert!(deck(d).iter().all(|y| (y - floor).abs() < 0.012), "one floor, no step: {:?}, {floor}", deck(d));
    }
    let top = parts().skip(1).map(|w| there(&j, w, LANDED).1[1][1]).fold(f64::MIN, f64::max);
    assert!(top - floor > 1.95, "a grown one's height: {}", top - floor);
    // (Those of the bottom gone first, the sides as they were; then all of them, each corner with the housing's own walls to both its sides.)
    let ring = doorway();
    let housing = there(&j, Moves::Frame, OPEN).0;
    for k in 0..PARTS {
        let (all, _) = there(&j, Moves::Leaf(k), [0.0, 0.49, 0.0]);
        assert!(k < 6 || !all.iter().any(|p| in_way(&ring, *p)), "leaf {k}: gone aside");
        assert!(!(2..6).contains(&k) || all == there(&j, Moves::Leaf(k), LANDED).0, "leaf {k}: still there");
        let (all, bounds) = there(&j, Moves::Leaf(k), OPEN);
        let left: Vec<_> = all.iter().filter(|p| in_way(&ring, **p)).collect();
        assert!(left.is_empty(), "leaf {k}: out of the way, {bounds:.3?} {left:.3?}");
        let out = bare(&housing, &all, &[(2, 1.0), (2, -1.0)]);
        assert!(out.is_empty(), "leaf {k}: in its housing's wall, {} of {}: {:.3?}, of {bounds:.3?}", out.len(), all.len(), out.first());
    }
    // (Nothing left across the middle of its hole, from outside to the room.)
    let [_, y, z] = placed([0.0, -0.6, 1.2]);
    let across = |t: &[f32]| {
        let p = |k: usize| [f64::from(t[k * STRIDE + 1]) - y, f64::from(t[k * STRIDE + 2]) - z];
        let side = |a: [f64; 2], b: [f64; 2]| a[0] * b[1] - a[1] * b[0];
        let s = [side(p(0), p(1)), side(p(1), p(2)), side(p(2), p(0))];
        (s.iter().all(|v| *v > 0.0) || s.iter().all(|v| *v < 0.0)) && f64::from(t[0]) < -0.9
    };
    assert!(![&j.outside, &j.fore].iter().any(|d| d.chunks_exact(3 * STRIDE).any(across)), "a hole through its bay and its wall");
}
/// Its hold's door, shut, fills its doorway; open, its leaves are out of it.
#[test]
fn its_holds_door_opens() {
    let j = make_teltak(1);
    let (lo, hi) = (placed([DOOR[0], FLOOR, 0.0]), placed([DOOR[1], DOOR_HIGH, 0.0]));
    let shut = [0, 1, 2].map(|k| there(&j, Moves::Door(k), LANDED).1);
    let [least, most] = shut.iter().fold([[f64::MAX; 2], [f64::MIN; 2]], |[a, b], [l, h]| [[0, 1].map(|k| a[k].min(l[k])), [0, 1].map(|k| b[k].max(h[k]))]);
    assert!((0..2).all(|k| (least[k] - lo[k]).abs() < 0.02 && (most[k] - hi[k]).abs() < 0.02), "{least:?} {most:?}");
    let open = [0, 1, 2].map(|k| there(&j, Moves::Door(k), OPEN).1);
    assert!(open[0][0][1] > hi[1] - 0.05 && open[1][0][0] > hi[0] - 0.05 && open[2][1][0] < lo[0] + 0.05, "{open:?}");
}
