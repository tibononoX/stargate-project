//! The Tel'tak's hatch, to starboard: a housing that comes straight out of the bay the panels leave, six-sided, narrow at its face and wide by the hull, its raked sides gold-brown in steel
//! trims, as big a way in as it is shut (the owner, 2026-12-27); gold leaves shut it, that meet in an X at its shoulders' height and go into its walls. It is in two, the fore half sliding out
//! of the sleeve behind it as a wing's does: shut, both are between the bay's wall and the room's, that goes straight on by it, the doorway cut in it (the owner, 2026-12-28: "The door
//! shouldn't be that much displaced INSIDE"; "the inside shape should match the wall"). One floor all along, the rooms' own, with no step. It is out only as it is open (`moves.rs`); told as
//! it is out, shut. Its shape and its leaves by S05E17, 30:11 to 30:18 (docs/TELTAK_PLAN.md). In the unit: along the ship, then up.
use super::bay::{BACK, back_at};
use super::fit::{Fit, on};
use super::paint;
use super::room::{DECK, FLOOR, LEDGE, wall};
use super::shape::{SCALE, placed};
use crate::jumper::mesh::{Level, Mesh, add, cross, mat, mul, sub, unit};
use crate::jumper::pods::Place;
use crate::jumper::pods::places::after;
use crate::jumper::relief::keep_side;
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use base::sums::atan2;

/// How far along the ship its middle is; its outlines, each its half widths there and its heights: its top, its shoulders, its foot. Its face's, and what is within the steel
/// round that; what one goes in by, 2 m high and as wide at its shoulders (the owner, 2026-12-27: "a bit bigger"; its head as high over the ground as the show's), its sill the rooms' floor; its own by the hull.
pub const MIDDLE: f64 = 1.08;
const FACE: [P2; 3] = [[0.392, 0.032], [0.895, -0.496], [0.649, -1.825]];
const INNER: [P2; 3] = [[0.358, 0.002], [0.828, -0.505], [0.593, -1.812]];
pub(super) const WITHIN: [P2; 3] = [[0.325, -0.020], [0.772, LEDGE], [0.526, FLOOR]];
const REAR: [P2; 3] = [[0.448, 0.032], [1.063, -0.51], [0.828, -1.825]];
/// How far out its face stands, up to its shoulders; how far back that leans over them, by its top, as the room's wall does and the hull it is shut under.
pub const OUT: f64 = 2.62;
const LEAN: f64 = 0.27;
/// How long its fore half is, and the sleeve that slides out of; how much of the one is in the other when it is out; all of it then: its back is a hair within the bay's wall.
const LONG: f64 = 0.25;
const SLEEVE: f64 = 0.247;
const LAPS: f64 = 0.012;
const FULL: f64 = LONG + SLEEVE - LAPS;
/// How far in its fore half slides, and the sleeve, that it draws out by its last share: its face is then under the panels as they shut, both their backs clear of the room's wall.
pub const SLIDES: f64 = 0.35;
pub const DRAWS: f64 = 0.10;
/// How far out of the fore half's sides the sleeve's are, within and without; how far out of them the lip round its back is, that draws the sleeve.
const ROUND_IT: P2 = [0.003, 0.014];
const LIP: f64 = 0.008;
/// How wide the plate is that its floor goes on by behind it, by half, from its fore half over the sleeve's; how much lower than its floor that is, and how thick.
const PLATE: f64 = 0.716;
const PLATE_LOW: P2 = [0.0075, 0.008];
/// How deep behind its face its gold post is, and the slot its leaves go into ends; the middle of its side leaves and half their thickness, then those of the others.
const POST: f64 = 0.07;
const SLOT: f64 = 0.19;
const SIDES: P2 = [0.102, 0.026];
const WEDGES: P2 = [0.158, 0.020];
/// Its raked sides: how wide each steel trim is; the share of them the steel by its foot takes; how deep their panels lie, in the unit.
const TRIM: f64 = 0.036;
const BOOT: f64 = 0.10;
const SUNK: f64 = 0.018;
/// Where its leaves meet, along the ship and up.
const MEET: P2 = [MIDDLE, WITHIN[1][1]];
/// How much wider than its way in the passage is, and the sleeve's own round that, and the slot in the fore half's back that both go into; how far out both end, the hatch in; how much
/// lower the passage's floor is, under the hatch's; how far into the room its end stands out of the wall; how much wider than the sleeve the hole in the bay's wall is.
const ROUND: [f64; 3] = [0.012, 0.022, 0.032];
const ENDS: f64 = 2.135;
const UNDER: f64 = 0.004;
const PROUD: f64 = 0.012;
const CLEAR: f64 = 0.005;
/// How far out of the rooms' wall the pocket it slides back into ends.
const POCKET: P2 = [0.03, 0.05];
/// How many strips a half of its bottom leaf is of; how thick each is, by half; how far each goes on behind the next.
const STRIPS: usize = 5;
const STRIP: f64 = 0.0045;
const LAPPED: f64 = 0.008;
/// How far down the middle of the bottom one a side leaf goes on behind it, within, from where they all meet.
const FLANGE: f64 = 0.24;
/// How many ribs its walls have within; how many slats its leaves: a side one over its shoulders and under them, a half of the top one, of the bottom one (as many a strip of it). At each level.
const RIBS: [usize; 4] = [12, 8, 3, 1];
const SLATS: [[usize; 4]; 4] = [[7, 13, 6, 10], [5, 8, 4, 5], [0; 4], [0; 4]];

