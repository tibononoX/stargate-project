//! The Tel'tak's meshes (docs/TELTAK_PLAN.md): as big as it was measured, the same either side, every corner sound, coarser the further off it is seen.
use forms::jumper::hull::Jumper;
use forms::jumper::mesh::{Mesh, STRIDE, mat};
use forms::jumper::pods::put;
use forms::teltak::bulkhead::{DOOR, DOOR_HIGH};
use forms::teltak::hatch::{MIDDLE, PARTS, doorway};
use forms::teltak::line::Over;
use forms::teltak::moves::{COME, Moves, goes, parted, place_of, stands_lower};
use forms::teltak::room::{AFT, BEHIND, DECK, FLOOR, SEATS, UP, floors, section, wall};
use forms::teltak::shape::{self, SCALE, pane_in, placed, sides, told};
use forms::teltak::{low, make_teltak, size};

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
    assert!(many[0] < 156_000 && many.windows(2).all(|w| w[1] * 3 < w[0] * 2), "{many:?}");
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
        let n = unit(cross(less(plate[1], plate[0]), less(plate[2], plate[0])));
        for p in plate.iter().chain(&pane) {
            assert!(dot(less(*p, plate[0]), n).abs() < 0.004, "{p:?} is off its plate by {}", dot(less(*p, plate[0]), n));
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
        ("the brow's front", edge(shape::brow(), [None, Some(1.0)])),
        ("the brow's middle", edge(shape::brow(), [Some(0.0), None])),
        ("the wing's foot", edge(shape::wing_fore(), [None, Some(1.0)])),
        ("the wing's aft edge", edge(shape::wing_aft(), [None, Some(1.0)])),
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
        let turns: Vec<f64> = turns.into_iter().filter(|t| t.abs() > 3.0).collect();
        println!("{name}: {turns:.0?}");
        assert!(turns.len() < 3, "{name} bends to and fro: {turns:?}");
    }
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
/// How far out of the ship its wings are, its hatch and its hold's door open: landed; its hatch's housing out, its leaves shut yet; all open; as it flies.
const LANDED: [f64; 3] = [0.0, 0.0, 0.0];
const COMING: [f64; 3] = [0.0, COME, 0.0];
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
        .filter(|p| p[0] > -1.955 || (p[2] - 2.94).abs() > 1.4)
        .map(|[x, y, z]| [if x.abs() < 1e-3 { 2e-3 } else { x }, y, z])
        .collect();
    for way in [1.0, -1.0] {
        let out = bare(&hull, &all, &[(1, way)]);
        println!("none {}: {:.3?}", if way > 0.0 { "over" } else { "under" }, out.iter().step_by(1 + out.len() / 8).collect::<Vec<_>>());
    }
    let out = bare(&hull, &all, &[(1, 1.0), (1, -1.0)]);
    let [lo, hi] = out.iter().fold([[f64::MAX; 3], [f64::MIN; 3]], |[lo, hi], p| [[0, 1, 2].map(|k| lo[k].min(p[k])), [0, 1, 2].map(|k| hi[k].max(p[k]))]);
    assert!(out.is_empty(), "{} of {}, {lo:.2?} {hi:.2?}, {:.2?}", out.len(), all.len(), out.iter().step_by(1 + out.len() / 12).collect::<Vec<_>>());
}
/// And its hull stays out of them: no place of it, a triangle's corners, its sides or its face, is within a wall or a ceiling of its rooms.
#[test]
fn its_hull_stays_out_of_its_rooms() {
    let j = make_teltak(0);
    let mut found: Vec<[f64; 3]> = Vec::new();
    for t in whole(&j, &[Moves::Panel, Moves::Tongue, Moves::Keel], ALOFT).chunks_exact(3) {
        let c = [0, 1, 2].map(|k| told(t[k]));
        // (A large one is asked at places within it too: it would come through a wall between its corners.)
        let shares = (0..=6).flat_map(|i| (0..=6 - i).map(move |j| [f64::from(i) / 6.0, f64::from(j) / 6.0]));
        found.extend(shares.map(|[a, b]| [0, 1, 2].map(|n| c[0][n] + (c[1][n] - c[0][n]) * a + (c[2][n] - c[0][n]) * b)).filter(|&[x, y, z]| {
            let [_, _, top, mid] = section(z);
            let floor = if z > DECK { UP } else { FLOOR };
            let over = mid[1] + (top[1] - mid[1]) * x.abs() / top[0];
            // (Not the hatch's own way in; a centimetre.)
            (AFT..SEATS).contains(&z) && y > floor && y < over - 0.01 && x.abs() < wall(z, y) - 0.01
        }));
    }
    assert!(found.is_empty(), "{}: {:.2?}", found.len(), found.iter().step_by(1 + found.len() / 12).collect::<Vec<_>>());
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
    for t in whole(&j, &[Moves::Panel, Moves::Tongue, Moves::Keel], ALOFT).chunks_exact(3) {
        for [a, b] in [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.5, 0.5], [0.5, 0.0], [0.0, 0.5], [0.33, 0.33]] {
            let p = [0, 1, 2].map(|n| t[0][n] + (t[1][n] - t[0][n]) * a + (t[2][n] - t[0][n]) * b);
            let [x, y, z] = told(p);
            if z > SEATS && y > UP && x > -1.6 && [[0.34, 0.46, 5.76], [-0.34, 0.46, 5.76], [0.0, 0.52, 5.0]].into_iter().any(|eye| !between(&within, placed(eye), p)) {
                seen.push([x, y, z]);
            }
        }
    }
    assert!(seen.is_empty(), "{}: {:.2?}", seen.len(), seen.iter().step_by(1 + seen.len() / 12).collect::<Vec<_>>());
}
/// Its rooms as the owner has them (2026-12-27): their door in the middle, one side the other's mirror; one stands in its cockpit with the windshield's foot at the waist and room over
/// one's head; its hold and its pod room as wide as the hull leaves them.
#[test]
fn its_rooms_are_large_and_mirrored_and_its_cockpit_looks_out() {
    let up = |y: f64| placed([0.0, y, 0.0])[1];
    assert!((DOOR[0] + DOOR[1]).abs() < 1e-9 && up(DOOR_HIGH) - up(FLOOR) > 2.1, "{DOOR:?}");
    let across = |p: [f64; 3]| 2.0 * placed(p)[0];
    let [_, _, foot, top] = pane_in(BEHIND);
    assert!(
        (2.0..2.4).contains(&across(top)) && (1.3..1.6).contains(&across(foot)),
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
    let wide = |z: f64| 2.0 * placed([wall(z, FLOOR), 0.0, 0.0])[0];
    assert!(wide(-3.0) > 5.2 && wide(-0.5) > 5.2 && placed([0.0, 0.0, -1.0])[2] - placed([0.0, 0.0, AFT])[2] > 4.6, "{} {}", wide(-3.0), wide(-0.5));
    // (One walks from its hold to its windshield: its floors join, no step over 20 cm, by the stair and by nothing else.)
    let floors = floors();
    let on = |z: f64, x: f64| floors.iter().filter(|s| (s.along[0]..s.along[1]).contains(&z) && (s.out[0]..s.out[1]).contains(&x)).map(|s| up(s.high)).collect::<Vec<_>>();
    let mut was = up(FLOOR);
    for k in 0..1070 {
        let (z, now) = (AFT + 0.01 * f64::from(k), on(AFT + 0.01 * f64::from(k), 0.3));
        assert!(now.len() == 1 && on(z, 1.0).len() == 1 && (now[0] - was).abs() < 0.2, "at {z:.2}: {was:.2} to {now:.2?}");
        was = now[0];
    }
    assert!((was - up(UP)).abs() < 1e-9 && (up(UP) - up(FLOOR)) > 1.5);
    // (Its walls and its ceilings: as many corners of each paint to port as to starboard, but for the passage's and what opens the hatch.)
    let j = make_teltak(1);
    for stuff in [mat::SCRIPT, mat::ROOM] {
        let of =
            |side: f64| j.fore.chunks_exact(STRIDE).filter(|c| f64::from(c[13]) == stuff && f64::from(c[0]) * side > 1e-3 && (f64::from(c[2]) - 2.94).abs() > 1.6).count() as f64;
        assert!((of(1.0) / of(-1.0) - 1.0).abs() < 0.12, "{stuff}: {} to port, {} to starboard", of(1.0), of(-1.0));
    }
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
        let wings = 1.0 - 0.548 * f64::from(k) / 14.0;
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
        let ([lo, hi], [low, high]) = (there(&j, what, ALOFT).1, there(&j, what, COMING).1);
        assert_eq!([lo, hi], there(&j, what, LANDED).1, "{what:?}: in until it is opened");
        assert!(lo[0] > placed([-2.28, 0.0, 0.0])[0], "{what:?}: within its hull, {lo:?} {hi:?}");
        assert!(
            (0..3).all(|k| ((hi[k] - lo[k]) - (high[k] - low[k])).abs() < 1e-6) && (low[1] - lo[1]).abs() < 1e-6 && lo[0] - low[0] > 0.8,
            "{what:?}: as big out as in, straight out: {low:?} {high:?}"
        );
    }
    let (_, [lo, hi]) = there(&j, Moves::Frame, OPEN);
    println!("its housing out {lo:.2?} {hi:.2?}, the ground {foot:.2}, its floor {floor:.2}");
    assert!((0.1..0.35).contains(&(lo[1] - foot)) && lo[0] < -3.6 && floor - foot < 0.35, "{lo:?} {hi:?}");
    let deck = |d: &[f32]| {
        d.chunks_exact(STRIDE)
            .filter(|c| f64::from(c[13]) == mat::DECKED && c[0] < -2.0 && (f64::from(c[2]) - 2.94).abs() < 0.96)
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
        let (all, _) = there(&j, Moves::Leaf(k), [0.0, COME + 0.49 * (1.0 - COME), 0.0]);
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
/// Its hatch opens once its wings are in, and they come out once it is shut, its housing in.
#[test]
fn its_hatch_and_its_wings_wait_for_each_other() {
    assert_eq!(goes([false, true], [0.4, 0.0]), [0.0, 0.0], "still landing: shut");
    assert_eq!(goes([false, true], [0.0, 0.0]), [0.0, 1.0], "landed: it opens");
    assert_eq!(goes([true, true], [0.0, 0.7]), [0.0, 0.0], "to fly: it shuts, its wings wait");
    assert_eq!(goes([true, false], [0.0, 0.0]), [1.0, 0.0], "shut: they come out");
    assert_eq!([0.0, COME, 1.0].map(parted), [0.0, 0.0, 1.0], "its housing first, then its leaves");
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
