//! The Tel'tak's meshes (docs/TELTAK_PLAN.md): as big as it was measured, the same either side, every corner sound, coarser the further off it is seen.
use forms::jumper::hull::Jumper;
use forms::jumper::mesh::{Mesh, STRIDE, mat};
use forms::jumper::pods::put;
use forms::teltak::bulkhead::{AT, DOOR, DOOR_HIGH, HALF, LEAVES};
use forms::teltak::hatch::{MIDDLE, OUT, PARTS, doorway, opening};
use forms::teltak::hood;
use forms::teltak::line::Over;
use forms::teltak::moves::{ASIDE, COME, Moves, goes, parted, place_of, stands_lower};
use forms::teltak::room::{AFT, BEHIND, DECK, FLOOR, LEDGE, LOW, SEATS, STEP, UP, WIDE, floors, section, wall};
use forms::teltak::shape::{self, SCALE, pane_in, placed, sides, told};
use forms::teltak::{laps, low, make_teltak, size};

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
    assert!((22.6..23.6).contains(&long) && (14.6..16.0).contains(&wide) && (10.8..11.8).contains(&high), "{long} {wide} {high}");
    for (k, j) in all.iter().enumerate() {
        assert!((j.lo[0] + j.hi[0]).abs() < 1e-3, "level {k}: as wide to port as to starboard");
        assert!(corners(j).all(|c| c.iter().all(|v| v.is_finite())), "level {k}");
        let odd: Vec<_> = corners(j).filter(|c| (c[3].hypot(c[4]).hypot(c[5]) - 1.0).abs() > 1e-3).map(|c| (told([0, 1, 2].map(|k| f64::from(c[k]))), c[13])).collect();
        assert!(odd.is_empty(), "level {k}: every way out one long, but {}: {:.3?}", odd.len(), &odd[..odd.len().min(8)]);
        let of = |m: f64| corners(j).any(|c| f64::from(c[13]) == m);
        assert!(of(mat::STONE) && of(mat::GOLD) && of(mat::PLATES) && of(mat::SIGNS) && !j.glass.is_empty(), "level {k}: its hull, its gold, its windows");
    }
    let many = all.each_ref().map(triangles);
    assert!(many[0] < 190_000 && many.windows(2).all(|w| w[1] * 3 < w[0] * 2), "{many:?}");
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
/// "Straight lines should be straight lines throughout the ship" (the owner, 2026-12-27): its side's two plates and the windows in them are flat, so that their edges are straight at every level;
/// the hull's long edges bend one way, or one and then the other, and no more.
#[test]
fn its_straight_edges_are_straight_and_its_long_ones_clean() {
    let less = |a: [f64; 3], b: [f64; 3]| [0, 1, 2].map(|k| a[k] - b[k]);
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let unit = |a: [f64; 3]| a.map(|v| v / dot(a, a).sqrt());
    for [plate, pane] in sides() {
        let n = unit(cross(less(pane[1], pane[0]), less(pane[2], pane[0])));
        for p in &pane {
            assert!(dot(less(*p, pane[0]), n).abs() < 0.004, "{p:?} is off its pane by {}", dot(less(*p, pane[0]), n));
        }
        // (Its frame's upper corners in the pane's plane; it may bend in under that, as the model's does.)
        for (k, p) in plate.iter().enumerate() {
            assert!(dot(less(*p, pane[0]), n).abs() < if k < 2 { 0.02 } else { 0.18 }, "{p:?} is off its pane by {}", dot(less(*p, pane[0]), n));
        }
        // (Each corner of a window by its plate's own: gone round the same way; within it, a border all round.)
        assert!(dot(cross(less(pane[1], pane[0]), less(pane[2], pane[0])), n) > 0.0, "{pane:?}");
        for k in 0..4 {
            let way = cross(n, unit(less(plate[(k + 1) % 4], plate[k])));
            assert!(pane.iter().all(|p| dot(less(*p, plate[k]), way) > 0.03), "side {k}: {:?}", pane.map(|p| dot(less(p, plate[k]), way)));
        }
    }
    type Edge = Box<dyn Fn(f64) -> [f64; 3]>;
    let edge = |of: Over, at: [Option<f64>; 2]| -> Edge { Box::new(move |t| of(at[0].unwrap_or(t), at[1].unwrap_or(t))) };
    let all: [(&str, Edge); 9] = [
        ("the shell's front", edge(shape::flank(), [Some(0.0), None])),
        ("the ridge", edge(shape::flank(), [Some(1.0), None])),
        ("the shell's foot", edge(shape::flank(), [None, Some(1.0)])),
        ("the lip", edge(shape::lip(), [None, Some(1.0)])),
        ("the brow's front", edge(laps::brow(), [None, Some(1.0)])),
        ("the brow's middle", edge(laps::brow(), [Some(0.0), None])),
        ("the wing's foot", edge(laps::wing_fore(), [None, Some(1.0)])),
        ("the wing's aft edge", edge(laps::wing_aft(), [None, Some(1.0)])),
        ("the keel", edge(low::keel(), [None, Some(1.0)])),
    ];
    for (name, at) in all {
        let p: Vec<[f64; 3]> = (0..=60).map(|k| at(f64::from(k) / 60.0)).collect();
        let bends: Vec<[f64; 3]> = p.windows(3).map(|w| cross(unit(less(w[1], w[0])), unit(less(w[2], w[1])))).collect();
        // (The way it mostly bends, whichever sense; then how much it turns before it turns back, degrees.)
        let n = unit(bends.iter().fold([0.0; 3], |s, b| [0, 1, 2].map(|k| if dot(s, *b) < 0.0 { s[k] - b[k] } else { s[k] + b[k] })));
        let mut turns = vec![0.0_f64];
        for b in bends.iter().map(|b| dot(*b, n).asin().to_degrees()) {
            let last = turns.len() - 1;
            if b * turns[last] < 0.0 { turns.push(b) } else { turns[last] += b }
        }
        // (The shell's front and the brow's are each an S on the model too.)
        let least = if name.ends_with("'s front") { 8.0 } else { 3.0 };
        let turns: Vec<f64> = turns.into_iter().filter(|t| t.abs() > least).collect();
        println!("{name}: {turns:.0?}");
        assert!(turns.len() < 3, "{name} bends to and fro: {turns:?}");
    }
}
/// The panels its landing gear slides aft, either side: its upper panels, its lower ones.
const PANELS: [Moves; 4] = [Moves::Panel(1.0), Moves::Panel(-1.0), Moves::Tongue(1.0), Moves::Tongue(-1.0)];
type Box3 = [[f64; 3]; 2];
/// Its corners of one part once it is there, and the box round them.
fn there(j: &Jumper, what: Moves, ways: [f64; 5]) -> (Vec<[f64; 3]>, Box3) {
    let place = place_of(what, ways);
    let all: Vec<[f64; 3]> = j.moved.iter().filter(|m| m.what == what).flat_map(|m| m.data.chunks_exact(STRIDE)).map(|c| put(&place, [0, 1, 2].map(|k| f64::from(c[k])))).collect();
    assert!(!all.is_empty(), "{what:?}");
    let bounds = all.iter().fold([[f64::MAX; 3], [f64::MIN; 3]], |[lo, hi], p| [[0, 1, 2].map(|k| lo[k].min(p[k])), [0, 1, 2].map(|k| hi[k].max(p[k]))]);
    (all, bounds)
}
/// How far out of the ship its wings are, its landing gear, its hatch and its hold's door open: all of it in, as it hovers; landed, on its gear, its bays open; its hatch's housing out too, its leaves
/// shut yet; all open; as it flies.
const SHUT: [f64; 5] = [0.0; 5];
const LANDED: [f64; 5] = [0.0, 1.0, 0.0, 0.0, 0.0];
const COMING: [f64; 5] = [0.0, 1.0, COME, 0.0, 0.0];
const OPEN: [f64; 5] = [0.0, 1.0, 1.0, 1.0, 1.0];
const ALOFT: [f64; 5] = [1.0, 0.0, 0.0, 0.0, 0.0];
/// Its hull with these parts where they then are, as triangles.
fn whole(j: &Jumper, parts: &[Moves], when: [f64; 5]) -> Vec<[f64; 3]> {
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
/// Places all over a triangle.
fn over_it(t: &[[f64; 3]]) -> impl Iterator<Item = [f64; 3]> + '_ {
    (0..=6).flat_map(|i| (0..=6 - i).map(move |j| [f64::from(i) / 6.0, f64::from(j) / 6.0])).map(|[u, v]| [0, 1, 2].map(|k| t[0][k] * (1.0 - u - v) + t[1][k] * u + t[2][k] * v))
}
/// Landed, it stands on its skids, all else clear of the ground, its wings in under its hull; its panels, either side, are aft of where the hatch comes out, both still showing there.
#[test]
fn it_stands_on_its_skids_its_wings_in_and_its_panels_out_of_the_hatchs_way() {
    let j = make_teltak(1);
    let foot = stands_lower();
    let lowest = |a: [f64; 3], b: [f64; 3]| if b[1] < a[1] { b } else { a };
    let low = j.outside.chunks_exact(STRIDE).map(|c| [0, 1, 2].map(|k| f64::from(c[k]))).fold([f64::INFINITY; 3], lowest);
    println!("its hull lies {:.3} m over what its skids stand on, at {:.2?} of the unit", low[1] - foot, told(low));
    assert!(low[1] > foot + 0.01, "its hull, {low:.3?}, is off the ground, {foot}");
    let (_, [keel, _]) = there(&j, Moves::Keel, LANDED);
    assert!(keel[1] > foot + 0.02 && there(&j, Moves::Keel, ALOFT).1[0][1] < foot - 0.5, "its keel, down as it flies, is up");
    // (Aft, some of either is seen from beside it, their fore ends within a foot or so of each other.)
    for side in [1.0, -1.0] {
        let ways = [(0, side)];
        let parts = [Moves::Panel(side), Moves::Tongue(side)];
        let seen = [0, 1].map(|k| bare(&whole(&j, &[parts[1 - k]], LANDED), &there(&j, parts[k], LANDED).0, &ways));
        let [upper, lower] = seen.map(|s| s.iter().map(|p| told(*p)[2]).fold(f64::MIN, f64::max));
        println!("aft, its panels are seen as far fore as {upper:.2}, {lower:.2}");
        assert!((-0.6..0.3).contains(&upper) && (lower - upper).abs() < 0.3, "{upper} {lower}");
    }
    // (Shut, and all its way, it is off the ground too.)
    for (what, k) in PANELS.into_iter().flat_map(|w| (0..=12).map(move |k| (w, f64::from(k) / 12.0))) {
        let (_, [lo, _]) = there(&j, what, [0.0, k, 0.0, 0.0, 0.0]);
        assert!(lo[1] > foot, "{what:?}, its gear {k} out: {lo:.3?} is off the ground, {foot}");
    }
    for side in [1.0, -1.0] {
        let (_, [skid, _]) = there(&j, Moves::Skid(side), LANDED);
        assert!((skid[1] - foot).abs() < 0.01, "{skid:?} {foot}");
        for what in [Moves::Wing(side), Moves::WingFore(side), Moves::Panel(side), Moves::Tongue(side)] {
            let (all, [lo, hi]) = there(&j, what, LANDED);
            println!("{what:?} landed {lo:.2?} {hi:.2?}");
            assert!(all.iter().all(|p| p[1] > foot + 0.05 && p[0] * side > 0.0 && p[0] * side < 7.8), "{what:?}: {lo:?} {hi:?}");
            // (By where the hatch comes out, narrower at its head: none of their faces is in its way.)
            let met: Vec<_> = all.chunks_exact(3).flat_map(over_it).filter(|p| in_way(&opening(), *p)).map(told).collect();
            assert!(met.is_empty(), "{what:?}: in the hatch's way, {:.2?}", &met[..met.len().min(4)]);
        }
        let (out, _) = there(&j, Moves::Wing(side), ALOFT);
        assert!(out.iter().any(|p| p[1] < 0.1) && out.iter().all(|p| p[0] * side > 4.5));
    }
}
/// Its skids, as it flies, are drawn up into it: nothing of them is seen from under it, over it or beside it.
#[test]
fn its_skids_draw_up_into_it_as_it_flies() {
    let j = make_teltak(2);
    let of = [&PANELS[..], &[Moves::Wing(1.0), Moves::WingFore(1.0), Moves::Wing(-1.0), Moves::WingFore(-1.0), Moves::Keel]].concat();
    // (Its wings out, or in.)
    for (hull, when, side) in [ALOFT, SHUT].into_iter().flat_map(|when| [1.0, -1.0].map(|side| (whole(&j, &of, when), when, side))) {
        let (all, bounds) = there(&j, Moves::Skid(side), when);
        let seen = bare(&hull, &all, &[(0, side), (1, 1.0), (1, -1.0), (2, -1.0)]);
        println!("its skid drawn up {bounds:.2?}: {} of {} seen, {:.2?}", seen.len(), all.len(), &seen[..seen.len().min(6)]);
        assert!(seen.is_empty());
    }
}
/// Its rooms are within its hull: no corner of a floor, a wall or a pod is out of it, over or under; but by the hatch's passage.
#[test]
fn its_rooms_are_within_its_hull() {
    let j = make_teltak(2);
    let mut hull = whole(&j, &[&PANELS[..], &[Moves::Keel]].concat(), ALOFT);
    hull.extend(j.glass.chunks_exact(STRIDE).map(|c| [0, 1, 2].map(|k| f64::from(c[k]))));
    // (On its very middle, a hair to port: its two halves meet there.)
    let all: Vec<[f64; 3]> = j
        .fore
        .chunks_exact(STRIDE)
        .map(|c| [0, 1, 2].map(|k| f64::from(c[k])))
        .filter(|p| p[0] > -0.03 - WIDE * SCALE || (p[2] - hatch_at()).abs() > 1.54)
        .map(|[x, y, z]| [if x.abs() < 1e-3 { 2e-3 } else { x }, y, z])
        .collect();
    for way in [1.0, -1.0] {
        let out = bare(&hull, &all, &[(1, way)]);
        println!("none {}: {:.3?}", if way > 0.0 { "over" } else { "under" }, out.iter().step_by(1 + out.len() / 8).collect::<Vec<_>>());
    }
    // (Two panes' seam, a hair wide, lets a way by: what is found so is asked again half a centimetre beside.)
    let out: Vec<_> =
        bare(&hull, &all, &[(1, 1.0), (1, -1.0)]).into_iter().filter(|&[x, y, z]| !bare(&hull, &[[x - 5e-3 * x.signum(), y, z]], &[(1, 1.0), (1, -1.0)]).is_empty()).collect();
    let [lo, hi] = out.iter().fold([[f64::MAX; 3], [f64::MIN; 3]], |[lo, hi], p| [[0, 1, 2].map(|k| lo[k].min(p[k])), [0, 1, 2].map(|k| hi[k].max(p[k]))]);
    assert!(out.is_empty(), "{} of {}, {lo:.2?} {hi:.2?}, {:.2?}", out.len(), all.len(), out.iter().step_by(1 + out.len() / 12).collect::<Vec<_>>());
}
/// How far along it the middle of its hatch is, m.
fn hatch_at() -> f64 {
    placed([0.0, 0.0, MIDDLE])[2]
}
/// The places of some triangles that are within a wall or a ceiling of its rooms, in the unit.
fn in_its_rooms(all: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let mut found: Vec<[f64; 3]> = Vec::new();
    for t in all.chunks_exact(3) {
        let c = [0, 1, 2].map(|k| told(t[k]));
        // (A large one is asked at places within it too: it would come through a wall between its corners.)
        let long = [[0, 1], [1, 2], [2, 0]].map(|[a, b]: [usize; 2]| (0..3).map(|n| (c[a][n] - c[b][n]).powi(2)).sum::<f64>().sqrt()).into_iter().fold(0.0, f64::max);
        let n = (long / 0.04).ceil().clamp(1.0, 40.0) as i32;
        let shares = (0..=n).flat_map(|i| (0..=n - i).map(move |j| [f64::from(i) / f64::from(n), f64::from(j) / f64::from(n)]));
        found.extend(shares.map(|[a, b]| [0, 1, 2].map(|n| c[0][n] + (c[1][n] - c[0][n]) * a + (c[2][n] - c[0][n]) * b)).filter(|&[x, y, z]| {
            let [_, _, top, mid] = section(z);
            let floor = if z > STEP { UP } else { FLOOR };
            let over = mid[1] + (top[1] - mid[1]) * x.abs() / top[0];
            // (A few millimetres.)
            (AFT..SEATS).contains(&z) && y > floor && y < over - 0.004 && x.abs() < wall(z, y) - 0.004
        }));
    }
    found
}
/// And its hull stays out of them: no place of it, a triangle's corners, its sides or its face, is within a wall or a ceiling of its rooms.
#[test]
fn its_hull_stays_out_of_its_rooms() {
    let found = in_its_rooms(&whole(&make_teltak(0), &[&PANELS[..], &[Moves::Keel]].concat(), ALOFT));
    assert!(found.is_empty(), "{}: {:.2?}", found.len(), found.iter().step_by(1 + found.len() / 12).collect::<Vec<_>>());
}
/// Nor does a wing come into them, in, or on its way there; nor a skid, a panel, the hatch's housing in, but where the hatch is.
#[test]
fn its_wings_go_by_its_rooms() {
    let j = make_teltak(1);
    for when in [SHUT, LANDED, OPEN, ALOFT] {
        for what in [Moves::Keel, Moves::Frame, Moves::Sleeve] {
            let found = in_its_rooms(&there(&j, what, when).0);
            assert!(found.is_empty(), "{what:?} at {when:?}: {}, {:.2?}", found.len(), found.iter().step_by(1 + found.len() / 12).collect::<Vec<_>>());
        }
    }
    for k in 0..=20 {
        // (Wings and panels each by themselves: both so far.)
        let far = f64::from(k) / 20.0;
        for what in [1.0, -1.0].into_iter().flat_map(|s| [Moves::Wing(s), Moves::WingFore(s), Moves::Skid(s)]).chain(PANELS) {
            let found = in_its_rooms(&there(&j, what, [far, far, 0.0, 0.0, 0.0]).0);
            assert!(found.is_empty(), "{what:?} at {far}: {}, {:.2?}", found.len(), found.iter().step_by(1 + found.len() / 12).collect::<Vec<_>>());
        }
    }
}
/// Whether something of these triangles is between two places, or at the second.
fn between(all: &[[f64; 3]], a: [f64; 3], b: [f64; 3]) -> bool {
    let sub = |p: [f64; 3], q: [f64; 3]| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    let dot = |p: [f64; 3], q: [f64; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    let cross = |p: [f64; 3], q: [f64; 3]| [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
    let way = sub(b, a);
    all.chunks_exact(3).any(|t| {
        let [e, f, from] = [sub(t[1], t[0]), sub(t[2], t[0]), sub(a, t[0])];
        let (h, q) = (cross(way, f), cross(from, e));
        let by = dot(e, h);
        let [u, v, at] = [dot(from, h) / by, dot(way, q) / by, dot(f, q) / by];
        by.abs() > 1e-12 && u >= -1e-4 && v >= -1e-4 && u + v <= 1.0 + 1e-4 && at > 0.0 && at < 1.001
    })
}
/// From its seats and between them nothing of its hull is seen but through its windshield: none comes through its cockpit's walls.
#[test]
fn from_its_seats_its_hull_is_seen_through_its_windshield_alone() {
    let j = make_teltak(2);
    let near = |t: &[[f64; 3]]| t.iter().any(|p| told(*p)[2] > 4.0);
    let mut within: Vec<[f64; 3]> = j.fore.chunks_exact(STRIDE).chain(j.glass.chunks_exact(STRIDE)).map(|c| [0, 1, 2].map(|k| f64::from(c[k]))).collect();
    within = within.chunks_exact(3).filter(|t| near(t)).flatten().copied().collect();
    let mut seen: Vec<[f64; 3]> = Vec::new();
    for t in whole(&j, &[&PANELS[..], &[Moves::Keel]].concat(), ALOFT).chunks_exact(3) {
        for [a, b] in [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.5, 0.5], [0.5, 0.0], [0.0, 0.5], [0.33, 0.33]] {
            let p = [0, 1, 2].map(|n| t[0][n] + (t[1][n] - t[0][n]) * a + (t[2][n] - t[0][n]) * b);
            let [x, y, z] = told(p);
            if z > SEATS && y > UP && x > -1.6 && [[0.34, -0.53, 5.78], [-0.34, -0.53, 5.78], [0.0, -0.50, 5.0]].into_iter().any(|eye| !between(&within, placed(eye), p)) {
                seen.push([x, y, z]);
            }
        }
    }
    assert!(seen.is_empty(), "{}: {:.2?}", seen.len(), seen.iter().step_by(1 + seen.len() / 12).collect::<Vec<_>>());
}
/// Landed, its hatch shut, no light gets into its rooms but through its windshield: from places all over them, by the pods' feet and the hatch too, every way out but that one meets something.
#[test]
fn shut_it_lets_light_in_by_its_windshield_alone() {
    let j = make_teltak(1);
    let place = |c: &[f32]| [0, 1, 2].map(|k| f64::from(c[k]));
    let mut all: Vec<[f64; 3]> = [&j.outside, &j.fore, &j.aft].into_iter().flat_map(|d| d.chunks_exact(STRIDE)).map(place).collect();
    all.extend(j.moved.iter().flat_map(|m| {
        let at = place_of(m.what, LANDED);
        m.data.chunks_exact(STRIDE).map(move |c| put(&at, [0, 1, 2].map(|k| f64::from(c[k]))))
    }));
    let panes: Vec<[f64; 3]> = j.glass.chunks_exact(STRIDE).map(place).collect();
    let from = [[1.45, -1.55, 1.05], [0.6, -1.70, 1.5], [1.6, -1.2, 2.23], [0.0, -0.6, 2.2], [0.9, -0.6, 4.1], [0.0, -0.4, 5.0], [0.0, -0.8, -2.5], [1.7, -1.3, -3.6]];
    // (Along the foot of the step up to its cockpit, as one who comes in sees it.)
    let step: Vec<[f64; 3]> =
        (-70..=70).flat_map(|x| (0..12).map(move |y| [0.026 * f64::from(x), FLOOR - 0.01 + 0.017 * f64::from(y), STEP])).filter(|p| p[0].abs() < wall(STEP, UP)).collect();
    let past = |eye: [f64; 3], p: [f64; 3]| [0, 1, 2].map(|k| p[k] + (p[k] - eye[k]) * 9.0);
    let gaps: Vec<_> = [[0.0, -0.4, 1.5], [0.7, -0.4, 2.4]]
        .into_iter()
        .flat_map(|eye| step.iter().map(move |p| (eye, *p)))
        .filter(|(eye, p)| !between(&all, placed(*eye), placed(past(*eye, *p))))
        .collect();
    assert!(gaps.is_empty(), "{} by the step: {:.3?}", gaps.len(), gaps.iter().step_by(1 + gaps.len() / 8).collect::<Vec<_>>());
    // (All along its walls' foot, and where they begin to lean: what its rooms are made of is there, by hairs over it and under it.)
    let rooms: Vec<[f64; 3]> = j.fore.chunks_exact(STRIDE).map(place).collect();
    let slits: Vec<_> = (0..310)
        .map(|k| AFT + 0.03 + 0.03 * f64::from(k))
        .filter(|z| *z < SEATS)
        .flat_map(|z| [0, 1].into_iter().flat_map(move |n| (-5..=5).map(move |k| [z, section(z)[n][1] + 0.004 * f64::from(k)])))
        .filter(|[_, y]| *y > FLOOR)
        .map(|[z, y]| [wall(z, y), y, z])
        .filter(|p| [-0.5, 0.5].iter().any(|by| !between(&rooms, placed([0.0, -0.6, p[2] + by]), placed(past([0.0, -0.6, p[2] + by], *p)))))
        .collect();
    assert!(slits.is_empty(), "{} along its walls: {:.3?}", slits.len(), slits.iter().step_by(1 + slits.len() / 12).collect::<Vec<_>>());
    let mut out: Vec<([f64; 3], [f64; 3])> = Vec::new();
    for [x, y, z] in from.into_iter().flat_map(|[x, y, z]| [[x, y, z], [-x - 0.01, y, z]]) {
        let p = placed([x, y, z]);
        // (Ways all round, evenly: a sunflower's. The ground is under it.)
        for k in 0..500 {
            let up = 1.0 - (f64::from(k) + 0.5) / 500.0 * 1.15;
            let (round, wide) = (f64::from(k) * 2.399_963, (1.0 - up * up).max(0.0).sqrt());
            let to = [p[0] + 60.0 * wide * round.cos(), p[1] + 60.0 * up, p[2] + 60.0 * wide * round.sin()];
            if !between(&all, p, to) && !between(&panes, p, to) {
                out.push(([x, y, z], [wide * round.cos(), up, wide * round.sin()]));
            }
        }
    }
    assert!(out.is_empty(), "{}: {:.2?}", out.len(), out.iter().step_by(1 + out.len() / 16).collect::<Vec<_>>());
}
/// Its hatch shut, one sees nothing through it from within, wherever one stands: by faces turned to one alone, as the card leaves out the others. A leaf whose edges were open let daylight in.
#[test]
fn its_shut_hatch_is_seen_through_nowhere() {
    let j = make_teltak(1);
    let parts: Vec<Moves> = (0..PARTS).map(Moves::Leaf).chain([Moves::Frame, Moves::Sleeve]).collect();
    let mut all = whole(&j, &parts, LANDED);
    all.extend(j.fore.chunks_exact(STRIDE).map(|c| [0, 1, 2].map(|k| f64::from(c[k]))));
    let near = |t: &[[f64; 3]]| t.iter().any(|p| told(*p)[0] < -1.0 && (told(*p)[2] - MIDDLE).abs() < 1.4);
    let all: Vec<[f64; 3]> = all.chunks_exact(3).filter(|t| near(t)).flatten().copied().collect();
    let sub = |p: [f64; 3], q: [f64; 3]| [0, 1, 2].map(|k| p[k] - q[k]);
    // (Its hull's own ends under its doorstep.)
    let over = j.outside.chunks_exact(STRIDE).map(|c| told([0, 1, 2].map(|k| f64::from(c[k]))));
    let over: Vec<_> = over.filter(|p| (-2.1..-1.85).contains(&p[0]) && (p[2] - MIDDLE).abs() < 0.56 && (-0.0045..0.3).contains(&(p[1] - FLOOR))).collect();
    assert!(over.is_empty(), "over its doorstep: {over:.3?}");
    let ring = doorway();
    for eye in [[0.0, -0.49, 1.3], [0.0, -0.49, 0.7], [-1.1, -0.49, 2.0], [-1.0, -0.6, 0.35], [-1.4, -0.9, 1.1], [0.9, -0.49, 3.3]] {
        let from = placed(eye);
        // (Those turned to him.)
        let faces: Vec<[f64; 3]> = all
            .chunks_exact(3)
            .filter(|t| {
                let ([a, b], to) = ([sub(t[1], t[0]), sub(t[2], t[0])], sub(from, t[0]));
                (0..3).map(|k| (a[(k + 1) % 3] * b[(k + 2) % 3] - a[(k + 2) % 3] * b[(k + 1) % 3]) * to[k]).sum::<f64>() > 0.0
            })
            .flatten()
            .copied()
            .collect();
        let gone: Vec<_> = (0..160 * 34)
            .map(|k| [-OUT, FLOOR + 0.02 + 0.052 * f64::from(k / 160), MIDDLE - 0.8 + 0.01 * f64::from(k % 160)])
            .filter(|p| in_way(&ring, placed(*p)) && !between(&faces, from, placed([0, 1, 2].map(|k| p[k] + (p[k] - eye[k]) * 0.6))))
            .collect();
        assert!(gone.is_empty(), "from {eye:?}: {} ways out, {:.2?}", gone.len(), gone.iter().step_by(1 + gone.len() / 10).collect::<Vec<_>>());
        // (Over its doorstep too, all along it.)
        let step: Vec<_> = (0..260 * 9)
            .map(|k| [-1.90 - 0.003 * f64::from(k % 260), FLOOR, MIDDLE - 0.48 + 0.12 * f64::from(k / 260)])
            .filter(|p| !between(&faces, from, placed([0, 1, 2].map(|k| p[k] + (p[k] - eye[k]) * 0.6))))
            .collect();
        assert!(step.is_empty(), "from {eye:?}: {} ways out over its doorstep, {:.3?}", step.len(), step.iter().step_by(1 + step.len() / 14).collect::<Vec<_>>());
    }
}
/// Its rooms as the owner has them (2026-12-27): their door in the middle, one side the other's mirror; one stands in its cockpit with the windshield's foot at the waist and room over
/// one's head; its hold and its pod room as wide as the hull leaves them.
#[test]
fn its_rooms_are_large_and_mirrored_and_its_cockpit_looks_out() {
    let up = |y: f64| placed([0.0, y, 0.0])[1];
    assert!((DOOR[0] + DOOR[1]).abs() < 1e-9 && up(DOOR_HIGH) - up(FLOOR) > 2.0, "{DOOR:?}");
    let across = |p: [f64; 3]| 2.0 * placed(p)[0];
    let [_, _, foot, top] = pane_in(BEHIND);
    assert!(
        (2.0..2.65).contains(&across(top)) && (1.3..1.8).contains(&across(foot)),
        "as the show's from inside: {:.2} m across at its top, {:.2} at its foot",
        across(top),
        across(foot)
    );
    let [head, sill, low, _] = pane_in(BEHIND).map(|p| up(p[1]) - up(UP));
    assert!((0.9..1.3).contains(&low) && (1.0..1.3).contains(&sill) && head > 1.45, "its windshield from {low:.2} and {sill:.2} m over the floor to {head:.2}");
    for z in [4.4, SEATS] {
        let over = section(z).map(|p| up(p[1]) - up(UP));
        assert!(over[3] > 2.0 && over[2] > 1.7, "room to stand at {z}: {over:.2?}");
    }
    let wide = |z: f64| placed([2.0 * wall(z, FLOOR), 0.0, 0.0])[0];
    assert!(wide(-3.0) > 5.3 && wide(-0.5) > 5.2 && wide(1.0) > 5.0 && placed([0.0, 0.0, -1.0])[2] - placed([0.0, 0.0, AFT])[2] > 4.5, "{} {}", wide(-3.0), wide(-0.5));
    // (One walks from its hold to its windshield: its floors join, and there is one step, as high as one from the ground (the owner, 2026-12-28).)
    let floors = floors();
    let on = |z: f64, x: f64| floors.iter().filter(|s| (s.along[0]..s.along[1]).contains(&z) && x < wall(z, s.high)).map(|s| up(s.high)).collect::<Vec<_>>();
    let mut was = up(FLOOR);
    for k in 0..1070 {
        let (z, now) = (AFT + 0.01 * f64::from(k), on(AFT + 0.01 * f64::from(k), 0.3));
        assert!(now.len() == 1 && on(z, 1.0).len() == 1 && (now[0] - was).abs() < 0.22, "at {z:.2}: {was:.2} to {now:.2?}");
        was = now[0];
    }
    assert!((was - up(UP)).abs() < 1e-9 && (0.15..0.22).contains(&(up(UP) - up(FLOOR))) && floors.len() == 2);
    assert!((0.15..0.22).contains(&(up(FLOOR) - stands_lower())), "a step in from the ground: {:.3}", up(FLOOR) - stands_lower());
    // (Its walls and its ceilings: as many corners of each paint to port as to starboard, but by the hatch, cut in one of them.)
    let j = make_teltak(1);
    for stuff in [mat::SCRIPT, mat::ROOM] {
        let [from, to] = [LOW[0] - 0.01, DECK + 0.01].map(|z| placed([0.0, 0.0, z])[2] as f32);
        let of = |side: f32| j.fore.chunks_exact(STRIDE).filter(|c| f64::from(c[13]) == stuff && c[0] * side > 1e-3 && !(from..to).contains(&c[2])).count() as f64;
        assert!((of(1.0) / of(-1.0) - 1.0).abs() < 0.12, "{stuff}: {} to port, {} to starboard", of(1.0), of(-1.0));
    }
}
/// Its escape pods stand open, each big enough for a person (the owner, 2026-12-28: "supposed to be big enough for a human, and they need to be more spaced from the door"), in five bays alike, the
/// door's in their middle ("open pod | open pod | door | open pod | open pod", "the width of between each arches is the same"); and no door's frame across from the hatch ("the door frame
/// shouldn't be mirrored on the left side").
#[test]
fn its_pods_stand_open_in_bays_alike_for_a_person_each() {
    let j = make_teltak(1);
    let [floor, from] = [placed([0.0, FLOOR, 0.0])[1], placed([0.0, 0.0, AT + HALF])[2]];
    // (What there is of one paint so high and so far out of the wall, across the ship: from where to where, parted where nothing is for so far.)
    let runs = |stuff: f64, [a, b]: [f64; 2], [near, far]: [f64; 2], apart: f64| -> Vec<[f64; 2]> {
        let all = j.fore.chunks_exact(STRIDE).filter(|c| f64::from(c[13]) == stuff).map(|c| [0, 1, 2].map(|k| f64::from(c[k])));
        let mut x: Vec<f64> = all.filter(|p| (a..b).contains(&(p[1] - floor)) && (near..far).contains(&(p[2] - from))).map(|p| p[0]).collect();
        x.sort_by(f64::total_cmp);
        x.into_iter().fold(Vec::new(), |mut to, v| {
            match to.last_mut() {
                Some([_, end]) if v - *end < apart => *end = v,
                _ => to.push([v, v]),
            }
            to
        })
    };
    let end = placed([wall(AT + HALF, FLOOR), 0.0, 0.0])[0];
    let arches: Vec<[f64; 2]> = runs(mat::GILT, [0.3, 0.9], [0.2, 0.4], 0.3).into_iter().filter(|[a, b]| a.abs().max(b.abs()) < end - 0.2).collect();
    println!("its arches {arches:.2?}, the wall at {end:.2}, its door {:.2} m wide", (DOOR[1] - DOOR[0]) * SCALE);
    assert_eq!(arches.len(), 4);
    let bays: Vec<f64> = arches.windows(2).map(|w| w[1][0] - w[0][1]).chain([end - arches[3][1], end + arches[0][0]]).collect();
    assert!(bays.iter().all(|b| (0.9..1.0).contains(b)) && arches[2][0] >= DOOR[1] * SCALE - 0.01, "{bays:.2?}");
    let halves = runs(mat::STEEL, [0.6, 1.7], [0.36, 1.1], 0.1);
    println!("its pods' halves {halves:.2?}");
    assert_eq!(halves.len(), 8, "four pods, each parted in two");
    for pod in halves.chunks_exact(2) {
        assert!(pod[1][0] - pod[0][1] > 0.47, "a person's shoulders between its halves: {pod:.2?}");
        assert!(arches.iter().all(|a| pod[1][1] < a[0] || pod[0][0] > a[1]), "{pod:.2?} is clear of the arches");
        let mid = (pod[0][1] + pod[1][0]) / 2.0;
        let over =
            j.fore.chunks_exact(STRIDE).filter(|c| (f64::from(c[0]) - mid).abs() < 0.24 && (0.45..0.75).contains(&(f64::from(c[2]) - from))).map(|c| f64::from(c[1]) - floor);
        let over = over.filter(|y| *y > 1.0).fold(f64::MAX, f64::min);
        assert!(over > 1.9, "a person's height under its trunk: {over:.2}");
    }
    let out = |c: &&[f32]| {
        let [x, y, z] = told([0, 1, 2].map(|k| f64::from(c[k])));
        x > 1.6 && (0.1..DECK - 0.02).contains(&z) && (FLOOR + 0.1..LEDGE - 0.12).contains(&y) && (x - wall(z, y)).abs() > 0.02
    };
    assert_eq!(j.fore.chunks_exact(STRIDE).filter(out).count(), 0, "its wall across from the hatch goes straight on");
}
/// Slid in, no place of a wing can be seen from beside it, over it, under it or behind it: the hull is all round it. On its way, its fore half goes into its aft one.
#[test]
fn its_wings_slide_up_into_its_hull() {
    let j = make_teltak(2);
    // (Its landing gear in, or out.)
    let hulls = [SHUT, LANDED].map(|when| whole(&j, &[&PANELS[..], &[Moves::Skid(1.0), Moves::Skid(-1.0), Moves::Keel]].concat(), when));
    for (hull, what, side) in hulls.iter().flat_map(|h| [1.0, -1.0].into_iter().flat_map(move |s| [(h, Moves::Wing(s), s), (h, Moves::WingFore(s), s)])) {
        let (all, bounds) = there(&j, what, SHUT);
        let seen = bare(hull, &all, &[(0, side), (1, 1.0), (1, -1.0), (2, -1.0)]);
        println!("{what:?} in {bounds:.2?}: {} of {} seen, {:.2?}", seen.len(), all.len(), &seen[..seen.len().min(6)]);
        assert!(seen.is_empty(), "{what:?}");
    }
    // (Its length with its fore half in it, against both out.)
    let long = |wings: f64| {
        let [a, b] = [Moves::Wing(1.0), Moves::WingFore(1.0)].map(|w| there(&j, w, [wings, 0.0, 0.0, 0.0, 0.0]).1);
        a[1][2].max(b[1][2]) - a[0][2].min(b[0][2])
    };
    assert!(long(0.0) < 0.7 * long(1.0), "{} {}", long(0.0), long(1.0));
}
/// On their way in, no place of its wings comes out through its skin: over the line they go in under, all of them is within it, but for a few centimetres. That line: the lip's foot, before it
/// the little wing's.
#[test]
fn its_wings_go_in_through_nothing() {
    let j = make_teltak(1);
    let (lip, [little, _], brow) = (shape::lip(), laps::flap(), laps::brow());
    let line = |of: &dyn Fn(f64) -> [f64; 3]| (0..=60).map(|k| of(f64::from(k) / 60.0)).collect::<Vec<_>>();
    let (lip, foot, edge) = (line(&|t| lip(t, 1.0)), line(&|t| little(t, 1.0)), line(&|t| brow(1.0, t)));
    // (Its height so far along the ship; none past its ends.)
    let high = |of: &[[f64; 3]], z: f64| of.iter().filter(|p| (p[2] - z).abs() < 0.12).map(|p| p[1]).reduce(f64::max);
    let mut worst = Vec::new();
    for k in 0..=14 {
        let wings = 1.0 - f64::from(k) / 14.0;
        let when = [wings, 0.0, 0.0, 0.0, 0.0];
        let hull = whole(&j, &PANELS, when);
        let rim = |z: f64| match (high(&foot, z), high(&edge, z)) {
            (Some(a), Some(b)) => Some(a.min(b)),
            _ => high(&lip, z),
        };
        for what in [Moves::Wing(1.0), Moves::WingFore(1.0)] {
            let over: Vec<[f64; 3]> = there(&j, what, when).0.into_iter().filter(|p| rim(p[2]).is_some_and(|y| p[1] > y + 0.05)).collect();
            // (Each a little further in than it is.)
            let near = |by: f64| over.iter().map(|p| [p[0] - by, p[1], p[2]]).collect::<Vec<_>>();
            // (Not through the hair's breadth at an inlay's tip: a thumb's breadth beside it too.)
            let beside: Vec<[f64; 3]> = bare(&hull, &near(0.09), &[(0, 1.0)]).into_iter().map(|p| [p[0], p[1] - 0.02, p[2] + 0.02]).collect();
            let out = bare(&hull, &beside, &[(0, 1.0)]);
            println!(
                "{what:?} at {wings:.2}: {} over the line, {} by 5 cm out, {} by 9: {:.2?}",
                over.len(),
                bare(&hull, &near(0.05), &[(0, 1.0)]).len(),
                out.len(),
                out.first().map(|p| told(*p))
            );
            worst.extend(out);
        }
    }
    assert!(worst.is_empty(), "{} places out", worst.len());
}
/// What of its hull a formula tells, as triangles.
fn told_by(all: &[Over]) -> Vec<[f64; 3]> {
    const MANY: usize = 28;
    let at = |k: usize| k as f64 / MANY as f64;
    let square = |over: &Over, k: usize| {
        let [a, b, c, d] = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(i, j)| over(at(k % MANY + i), at(k / MANY + j)));
        [a, b, c, a, c, d]
    };
    all.iter().flat_map(|over| (0..MANY * MANY).flat_map(move |k| square(over, k))).collect()
}
/// "Some of the sliding wing/side parts still clip into the hull or each other, mend that" (the owner, 2026-12-28): on its way, no place of a part comes out by a finger's breadth through what
/// it goes in under: the lower panel through the upper one, the wing's fore half through its aft one, any of them up through the rear shell or down through the belly.
#[test]
fn nothing_that_slides_goes_through_another() {
    let j = make_teltak(2);
    let shell = told_by(&[laps::face(), shape::band(), shape::lip()]);
    let [flat, aft] = low::aft();
    let belly = told_by(&[low::flat(), low::along(), flat, aft]);
    let near = |all: &[[f64; 3]], by: f64| all.iter().map(|p| [p[0] - by, p[1] - by, p[2]]).collect::<Vec<_>>();
    // (Out of a face that slants outward and up: nothing of it beyond it or over it, but some behind it and under it.)
    let out_of = |skin: &[[f64; 3]], all: &[[f64; 3]]| {
        let out = bare(skin, &bare(skin, &near(all, 0.018), &[(0, 1.0)]), &[(1, 1.0)]);
        out.into_iter().filter(|p| meets(skin, *p, (0, -1.0)) && meets(skin, *p, (1, -1.0))).collect::<Vec<_>>()
    };
    let [panel, tongue, wing, fore] = [Moves::Panel(1.0), Moves::Tongue(1.0), Moves::Wing(1.0), Moves::WingFore(1.0)];
    let mut worst = Vec::new();
    for k in 0..=12 {
        let far = f64::from(k) / 12.0;
        let of = |what: Moves| there(&j, what, [far, ASIDE[0] + far * (ASIDE[1] - ASIDE[0]), 0.0, 0.0, 0.0]).0;
        let mut tell = |name: &str, out: Vec<[f64; 3]>| {
            if !out.is_empty() {
                println!("{name} at {far:.2}: {} places, {:.2?}", out.len(), out.iter().step_by(1 + out.len() / 4).map(|p| told(*p)).collect::<Vec<_>>());
                worst.extend(out);
            }
        };
        // (Not where the rear shell is over both.)
        tell("the lower panel through the upper", out_of(&of(panel), &bare(&shell, &of(tongue), &[(0, 1.0)])));
        // (Where it shows, under the hull; not in the mouth it goes in by, nor in the last tenth, as the one's edge comes to lie in the other's.)
        let shows: Vec<[f64; 3]> = of(fore).into_iter().filter(|p| told(*p)[1] < -1.65).map(|p| [p[0], p[1], p[2] - 0.12]).collect();
        tell("the fore half through the aft", if far < 0.9 { out_of(&of(wing), &shows) } else { Vec::new() });
        for what in [panel, tongue, wing, fore] {
            let all = of(what);
            tell(&format!("{what:?} through the shell"), out_of(&shell, &all));
            // (Aft of its bay, inboard of the slot the wings go up by.)
            let over: Vec<[f64; 3]> = all.iter().filter(|p| told(**p)[2] < -2.2 && told(**p)[0] < 3.5).map(|p| [p[0], p[1] + 0.018, p[2]]).collect();
            let under = bare(&belly, &over, &[(1, -1.0)]);
            tell(&format!("{what:?} through the belly"), under.into_iter().filter(|p| meets(&belly, *p, (1, 1.0))).collect());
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
    // (Shut, all of it is in under the panels as it flies, and out of the room, as on its way: its wall goes straight on by it.)
    let panels = whole(&j, &PANELS, ALOFT);
    for what in parts().chain([Moves::Sleeve]) {
        let shown = bare(&panels, &there(&j, what, ALOFT).0, &[(0, -1.0)]);
        assert!(shown.is_empty(), "{what:?}: under its panels, {:.3?}", shown.first().map(|p| told(*p)));
        for k in 0..=12 {
            let (all, _) = there(&j, what, [0.0, 1.0, f64::from(k) / 12.0, 0.0, 0.0]);
            let into = all.iter().map(|p| told(*p)).filter(|p| p[1] > FLOOR && -p[0] < wall(p[2], p[1])).map(|p| p[0]).fold(-9.0, f64::max);
            assert!(into < -8.0, "{what:?}, {k} of 12 open: {into:.3} is in the room");
        }
    }
    for what in parts() {
        let ([lo, hi], [low, high]) = (there(&j, what, ALOFT).1, there(&j, what, COMING).1);
        assert_eq!([lo, hi], there(&j, what, LANDED).1, "{what:?}: in until it is opened");
        assert_eq!([lo, hi], there(&j, what, [0.0, 0.99, 1.0, 0.0, 0.0]).1, "{what:?}: in until its panels are out of its way");
        assert!(lo[0] > placed([-2.40, 0.0, 0.0])[0], "{what:?}: within its hull, {lo:?} {hi:?}");
        assert!(
            (0..3).all(|k| ((hi[k] - lo[k]) - (high[k] - low[k])).abs() < 1e-6) && (low[1] - lo[1]).abs() < 1e-6 && lo[0] - low[0] > 0.45,
            "{what:?}: as big out as in, straight out: {low:?} {high:?}"
        );
    }
    let (_, [lo, hi]) = there(&j, Moves::Frame, OPEN);
    println!("its housing out {lo:.2?} {hi:.2?}, the ground {foot:.2}, its floor {floor:.2}");
    assert!((0.1..0.35).contains(&(lo[1] - foot)) && lo[0] < -3.3 && floor - foot < 0.35, "{lo:?} {hi:?}");
    let deck = |d: &[f32]| {
        d.chunks_exact(STRIDE)
            .filter(|c| f64::from(c[13]) == mat::DECKED && f64::from(c[0]) < -0.07 - WIDE * SCALE && (f64::from(c[2]) - hatch_at()).abs() < 1.05)
            .map(|c| f64::from(c[1]))
            .fold([f64::MAX, f64::MIN], |[a, b], y| [a.min(y), b.max(y)])
    };
    for d in j.moved.iter().filter(|m| m.what == Moves::Frame).map(|m| &m.data).chain([&j.fore]) {
        assert!(deck(d).iter().all(|y| (y - floor).abs() < 0.012), "one floor, no step: {:?}, {floor}", deck(d));
    }
    let top = parts().skip(1).map(|w| there(&j, w, COMING).1[1][1]).fold(f64::MIN, f64::max);
    assert!(top - floor > 1.95, "a grown one's height: {}", top - floor);
    // (Those of the bottom gone first, the sides as they were; then all of them, each corner with the housing's own walls to both its sides.)
    let ring = doorway();
    let housing = there(&j, Moves::Frame, OPEN).0;
    for k in 0..PARTS {
        let (all, _) = there(&j, Moves::Leaf(k), [0.0, 1.0, COME + 0.49 * (1.0 - COME), 0.0, 0.0]);
        assert!(k < 6 || !all.iter().any(|p| in_way(&ring, *p)), "leaf {k}: gone aside");
        assert!(!(2..6).contains(&k) || all == there(&j, Moves::Leaf(k), COMING).0, "leaf {k}: still there");
        let (all, bounds) = there(&j, Moves::Leaf(k), OPEN);
        let left: Vec<_> = all.iter().filter(|p| in_way(&ring, **p)).collect();
        assert!(left.is_empty(), "leaf {k}: out of the way, {bounds:.3?} {left:.3?}");
        let out = bare(&housing, &all, &[(2, 1.0), (2, -1.0)]);
        assert!(out.is_empty(), "leaf {k}: in its housing's wall, {} of {}: {:.3?}, of {bounds:.3?}", out.len(), all.len(), out.first());
    }
    // (Nothing left across the middle of its hole, from outside to the room.)
    let [_, y, z] = placed([0.0, -0.6, MIDDLE]);
    let across = |t: &[f32]| {
        let p = |k: usize| [f64::from(t[k * STRIDE + 1]) - y, f64::from(t[k * STRIDE + 2]) - z];
        let side = |a: [f64; 2], b: [f64; 2]| a[0] * b[1] - a[1] * b[0];
        let s = [side(p(0), p(1)), side(p(1), p(2)), side(p(2), p(0))];
        (s.iter().all(|v| *v > 0.0) || s.iter().all(|v| *v < 0.0)) && f64::from(t[0]) < -0.9
    };
    assert!(![&j.outside, &j.fore].iter().any(|d| d.chunks_exact(3 * STRIDE).any(across)), "a hole through its bay and its wall");
}
/// Its wings, its landing gear and its hatch go each by itself (the owner, 2026-12-28), but that the hatch comes out once the panels are out of its way, which slide back once the hatch is in, its
/// housing too. Its gear's skids are down before its panels pass over them.
#[test]
fn its_wings_its_landing_gear_and_its_hatch_go_apart() {
    assert_eq!(goes([true, false], [0.0, 0.0]), [1.0, 0.0], "its landing gear alone");
    assert_eq!(goes([true, true], [0.6, 0.0]), [1.0, 0.0], "on its way: the hatch waits");
    assert_eq!(goes([true, true], [1.0, 0.0]), [1.0, 1.0], "out: it opens");
    assert_eq!(goes([false, true], [1.0, 0.7]), [1.0, 0.0], "to go in: the hatch first");
    assert_eq!(goes([false, false], [1.0, 0.0]), [0.0, 0.0], "in: it goes in");
    let j = make_teltak(3);
    let at = |what: Moves, ways: [f64; 5]| there(&j, what, ways).1;
    for what in PANELS.into_iter().chain([Moves::Frame, Moves::Skid(-1.0), Moves::Keel]) {
        for gear in [0.0, 0.5, 1.0] {
            assert_eq!(at(what, [0.0, gear, 1.0, 0.0, 0.0]), at(what, [1.0, gear, 1.0, 0.0, 0.0]), "{what:?}: whatever its wings do");
        }
    }
    for what in [Moves::Wing(-1.0), Moves::WingFore(-1.0)] {
        assert_eq!(at(what, SHUT), at(what, OPEN), "{what:?}: whatever its landing gear and its hatch do");
    }
    let (low, high) = (at(Moves::Skid(-1.0), LANDED)[0][1], at(Moves::Skid(-1.0), SHUT)[0][1]);
    let passes = at(Moves::Skid(-1.0), [0.0, ASIDE[0] + 0.1 * (ASIDE[1] - ASIDE[0]), 0.0, 0.0, 0.0])[0][1];
    assert!((passes - low) / (high - low) < 0.1, "{low} {passes} {high}");
    assert_eq!([0.0, COME, 1.0].map(parted), [0.0, 0.0, 1.0], "its housing first, then its leaves");
}
/// Its hold's door, shut, fills its doorway; open, its leaves are out of it.
#[test]
fn its_holds_door_opens() {
    let j = make_teltak(1);
    let (lo, hi) = (placed([DOOR[0], FLOOR, 0.0]), placed([DOOR[1], DOOR_HIGH, 0.0]));
    let shut = [0, 1, 2].map(|k| there(&j, Moves::Door(k), SHUT).1);
    let [least, most] = shut.iter().fold([[f64::MAX; 2], [f64::MIN; 2]], |[a, b], [l, h]| [[0, 1].map(|k| a[k].min(l[k])), [0, 1].map(|k| b[k].max(h[k]))]);
    assert!((0..2).all(|k| (least[k] - lo[k]).abs() < 0.02 && (most[k] - hi[k]).abs() < 0.02), "{least:?} {most:?}");
    let open = [0, 1, 2].map(|k| there(&j, Moves::Door(k), OPEN).1);
    assert!(open[0][0][1] > hi[1] - 0.05 && open[1][0][0] > hi[0] - 0.05 && open[2][1][0] < lo[0] + 0.05, "{open:?}");
}
/// Flat faces in a ring are lit as the round thing they stand for, its end flat still, and no polygon is added.
#[test]
fn what_is_round_is_lit_round() {
    let (many, m) = (12, Mesh::new(0));
    let place = |k: usize, y: f64| {
        let (x, z) = (std::f64::consts::TAU * k as f64 / many as f64).sin_cos();
        [x, y, z]
    };
    m.rounded(45.0, || {
        for k in 0..many {
            let (a, b) = (place(k, 0.0), place(k + 1, 0.0));
            m.flat(&[a, b, place(k + 1, 1.0), place(k, 1.0)], [a[0] + b[0], 0.0, a[2] + b[2]], [1.0; 3], mat::GILT);
        }
        m.flat(&(0..many).map(|k| place(k, 1.0)).collect::<Vec<_>>(), [0.0, 1.0, 0.0], [1.0; 3], mat::GILT);
    });
    let data = m.data();
    assert_eq!(data.len() / STRIDE / 3, 2 * many + many - 2);
    for (i, c) in data.chunks_exact(STRIDE).enumerate() {
        let out = if i < 6 * many { [c[0], 0.0, c[2]] } else { [0.0, 1.0, 0.0] };
        assert!((0..3).all(|k| (c[3 + k] - out[k]).abs() < 1e-5), "corner {i}, at {:?}, is lit from {:?}", &c[..3], &c[3..6]);
    }
}
/// What is cut in the console's face stands upright: so far across the ship is so far across it, however its sides lean.
#[test]
fn the_console_s_works_stand_upright() {
    for level in 0..3 {
        let fore = make_teltak(level).fore;
        let works: Vec<&[f32]> = fore.chunks_exact(STRIDE).filter(|c| f64::from(c[13]) == mat::WORKS).collect();
        assert!(!works.is_empty(), "none at level {level}");
        let way = (works[1][9] - works[0][9]) / (works[1][0] - works[0][0]);
        assert!((way.abs() - 1.0).abs() < 1e-3, "{way}");
        for c in &works {
            assert!((c[9] - works[0][9] - way * (c[0] - works[0][0])).abs() < 1e-3, "{:?} is told {:?}", &c[..3], &c[9..11]);
        }
    }
}
/// The light in its rooms is told in the shaders, by numbers: its unit there is the ship's, its hold's wall, its windshield, its hatch's way in, its red balls are where it has them.
#[test]
fn its_lamps_are_told_where_it_has_them() {
    let told = include_str!("../../draw/shaders/teltak_room.wgsl");
    let numbers = |from: &str| -> Vec<f64> {
        let line = told.lines().find(|l| l.contains(from)).unwrap_or_else(|| panic!("no {from}"));
        let all = line[line.find(from).unwrap_or(0) + from.len()..].split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'));
        all.filter_map(|w| w.parse().ok()).collect()
    };
    assert_eq!(numbers("const UNIT_: f32 =")[0], SCALE);
    assert!((numbers("const HOLD_: f32 =")[0] * SCALE - placed([0.0, 0.0, LEAVES])[2]).abs() < 1e-9);
    let near = |a: &[f64], b: [f64; 3], by: f64| assert!((0..3).all(|k| (a[k] * SCALE - b[k]).abs() < by), "{a:?} for {:?}", b.map(|v| v / SCALE));
    near(
        &numbers("WINDOW_: vec4f = vec4f("),
        {
            let p = pane_in(BEHIND).map(placed);
            [0.0, (p[0][1] + p[2][1]) / 2.0, (p[0][2] + p[2][2]) / 2.0]
        },
        0.25,
    );
    assert!(told.contains(&format!("STEP_: f32 = ({STEP:.2} + 1.15) * UNIT_;")), "its floors' step");
    near(&numbers("HATCH_: vec4f = vec4f("), placed([-(WIDE + OUT) / 2.0, -1.0, MIDDLE]), 0.02);
    // (Of each of its red balls, lit as such: the middle of all its corners.)
    let j = make_teltak(0);
    let ball: Vec<[f64; 3]> = j.fore.chunks_exact(STRIDE).filter(|c| f64::from(c[13]) == mat::EMBER && c[0] > 0.0).map(|c| [0, 1, 2].map(|k| f64::from(c[k]))).collect();
    let middle = [0, 1, 2].map(|k| (ball.iter().map(|p| p[k]).fold(f64::MAX, f64::min) + ball.iter().map(|p| p[k]).fold(f64::MIN, f64::max)) / 2.0);
    let at = numbers("vec3f(select(-0.47,");
    near(&[at[0], at[2], at[3]], middle, 0.03);
    // (The lamp over its console by its lit face, and the way that looks; the green ball under its hood. Both in m.)
    let lamp: Vec<Vec<f64>> = j
        .fore
        .chunks_exact(STRIDE)
        .filter(|c| f64::from(c[13]) == mat::LIT && (0..3).all(|k| (f64::from(c[k]) - numbers("const GOLDEN_: vec3f = vec3f(")[k]).abs() < 0.1))
        .map(|c| c[..6].iter().map(|v| f64::from(*v)).collect())
        .collect();
    let mean = |k: usize| lamp.iter().map(|c| c[k]).sum::<f64>() / lamp.len() as f64;
    for (name, from) in [("const GOLDEN_: vec3f = vec3f(", 0), ("const GOLDEN_WAY_: vec3f = vec3f(", 3)] {
        assert!(numbers(name).iter().enumerate().all(|(k, v)| (v - mean(from + k)).abs() < 0.03), "{name}: {:?}", [0, 1, 2].map(|k| mean(from + k)));
    }
    let [x, y, z] = hood::heart();
    assert!(numbers("const ORB_: vec3f = vec3f(").iter().zip([x, y + 0.046, z]).all(|(a, b)| (a - b).abs() < 0.01), "{y} {z}");
}
/// Its deck ends by the console's two sides and goes nowhere round behind it (the owner, 2026-12-28: "the console should go down to the floor from the back", "the steps only meet the console to its side"):
/// from behind, no deck before its aft faces, no step's edge between its sides; the console's boards go down to the lower floor.
#[test]
fn its_step_meets_the_console_s_sides_alone() {
    let j = make_teltak(1);
    let [up, low, step] = [placed([0.0, UP, 0.0])[1], placed([0.0, FLOOR, 0.0])[1], placed([0.0, 0.0, STEP])[2]];
    let of = |stuff: f64| -> Vec<[[f64; 3]; 3]> {
        let t = |t: &[f32]| [0, 1, 2].map(|k| [0, 1, 2].map(|n| f64::from(t[k * STRIDE + n])));
        j.fore.chunks_exact(3 * STRIDE).filter(|t| f64::from(t[13]) == stuff).map(t).collect()
    };
    // (Its aft faces: from 0.32 m aft of where its block begins, on the middle, out and aft.)
    let face = placed([0.0, 0.0, 4.95])[2] - 0.315;
    for t in of(mat::DECKED).into_iter().filter(|t| t.iter().all(|p| (p[1] - up).abs() < 1e-3)) {
        for [a, b] in [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.5, 0.5], [0.5, 0.0], [0.0, 0.5], [0.33, 0.33]] {
            let p = [0, 1, 2].map(|n| t[0][n] + (t[1][n] - t[0][n]) * a + (t[2][n] - t[0][n]) * b);
            assert!(p[0].abs() > 0.60 || p[2] > face - 0.888 * p[0].abs(), "deck behind it, at {p:.2?}");
        }
    }
    let stone: Vec<[f64; 3]> = of(mat::HEWN).into_iter().flatten().filter(|p| (p[2] - step).abs() < 1e-3).collect();
    assert!(!stone.is_empty() && stone.iter().all(|p| p[0].abs() > 0.55), "a step's face between its sides");
    let foot = of(mat::SATIN).into_iter().flatten().filter(|p| p[0].abs() < 0.9 && p[2] < step && p[2] > step - 0.5).map(|p| p[1]).fold(f64::MAX, f64::min);
    assert!((foot - low).abs() < 0.03, "its arms' ends stand on the lower floor: {foot:.2} of {low:.2}");
}