/// Six corners from three half widths and heights: anticlockwise as seen with the ship's nose to the right, from the foot's fore one.
fn six([top, mid, foot]: [P2; 3]) -> [P2; 6] {
    [[foot[0], foot[1]], [mid[0], mid[1]], [top[0], top[1]], [-top[0], top[1]], [-mid[0], mid[1]], [-foot[0], foot[1]]].map(|[z, y]| [MIDDLE + z, y])
}
/// The hole in the bay's wall, and the one in the room's.
pub fn opening() -> [P2; 6] {
    grown(six(REAR), ROUND_IT[1] + CLEAR)
}
pub fn doorway() -> [P2; 6] {
    way_in(ROUND[0])
}
/// Its way in, so much wider: its shoulders at the ledge's height yet, its foot on the floor.
fn way_in(by: f64) -> [P2; 6] {
    let mut ring = grown(six(WITHIN), by);
    for (k, y) in [(0, FLOOR), (1, LEDGE), (4, LEDGE), (5, FLOOR)] {
        ring[k][1] = y;
    }
    ring
}
fn at(x: f64, [z, y]: P2) -> V3 {
    on(-1.0, [x, y, z])
}
fn between(a: V3, b: V3, t: f64) -> V3 {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}
/// How far back what stands upright under its shoulders leans, so high up.
fn leans(y: f64) -> f64 {
    let [top, mid, _] = FACE;
    LEAN * ((y - mid[1]) / (top[1] - mid[1])).max(0.0)
}
/// How far out its face is, so high up; an outline standing so far behind it.
fn out_at(y: f64) -> f64 {
    OUT - leans(y)
}
/// Its raked sides so far behind its face, so much wider.
fn rake(deep: f64, by: f64) -> [V3; 6] {
    let (from, to) = (six(FACE), six(REAR));
    let mut ring = grown(std::array::from_fn(|k| [0, 1].map(|n| from[k][n] + (to[k][n] - from[k][n]) * deep / FULL)), by);
    for k in [0, 5] {
        ring[k][1] = FACE[2][1];
    }
    behind(ring, deep)
}
/// Its face's own outline, that so far out: its foot and its shoulder fore, its top, then aft the other way about.
pub(super) fn face(out: f64) -> [V3; 6] {
    behind(six(FACE), OUT - out)
}
fn behind(ring: [P2; 6], deep: f64) -> [V3; 6] {
    ring.map(|q| at(out_at(q[1]) - deep, q))
}
/// What a wall is painted with, one rib and the next.
type Ribbed = [(V3, f64); 2];
/// Walls from one ring of six places to another, ribbed, seen from their middle: each as `cols` says, by its first corner; none where it says so.
fn tube(f: &Fit, [from, to]: [&[V3; 6]; 2], ribs: usize, cols: impl Fn(usize) -> Option<Ribbed>) {
    let mid = |ring: &[V3; 6]| ring.iter().fold([0.0; 3], |s, p| add(s, mul(*p, 1.0 / 6.0)));
    let heart = between(mid(from), mid(to), 0.5);
    for (k, col) in (0..6).filter_map(|k| Some((k, cols(k)?))) {
        let j = (k + 1) % 6;
        for r in 0..ribs {
            let [a, b] = [r as f64 / ribs as f64, (r + 1) as f64 / ribs as f64];
            f.bent([between(from[k], to[k], a), between(from[j], to[j], a), between(from[j], to[j], b), between(from[k], to[k], b)], heart, col[r % 2]);
        }
    }
}
/// Six corners, each so much further from their middle.
fn grown(ring: [P2; 6], by: f64) -> [P2; 6] {
    let heart = ring.iter().fold([0.0; 2], |s, q| [0, 1].map(|k| s[k] + q[k] / 6.0));
    ring.map(|q| {
        let far = (q[0] - heart[0]).hypot(q[1] - heart[1]);
        [0, 1].map(|k| q[k] + (q[k] - heart[k]) / far * by)
    })
}
/// Slats of a wall within, one and the next: of steel, of gold.
fn steel() -> Ribbed {
    [0.40, 0.17].map(|tone| (mul(paint::STEEL, tone), mat::STEEL))
}
fn gilt() -> Ribbed {
    [1.0, 0.35].map(|tone| (mul(paint::GILT, tone), mat::GILT))
}
/// The passage from the room's wall into the hatch's housing, slatted in steel over its shoulders, in gold under them, a lamp in its top, the floor going on through it.
pub fn passage(f: &Fit) {
    let hole = doorway();
    let on_wall = |q: P2, out: f64| at(wall(q[0], q[1]) - out, q);
    let inner = hole.map(|q| on_wall(q, PROUD));
    let outer = hole.map(|q| at(ENDS - leans(q[1]), q));
    tube(f, [&inner, &outer], RIBS[f.level].min(2), slats);
    let lamp =
        [[0.22, 0.30], [0.78, 0.30], [0.78, 0.85], [0.22, 0.85]].map(|[s, t]| add(between(between(inner[2], inner[3], s), between(outer[2], outer[3], s), t), [0.0, -0.012, 0.0]));
    f.board(&lamp, at(BACK, [MIDDLE, -1.0]), (paint::LIT, mat::LIT));
    let floor = |z: f64, x: f64| at(x, [z, FLOOR - UNDER]);
    let ends = [hole[0][0], hole[5][0]];
    let [near, far] = [ends.map(|z| floor(z, wall(z, FLOOR) - 0.03)), ends.map(|z| floor(z, ENDS))];
    f.piece(&[near[0], near[1], far[1], far[0]], at(BACK, [MIDDLE, 4.0]), (paint::DECK, mat::DECKED));
    // (A steel edge round its end, on the room's wall, whose lean it follows.)
    let rim = way_in(ROUND[0] + 0.035);
    for k in 0..5 {
        let c = [inner[k], inner[k + 1], on_wall(rim[k + 1], 0.004), on_wall(rim[k], 0.004)];
        f.bent(c, at(0.0, [MIDDLE, -0.8]), (mul(paint::STEEL, 0.6), mat::STEEL));
    }
}
/// What the walls within are slatted with: steel over the shoulders, gold under them; not its floor.
fn slats(k: usize) -> Option<Ribbed> {
    (k < 5).then(|| if (1..4).contains(&k) { steel() } else { gilt() })
}
/// The dark pocket round the passage that the housing slides back into: of its outside, seen round it while that is in.
pub fn pocket(f: &Fit) {
    let (hole, round, dark) = (doorway(), opening(), (paint::DARK, mat::GAP));
    let mouth = round.map(|q| at(back_at(q[1]), q));
    // (Its fore corners go a hair past the deck's edge, the pod room's wall yet. By the doorstep it ends under the passage's floor: level with the room's, it stood over that as a bright line.)
    let hole = hole.map(|q| if q[1] > FLOOR { q } else { [q[0], q[1] - 3.0 * UNDER] });
    let [back, inner] = [round, hole].map(|ring| ring.map(|q| at(wall(q[0].min(DECK - 1e-3), q[1]) + POCKET[usize::from(q[1] > LEDGE + 0.1)], q)));
    tube(f, [&back, &mouth], 1, |_| Some([dark; 2]));
    for k in 0..6 {
        let j = (k + 1) % 6;
        f.piece(&[back[k], back[j], inner[j], inner[k]], at(9.0, [MIDDLE, -1.0]), dark);
    }
}
/// Its housing's fore half: its raked sides, a steel frame round its face, a gold post within that, the dark slot its leaves go into, its walls of gold slats; the lip round its back; the
/// plate its floor goes on by over the sleeve's.
pub fn frame(level: Level) -> Vec<f32> {
    let to = Mesh::new(level);
    let f = Fit { to: &to, level };
    raked(&f, [0.0, LONG], 0.0);
    opener(&f);
    let (inner, within) = (six(INNER), six(WITHIN));
    let [face, inner, post, edge, slot] = [rake(0.0, 0.0), behind(inner, 0.0), behind(inner, POST), behind(within, POST), behind(within, SLOT)];
    let (far, near) = (at(OUT + 5.0, [MIDDLE, -1.0]), at(0.0, [MIDDLE, -1.0]));
    let [back, lip] = [0.0, LIP].map(|by| rake(LONG, by));
    let [end, hollow] = [within, way_in(ROUND[2])].map(|of| behind(of, LONG));
    for k in 0..6 {
        let j = (k + 1) % 6;
        f.piece(&[face[k], face[j], inner[j], inner[k]], far, (paint::PALE, mat::STONE));
        f.piece(&[post[k], post[j], edge[j], edge[k]], far, (paint::LEAF, mat::BRASS));
        f.piece(&[lip[k], lip[j], hollow[j], hollow[k]], near, (mul(paint::STEEL, 0.6), mat::STEEL));
    }
    // (Under it: it stands a hand off the ground.)
    let below = at(2.5, [MIDDLE, -9.0]);
    f.piece(&[face[5], face[0], back[0], back[5]], below, (mul(paint::PALE, 0.55), mat::STONE));
    tube(&f, [&inner, &post], 1, |_| Some([(mul(paint::PALE, 0.45), mat::STONE); 2]));
    tube(&f, [&edge, &slot], 1, |_| Some([(paint::DARK, mat::ROOM); 2]));
    tube(&f, [&slot, &end], RIBS[level].div_ceil(3), |k| Some(if k == 5 { [(paint::DECK, mat::DECKED); 2] } else { gilt() }));
    // (In, that plate is under the passage's floor and the room's.)
    let plate = |down: f64| [[PLATE, LONG - 0.02], [-PLATE, LONG - 0.02], [-PLATE, LONG + 0.28], [PLATE, LONG + 0.28]].map(|[z, deep]| at(OUT - deep, [MIDDLE + z, FLOOR - down]));
    let [over, under] = [PLATE_LOW[0], PLATE_LOW[0] + PLATE_LOW[1]].map(plate);
    f.piece(&over, at(2.5, [MIDDLE, 9.0]), (paint::DECK, mat::DECKED));
    f.piece(&under, below, (paint::DARK, mat::GAP));
    to.data()
}
/// The sleeve its fore half slides out of: the same raked sides, a steel rim round its mouth, slatted within, its back round the passage, that it slides along.
pub fn sleeve(level: Level) -> Vec<f32> {
    let to = Mesh::new(level);
    let f = Fit { to: &to, level };
    let ends = [LONG - LAPS, FULL];
    raked(&f, ends, ROUND_IT[1]);
    let ([mouth, back], [rim, far]) = (ends.map(|deep| rake(deep, ROUND_IT[0])), ends.map(|deep| rake(deep, ROUND_IT[1])));
    let out = at(OUT + 5.0, [MIDDLE, -1.0]);
    let [round, along] = [FULL, FULL - (ENDS - OUT + FULL) - 0.085].map(|deep| behind(way_in(ROUND[1]), deep));
    for k in 0..5 {
        f.piece(&[rim[k], rim[k + 1], mouth[k + 1], mouth[k]], out, (paint::PALE, mat::STONE));
        f.piece(&[back[k], back[k + 1], round[k + 1], round[k]], out, (mul(paint::STEEL, 0.3), mat::STEEL));
    }
    tube(&f, [&mouth, &back], RIBS[level].div_ceil(2), |k| (k < 5).then(steel));
    tube(&f, [&round, &along], 1, slats);
    // (Its bottom, a hair under its fore half's.)
    let low = [rim[0], rim[5], far[5], far[0]].map(|p| add(p, [0.0, -0.005 * SCALE, 0.0]));
    f.piece(&low, at(2.5, [MIDDLE, 9.0]), (mul(paint::STEEL, 0.3), mat::STEEL));
    f.piece(&low, at(2.5, [MIDDLE, -9.0]), (mul(paint::PALE, 0.55), mat::STONE));
    to.data()
}
/// Raked sides from so far behind its face to so far, so much wider than its own: a steel trim along either end of each, steel by the ground, a plain panel let in between.
fn raked(f: &Fit, ends: P2, wider: f64) {
    let rings = [0.0, SUNK].map(|by| ends.map(|deep| rake(deep, wider - by)));
    let trim = TRIM / (ends[1] - ends[0]);
    // (A place of the side after a corner, on it or on its panel: so much of the way to the next corner, so much of the way back.)
    let place = |deep: usize, k: usize, [s, t]: P2| {
        let [face, rear] = rings[deep].map(|r| between(r[k], r[k + 1], s));
        between(face, rear, t)
    };
    let heart = at(2.5, [MIDDLE, -1.0]);
    let square = |deep: usize, k: usize, [a, b]: P2, [c, d]: P2, paint: (V3, f64)| {
        let all = [[a, c], [b, c], [b, d], [a, d]].map(|q| place(deep, k, q));
        f.plate(all, between(heart, between(all[0], all[2], 0.5), 3.0), paint);
    };
    let (steel, panel) = ((paint::PALE, mat::STONE), (paint::BRASS, mat::BRASS));
    for k in 0..5 {
        if f.level > 1 {
            square(0, k, [0.0, 1.0], [0.0, 1.0], panel);
            continue;
        }
        let mid = [trim, 1.0 - trim];
        for t in [[0.0, trim], [1.0 - trim, 1.0]] {
            square(0, k, [0.0, 1.0], t, steel);
        }
        let long = [if k == 0 { BOOT } else { 0.0 }, if k == 4 { 1.0 - BOOT } else { 1.0 }];
        square(1, k, long, mid, panel);
        // (The edges of what it is let into.)
        let over = between(heart, place(1, k, [0.5; 2]), 1.5);
        let edge = |ends: [P2; 2]| f.bent([place(0, k, ends[0]), place(0, k, ends[1]), place(1, k, ends[1]), place(1, k, ends[0])], over, (mul(paint::PALE, 0.4), mat::STONE));
        for t in mid {
            edge([[long[0], t], [long[1], t]]);
        }
        if let Some((foot, at)) = [([0.0, BOOT], BOOT), ([1.0 - BOOT, 1.0], 1.0 - BOOT)].get(k / 4).filter(|_| k % 4 == 0) {
            square(0, k, *foot, mid, (mul(paint::PALE, 0.55), mat::STONE));
            edge([[*at, mid[0]], [*at, mid[1]]]);
        }
    }
}
/// The plate that opens it, on its fore side under its shoulder: two signs side by side on it, upright, each a stem with a head.
fn opener(f: &Fit) {
    if f.level > 1 {
        return;
    }
    // (So much of the way up that side, then back along it.)
    let [face, back] = [0.0, LONG].map(|deep| rake(deep, -SUNK));
    let on = |[a, b]: P2| {
        let (s, t) = (0.78 + 0.14 * a, 0.18 + 0.64 * b);
        between(between(face[0], face[1], s), between(back[0], back[1], s), t)
    };
    let n = unit(cross(sub(on([1.0, 0.0]), on([0.0; 2])), sub(on([0.0, 1.0]), on([0.0; 2]))));
    let n = if n[2] < 0.0 { mul(n, -1.0) } else { n };
    let laid = |[a, b]: P2, [c, d]: P2, over: f64, tone: f64| {
        let all = [[a, c], [b, c], [b, d], [a, d]].map(|q| add(on(q), mul(n, over)));
        f.plate(all, add(all[0], n), (mul(paint::LEAF, tone), mat::BRASS));
    };
    laid([0.0, 1.0], [0.0, 1.0], 0.010, 0.85);
    laid([0.09, 0.91], [0.08, 0.92], 0.014, 0.40);
    for t in [0.18, 0.58] {
        laid([0.18, 0.74], [t + 0.08, t + 0.16], 0.022, 1.05);
        laid([0.74, 0.84], [t, t + 0.24], 0.022, 1.05);
        laid([0.18, 0.27], [t, t + 0.24], 0.022, 1.05);
    }
}
/// How far from its middle the edge of its way in is, so high up.
fn edge(y: f64) -> f64 {
    let [top, mid, foot] = WITHIN;
    let end = if y > mid[1] { top } else { foot };
    mid[0] + (end[0] - mid[0]) * (y - mid[1]) / (end[1] - mid[1])
}
/// Which its leaves' parts are, the aft one of each two first: the halves of the top one, of a side one what is over its shoulders and what is under them, the strips of the bottom
/// one's halves, from its middle out.
pub const PARTS: usize = 6 + 2 * STRIPS;
/// Drawn along the ship onto the edge of the way in as that slopes, over the shoulders or under them, so much of its way: a hair past it at the end, in the housing's wall.
fn drawn_in(side: f64, over: bool, gone: f64) -> Place {
    let (y, far) = (MEET[1], if over { WITHIN[0][1] } else { WITHIN[2][1] });
    let slope = side * (edge(far) - edge(y)) / (far - y);
    let gone = 0.995 * gone;
    sloped(1.0 - gone, gone * slope, gone * (MIDDLE + side * (edge(y) + 0.02) - slope * y))
}
/// Along the ship so much as it was, so much by how high it is, so much more; in the unit.
fn sloped(kept: f64, by: f64, more: f64) -> Place {
    // (Told in metres of the ship's own frame: what a place of the unit's becomes there, taken back out.)
    let [_, y0, z0] = placed([0.0; 3]);
    Place { x: [1.0, 0.0, 0.0], y: [0.0, 1.0, by], z: [0.0, 0.0, kept], at: [0.0, 0.0, more * SCALE + z0 - kept * z0 - by * y0] }
}
/// Where a part of its leaves is, once those of the top and the bottom have parted so far and the side ones are drawn in so far. A half of the top one turns about where they all
/// meet onto the side one by it, then goes with that; each strip of a bottom one goes aside until it is in the wall, where it leans as that does, the outer ones the first there.
pub fn leaf_at(k: usize, [parted, aside]: P2) -> Place {
    let side = if k.is_multiple_of(2) { -1.0 } else { 1.0 };
    let turned = |turn: f64| {
        let ([_, y, z], (s, c)) = (placed([0.0, MEET[1], MEET[0]]), (sin(turn), cos(turn)));
        // (In the plane it leans in: further in as it is higher.)
        let lean = LEAN / (FACE[0][1] - FACE[1][1]);
        Place { x: [1.0, 0.0, 0.0], y: [lean * (c - 1.0), c, s], z: [-lean * s, -s, c], at: [lean * (y - c * y + s * z), y - c * y + s * z, z - s * y - c * z] }
    };
    match k {
        0 | 1 => after(&drawn_in(side, true, aside), &turned(side * parted * atan2(WITHIN[0][0], WITHIN[0][1] - MEET[1]))),
        2 | 3 => drawn_in(side, true, aside),
        4 | 5 => drawn_in(side, false, aside),
        _ => {
            // (All go as fast as the inmost one, that has the longest way.)
            let (from, wide) = ((k - 6) / 2, WITHIN[2][0] / STRIPS as f64);
            let way = |n: usize| edge(FLOOR) + 0.006 - wide * n as f64;
            let gone = parted * way(0) / way(from);
            let gone = gone.min(1.0);
            let slope = side * (edge(FLOOR) - edge(MEET[1])) / (FLOOR - MEET[1]);
            sloped(1.0, gone * slope, gone * (side * way(from) - slope * FLOOR))
        }
    }
}
/// Its leaves, shut, as the parts they move in. Seen from both their sides: slats on a dark plate, upright on the top one and the bottom one, level on the sides, whose edges
/// along the X are plain and stand before the others.
pub fn leaves(level: Level) -> [Vec<f32>; PARTS] {
    let [fore_foot, fore, fore_top, aft_top, aft, aft_foot] = six(WITHIN);
    let [tops, sides, feet] = [[aft_top, fore_top], [aft, fore], [aft_foot, fore_foot]];
    let many = SLATS[level];
    std::array::from_fn(|k| {
        let to = Mesh::new(level);
        let f = Fit { to: &to, level };
        let s = k % 2;
        let half = [MEET, feet[s], [MIDDLE, feet[s][1]]];
        match k {
            0 | 1 => part(&f, &[MEET, tops[s], [MIDDLE, tops[s][1]]], (WEDGES, true, many[2])),
            2 | 3 => part(&f, &[sides[s], tops[s], MEET], (SIDES, false, many[0])),
            4 | 5 => part(&f, &[sides[s], feet[s], MEET], (SIDES, false, many[1])),
            _ => {
                // (Each a little behind the one outboard of it, that it slides in behind, and laps over by a hair as they are shut.)
                let (n, wide) = ((k - 6) / 2, WITHIN[2][0] / STRIPS as f64);
                let out = |q: P2| (q[0] - MIDDLE).abs();
                let [a, b] = [n, n + 1].map(|n| wide * n as f64);
                let strip = keep_side(&keep_side(&half, |q| out(q) - a), |q| b + LAPPED - out(q));
                let deep = WEDGES[0] + 0.011 * (1.5 - n as f64);
                part(&f, &strip, ([deep, STRIP], true, many[3] / STRIPS));
            }
        }
        to.data()
    })
}
/// One flat part of a leaf: how deep its middle is, half how thick it is, whether its slats stand upright, how many. Its edges are all
/// shut: by an open one, one saw into it and out through its other side, whose back is not drawn.
fn part(f: &Fit, all: &[P2], ([deep, half], upright, many): (P2, bool, usize)) {
    let put = |out: f64, q: P2| at(out_at(q[1]) - deep + out, q);
    let axis = usize::from(!upright);
    let (lo, hi) = all.iter().fold((f64::MAX, f64::MIN), |(a, b), q| (a.min(q[axis]), b.max(q[axis])));
    // (How far its plate lies behind its slats' feet.)
    let thin = 0.5 * half.min(0.024);
    let low = all.iter().any(|q| q[1] < MEET[1] - 0.01);
    for out in [1.0, -1.0] {
        let seen = at(OUT + 5.0 * out, [MIDDLE, -1.0]);
        let gold = if out > 0.0 { (paint::LEAF, mat::BRASS) } else { (paint::GILT, mat::GILT) };
        // (The bottom one is darker: under the shoulders, its slats close together.)
        let tone = if upright && low { 0.6 } else { 1.0 };
        let plate = mul(gold.0, tone * if many > 0 { 0.22 } else { 0.8 });
        f.piece(&all.iter().map(|q| put(out * (half - thin), *q)).collect::<Vec<_>>(), seen, (plate, gold.1));
        // Each slat leans out to its foot.
        for n in 0..many {
            let [a, b] = [0.10, 0.90].map(|t| lo + (hi - lo) * (n as f64 + t) / many as f64);
            let c = keep_side(&keep_side(all, |q| q[axis] - a), |q| b - q[axis]);
            if c.len() > 2 {
                let lean = |q: P2| out * (half - 0.7 * thin + thin * (b - q[axis]) / (b - a));
                f.board(&c.iter().map(|q| put(lean(*q), *q)).collect::<Vec<_>>(), seen, (mul(gold.0, tone), gold.1));
            }
        }
        // The plain strip along the X, on a side leaf.
        if !upright && f.level < 2 {
            f.bar([all[1], all[2]].map(|q| put(out * (half - 0.01), q)), [0.075, 0.018], [-out, 0.0, 0.0], gold);
        }
    }
    // (A flange along it too under the shoulders, within, behind what it lies along, down from where they all meet: the bottom one's inmost strips are farther in than that strip hides
    // aslant.)
    if !upright && low {
        let on = |q: P2| put(0.004 - half, q);
        f.piece(&[on(all[1]), on(all[2]), on([MEET[0], MEET[1] - FLANGE])], at(0.0, all[1]), (mul(paint::GILT, 0.16), mat::GILT));
    }
    if f.level < 3 {
        let middle = mul(all.iter().fold([0.0; 3], |s, q| add(s, put(0.0, *q))), 1.0 / all.len() as f64);
        for (k, a) in all.iter().enumerate() {
            let b = &all[(k + 1) % all.len()];
            let mid = between(put(0.0, *a), put(0.0, *b), 0.5);
            f.bent([put(half, *a), put(half, *b), put(-half, *b), put(-half, *a)], add(mid, sub(mid, middle)), (mul(paint::LEAF, 0.16), mat::BRASS));
        }
    }
}
