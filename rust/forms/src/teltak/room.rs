//! The Tel'tak's inside (docs/TELTAK_PLAN.md, T4): the hold; a wall with a door in its middle; its pod room, where the hatch is; a stair up to its cockpit, whose floor is a deck over that
//! one's. Its two sides are each other's mirror (the owner, 2026-12-27). Gold walls in two tiers of signs, a ledge between them, a dark coffered ceiling, a dark polished floor. In
//! the pictures' unit as the hull is, but for what is told in m.
use super::cockpit::cockpit;
use super::cut::holed;
use super::fit::{Fit, on};
use super::hatch;
use super::hold::hold;
use super::pod_room::pod_room;
use super::shape::{SCALE, pane_in, placed, told};
use super::{bulkhead, paint};
use crate::jumper::mesh::{Level, Mesh, add, mat, mul};
use crate::jumper::{P2, V3};

/// Its floor, one from its hatch's sill to the hold's end; the cockpit's, over it, a standing man's waist under its windshield (the owner, 2026-12-27); where that begins, fore of
/// what the hatch slides back into; the stair up to it, from its first step to its last, half as wide as this; where the hold ends aft; in the unit.
pub const FLOOR: f64 = -1.80;
pub const UP: f64 = -0.60;
pub const DECK: f64 = 2.16;
pub const STAIR: P2 = [1.85, 3.23];
pub const WELL: f64 = 0.75;
pub const AFT: f64 = -4.5;
/// How high the pod room's ledge is, where its walls begin to lean: the hatch's shoulders are at that height.
pub const LEDGE: f64 = -0.65;
/// What stands out of the pod room's wall either side: to starboard what the hatch slides back into, to port the same, an alcove in it. How far from the ship's middle, from where.
pub const BY: f64 = 1.46;
pub const BESIDE: f64 = 0.06;
const POD: [P2; 4] = [[2.0, FLOOR], [2.0, LEDGE], [1.25, 0.80], [0.0, 1.0]];
const BOXED: [P2; 4] = [[BY, FLOOR], [BY, 0.394], [1.25, 0.80], [0.0, 1.0]];
/// Its section at a few places along it: how far along, its floor's edge (across, up), where its wall begins to lean, where it meets the ceiling, the ceiling's
/// middle. As far out as the hull leaves it, and its wings on their way in (the owner, 2026-12-27: "the rooms bigger (taking more of the internal space)").
const SECTIONS: [(f64, [P2; 4]); 12] = [
    (AFT, HOLD),
    (bulkhead::AT - bulkhead::HALF, HOLD),
    (bulkhead::AT + bulkhead::HALF, POD),
    (BESIDE, POD),
    (BESIDE + 0.001, BOXED),
    (DECK, BOXED),
    (DECK + 0.001, [[BY, UNDER], BOXED[1], BOXED[2], BOXED[3]]),
    (2.7, [[1.88, UNDER], [1.50, 0.03], [0.95, 0.97], [0.0, 1.45]]),
    (3.3, [[1.74, UNDER], [1.34, 0.03], [0.84, 0.97], [0.0, 1.55]]),
    (4.4, [[1.50, UNDER], [1.16, 0.0], [0.86, 0.82], [0.0, 1.18]]),
    (SEATS, [[1.36, UNDER], [1.01, -0.02], [0.83, 0.77], [0.0, 0.985]]),
    (9.0, [[1.36, UNDER], [1.01, -0.02], [0.83, 0.77], [0.0, 0.985]]),
];
/// Where the cockpit's walls end, a hair under its floor; where its front begins.
const UNDER: f64 = UP - 0.02;
pub const SEATS: f64 = 4.95;
/// How high the hold's ledge is, where its walls begin to lean.
pub const HOLD_LEDGE: f64 = -0.65;
const HOLD: [P2; 4] = [[2.05, FLOOR], [2.05, HOLD_LEDGE], [1.05, 0.60], [0.0, 1.05]];
/// How many of them the room goes through; the first of the cockpit's; those between two of one place, or in the wall's own thickness, not a room.
const THROUGH: usize = 11;
const COCKPIT: usize = 6;
const NONE: [usize; 3] = [1, 3, 5];
/// Its section anywhere along it.
pub fn section(z: f64) -> [P2; 4] {
    let k = SECTIONS.windows(2).position(|w| z <= w[1].0).unwrap_or(SECTIONS.len() - 2);
    let ((from, a), (to, b)) = (SECTIONS[k], SECTIONS[k + 1]);
    let t = ((z - from) / (to - from)).clamp(0.0, 1.0);
    std::array::from_fn(|i| [0, 1].map(|n| a[i][n] + (b[i][n] - a[i][n]) * t))
}
/// How far from the ship's middle its wall is, so far along it and up.
pub fn wall(z: f64, y: f64) -> f64 {
    let s = section(z);
    let k = if y < s[1][1] { 0 } else { 1 };
    let [a, b] = [s[k], s[k + 1]];
    a[0] + (b[0] - a[0]) * ((y - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0)
}
/// Where the front of it is, behind the windshield: how far behind that; the corners its floor ends by.
pub const BEHIND: f64 = 0.04;
const TOE: V3 = [1.0, UP, 5.9];
const FRONT_FLOOR: V3 = [0.74, UP, 6.50];

/// The middle of it, for what faces in.
pub fn middle(z: f64) -> V3 {
    placed([0.0, if z > DECK { 0.1 } else { -0.6 }, z])
}

/// All of it, both sides.
pub fn room(to: &Mesh, level: Level) -> Vec<f32> {
    let f = Fit { to, level };
    front(&f);
    bulkhead::bulkhead(&f);
    hatch::passage(&f);
    hatch::alcove(&f);
    deck(&f);
    if level < 3 {
        pod_room(&f);
        hold(&f);
        cockpit(&f);
    }
    walls(level)
}
/// Its walls, its ceilings and its floor, the hatch's doorway cut in them, and the alcove's across from it.
fn walls(level: Level) -> Vec<f32> {
    let [sides, floors] = [Mesh::new(level), Mesh::new(level)];
    let (dark, script, panes) = ((paint::ROOM, mat::ROOM), (paint::GILT, mat::SCRIPT), (paint::SMOKED, mat::SMOKED));
    for side in [1.0, -1.0] {
        for (k, w) in SECTIONS[..THROUGH].windows(2).enumerate().filter(|(k, _)| !NONE.contains(k)) {
            let ((za, a), (zb, b)) = (w[0], w[1]);
            let within = middle((za + zb) / 2.0);
            let at = |s: &[P2; 4], i: usize, z: f64| on(side, [s[i][0], s[i][1], z]);
            let f = Fit { to: &sides, level };
            let (low, high) = if k >= COCKPIT { (panes, panes) } else { (script, if k == 0 { (paint::SMOKE, mat::ROOM) } else { script }) };
            for (i, paint) in [(0, low), (1, high), (2, if k >= COCKPIT { panes } else { dark })] {
                f.bent([at(&a, i, za), at(&b, i, zb), at(&b, i + 1, zb), at(&a, i + 1, za)], within, paint);
            }
            if k < COCKPIT {
                let f = Fit { to: &floors, level };
                f.piece(&[on(0.0, [0.0, FLOOR, za]), on(0.0, [0.0, FLOOR, zb]), at(&b, 0, zb), at(&a, 0, za)], within, (paint::DECK, mat::DECKED));
            }
        }
        // (Aft, the end of what stands out of its wall.)
        let f = Fit { to: &sides, level };
        let end = |[x, y]: P2| on(side, [x, y, BESIDE]);
        f.piece(&[end(BOXED[0]), end(POD[0]), end(POD[1]), end(BOXED[1])], middle(-1.0), script);
    }
    let flat = |p: V3| told([p[0], p[1], p[2]]);
    let mut all = sides.data();
    for side in [1.0, -1.0] {
        let far = |x: f64| if x * side > 0.0 { 0.0 } else { 1e3 };
        all = holed(&all, &hatch::doorway(), |p| [flat(p)[2] + far(p[0]), flat(p)[1]]);
    }
    all.extend(floors.data());
    all
}
/// The front of it; its aft wall.
fn front(f: &Fit) {
    let dark = (paint::SMOKED, mat::SMOKED);
    for side in [1.0, -1.0] {
        let last = section(SEATS);
        let of = |k: usize| on(side, [last[k][0], last[k][1], SEATS]);
        let [head, sill, low, out] = pane_in(BEHIND).map(|p| on(side, p));
        let [over, under] = [head, sill].map(|p| [0.0, p[1], p[2]]);
        let [toe, foot, end] = [on(side, TOE), on(side, FRONT_FLOOR), on(0.0, [0.0, UP, FRONT_FLOOR[2]])];
        for c in [
            [of(3), of(2), out],
            [of(3), out, head],
            [of(3), head, over],
            [of(2), of(1), low],
            [of(2), low, out],
            [of(0), of(1), toe],
            [of(1), low, toe],
            [toe, low, foot],
            [foot, low, end],
            [low, under, end],
            [low, sill, under],
        ] {
            f.piece(&c, middle(5.4), dark);
        }
        // (The sides of the opening, from there out to the pane: nothing is seen through between them.)
        let [ring, pane] = [BEHIND, 0.004].map(|deep| pane_in(deep).map(|p| on(side, p)));
        let through = mul(pane.iter().fold([0.0; 3], |s, p| add(s, *p)), 0.25);
        for k in 0..4 {
            let j = (k + 1) % 4;
            f.piece(&[ring[k], ring[j], pane[j], pane[k]], through, dark);
        }
        // (The post between its two panes.)
        f.piece(&[over, head, sill, under], middle(5.4), (mul(paint::GILT, 0.45), mat::GILT));
        // Its aft wall: signs under the ledge, dark over it.
        let end = |x: f64, y: f64| on(side, [x, y, AFT]);
        let [foot, knee, top, mid] = HOLD;
        f.piece(&[end(0.0, FLOOR), end(foot[0], FLOOR), end(knee[0], knee[1]), end(0.0, knee[1])], middle(0.0), (paint::GILT, mat::SCRIPT));
        f.piece(&[end(0.0, knee[1]), end(knee[0], knee[1]), end(top[0], top[1]), end(0.0, mid[1])], middle(0.0), (paint::SMOKE, mat::ROOM));
    }
}
/// The cockpit's floor, as a deck over the pod room's: signs on its front either side of the stair, a border of leaves and a gold edge along its top, stone down either side of the
/// stair.
fn deck(f: &Fit) {
    let (floor, stone) = ((paint::DECK, mat::DECKED), (paint::KERB, mat::HEWN));
    let sky = |z: f64| on(0.0, [0.0, 9.0, z]);
    for side in [1.0, -1.0] {
        let at = |x: f64, y: f64, z: f64| on(side, [x, y, z]);
        let by = |z: f64| on(side, [section(z)[0][0], UP, z]);
        let last = STAIR[1];
        f.piece(&[at(WELL, UP, DECK), at(BY, UP, DECK), by(2.7), by(3.3), at(WELL, UP, last)], sky(3.0), floor);
        f.piece(&[at(0.0, UP, last), at(WELL, UP, last), by(3.3), by(4.4), by(SEATS), on(side, TOE), on(side, FRONT_FLOOR), at(0.0, UP, FRONT_FLOOR[2])], sky(4.5), floor);
        let edge = UP - 0.09;
        f.piece(&[at(WELL, FLOOR, DECK), at(BY, FLOOR, DECK), at(BY, edge, DECK), at(WELL, edge, DECK)], middle(-1.0), (paint::GILT, mat::SCRIPT));
        f.leafed([at(WELL, edge, DECK - 0.004), at(BY, edge, DECK - 0.004)], [0.0, 0.09 * SCALE, 0.0], middle(-1.0));
        // (Down to under the steps: the belly goes up there.)
        f.piece(&[at(WELL, FLOOR, DECK), at(WELL, FLOOR, DECK + 0.14), at(WELL, UP - 0.2, last), at(WELL, UP, last), at(WELL, UP, DECK)], at(0.0, -1.0, 2.7), stone);
        let gold = (paint::GILT, mat::GILT);
        f.bar([at(WELL - 0.02, UP, DECK + 0.03), at(BY, UP, DECK + 0.03)], [0.12, 0.022], [0.0, 1.0, 0.0], gold);
        f.bar([at(WELL + 0.03, UP, DECK - 0.015), at(WELL + 0.03, UP, last)], [0.10, 0.024], [0.0, 1.0, 0.0], gold);
        stair(f, side);
    }
}
/// How many steps the stair to the cockpit has, each as high as the others.
const STEPS: usize = 8;
/// Where one begins along the ship, and how high its foot is: the first one's is the pod room's floor, the last one's top the cockpit's.
fn step(k: usize) -> P2 {
    [STAIR[0] + (STAIR[1] - STAIR[0]) * k as f64 / (STEPS - 1) as f64, FLOOR + (UP - FLOOR) * k as f64 / STEPS as f64]
}
/// A floor one stands on: from where to where along the ship, from where to where out from its middle, either side alike; how high. In the unit.
pub struct Storey {
    pub along: P2,
    pub out: P2,
    pub high: f64,
}
/// All of them, from the hold's to the cockpit's: one floor to the stair's foot, its steps, what is beside it under the deck and on it, the deck. Its walls are where `section` has them.
pub fn floors() -> Vec<Storey> {
    let far = 9.0;
    let mut all = vec![Storey { along: [AFT, STAIR[0]], out: [0.0, far], high: FLOOR }, Storey { along: [STAIR[0], DECK], out: [WELL, far], high: FLOOR }];
    all.extend((0..STEPS - 1).map(|k| Storey { along: [step(k)[0], step(k + 1)[0]], out: [0.0, WELL], high: step(k + 1)[1] }));
    all.extend([Storey { along: [DECK, STAIR[1]], out: [WELL, far], high: UP }, Storey { along: [STAIR[1], FRONT_FLOOR[2]], out: [0.0, far], high: UP }]);
    all
}
/// Half of it: of plain stone, their edges cut off.
fn stair(f: &Fit, side: f64) {
    let (stone, bright) = ((paint::KERB, mat::HEWN), (mul(paint::KERB, 1.2), mat::HEWN));
    let (cut, sky) = (0.02, on(0.0, [0.0, 9.0, STAIR[1]]));
    for k in 0..STEPS {
        let ([z, foot], [to, top]) = (step(k), step(k + 1));
        let across = |y: f64, z: f64| [0.0, WELL].map(|x| on(side, [x, y, z]));
        let ([a, b], [c, d]) = (across(foot, z - cut), across(top - cut, z - cut));
        f.piece(&[a, b, d, c], middle(0.0), stone);
        let ([e, g], end) = (across(top + 0.002, z), if k + 1 < STEPS { to } else { z + 0.03 });
        f.piece(&[c, d, g, e], sky, bright);
        let [h, i] = across(top + 0.002, end);
        f.piece(&[e, g, i, h], sky, stone);
        // (Those before the deck, seen from beside them.)
        if z < DECK {
            let at = |y: f64, z: f64| on(side, [WELL, y, z]);
            f.piece(&[at(foot, z - cut), at(foot, DECK), at(top, DECK), at(top, z - cut)], on(side, [9.0, foot, z]), stone);
        }
    }
}
/// The ledge between a wall's two tiers, from one place along the ship to another: a border of leaves over a rounded rail.
pub fn ledge(f: &Fit, side: f64, [a, b]: P2) {
    let boxed = a > BESIDE && b < DECK;
    let at = |z: f64, out: f64, up: f64| {
        let [x, y] = if boxed { [BY, LEDGE] } else { section(z)[1] };
        on(side, [x - out, y + up, z])
    };
    let seen = middle((a + b) / 2.0);
    f.piece(&[at(a, 0.015, 0.022), at(b, 0.015, 0.022), at(b, 0.074, 0.0), at(a, 0.074, 0.0)], [seen[0], seen[1] + 9.0, seen[2]], (paint::GILT, mat::GILT));
    f.piece(&[at(a, 0.015, -0.125), at(b, 0.015, -0.125), at(b, 0.074, -0.103), at(a, 0.074, -0.103)], [seen[0], seen[1] - 9.0, seen[2]], (mul(paint::GILT, 0.5), mat::GILT));
    let up = [0.0, 0.103 * SCALE, 0.0];
    f.leafed([at(a, 0.074, -0.103), at(b, 0.074, -0.103)], up, seen);
}
