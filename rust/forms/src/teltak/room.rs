//! The Tel'tak's inside (docs/TELTAK_PLAN.md, T4): the hold; a wall with a door in its middle; its pod room, where the hatch is; a stair up to its cockpit, whose floor is a deck over that
//! one's. Its two sides are each other's mirror (the owner, 2026-12-27), its walls straight on by the hatch, that is cut in the one to starboard
//! (the owner, 2026-12-28). Gold walls in two tiers of signs, a ledge between them, a dark coffered ceiling, a dark polished floor. In the pictures' unit as the hull is, but for what is told in m.
use super::cockpit::cockpit;
use super::cut::holed;
use super::fit::{Fit, on};
use super::hatch;
use super::hold::hold;
use super::pod_room::pod_room;
use super::shape::{SCALE, pane_in, placed, told};
use super::{bulkhead, paint};
use crate::jumper::mesh::{Level, Mesh, add, mat, mul, sub};
use crate::jumper::{P2, V3};
use base::sums::length;

/// Its floor, one from its hatch's sill to the hold's end; the cockpit's, over it, a standing man's waist under its windshield (the owner, 2026-12-27); where that begins, fore of
/// the hatch; the stair up to it, from its first step to its last, half as wide as this; where the hold ends aft; in the unit.
pub const FLOOR: f64 = -1.80;
pub const UP: f64 = -0.50;
pub const DECK: f64 = 2.16;
pub const STAIR: P2 = [1.72, 3.30];
pub const WELL: f64 = 0.75;
pub const AFT: f64 = -4.5;
/// How high the pod room's ledge is, where its walls begin to lean: the hatch's shoulders are at that height.
pub const LEDGE: f64 = -0.65;
/// How far out its lower walls are (the owner, 2026-12-28: "overall the rooms needs to be wider, height is fine"): the pod room's, its hatch shut just within the hull behind it; the hold's.
pub const WIDE: f64 = 2.08;
pub const HOLD_WIDE: f64 = 2.12;
/// The pod room's ceiling where it is high, one from side to side: how high in its middle, how much lower for each step out.
pub const CEILING: P2 = [0.75, 0.1173];
/// How high it is over the pods and the door, level (the show's, that goes up again before them: the owner, 2026-12-28); how far along it is low, and is up again.
pub const SOFFIT: f64 = 0.076;
pub const LOW: P2 = [0.20, 0.65];
const LOWER: [P2; 4] = [[WIDE, FLOOR], [WIDE, LEDGE], [1.82, SOFFIT], [0.0, SOFFIT]];
const POD: [P2; 4] = [[WIDE, FLOOR], [WIDE, LEDGE], [1.62, 0.56], [0.0, CEILING[0]]];
/// Its section at a few places along it: how far along, its floor's edge (across, up), where its wall begins to lean, where it meets the ceiling, the ceiling's
/// middle. As far out as the hull leaves it, and its wings on their way in (the owner, 2026-12-27: "the rooms bigger (taking more of the internal space)"). Either side alike.
type Section = (f64, [P2; 4]);
const SECTIONS: [Section; 12] = [
    (AFT, HOLD),
    (bulkhead::AT - bulkhead::HALF, HOLD),
    (bulkhead::AT + bulkhead::HALF, LOWER),
    (LOW[0], LOWER),
    (LOW[1], POD),
    (DECK, [[2.02, FLOOR], [2.02, LEDGE], [1.37, 0.5893], [0.0, CEILING[0]]]),
    (DECK, [[1.952, UNDER], [1.689, -0.02], [1.37, 0.5893], [0.0, CEILING[0]]]),
    COCKPIT[0],
    COCKPIT[1],
    COCKPIT[2],
    COCKPIT[3],
    (9.0, COCKPIT[3].1),
];
/// The cockpit's, fore of where its deck begins.
const COCKPIT: [Section; 4] = [
    (2.7, [[2.00, UNDER], [1.58, -0.02], [1.08, 0.90], [0.0, 1.36]]),
    (3.3, [[1.86, UNDER], [1.48, -0.02], [1.00, 0.90], [0.0, 1.46]]),
    (4.4, [[1.62, UNDER], [1.28, -0.04], [0.945, 0.79], [0.0, 1.12]]),
    (SEATS, [[1.44, UNDER], [1.11, -0.05], [0.87, 0.76], [0.0, 0.985]]),
];
/// Where the cockpit's walls end, a hair under its floor; where its front begins.
const UNDER: f64 = UP - 0.02;
pub const SEATS: f64 = 4.95;
/// How high the hold's ledge is, where its walls begin to lean.
pub const HOLD_LEDGE: f64 = -0.65;
const HOLD: [P2; 4] = [[HOLD_WIDE, FLOOR], [HOLD_WIDE, HOLD_LEDGE], [1.20, 0.385], [0.0, 0.795]];
/// No room is shorter than this along the ship, in the unit: what is, between two of those places, is one place's two sections, or the wall's own thickness.
const SHORT: f64 = 0.12;
/// Its section anywhere along it.
pub fn section(z: f64) -> [P2; 4] {
    let all = &SECTIONS;
    let k = all.windows(2).position(|w| z <= w[1].0).unwrap_or(all.len() - 2);
    let ((from, a), (to, b)) = (all[k], all[k + 1]);
    let t = ((z - from) / (to - from)).clamp(0.0, 1.0);
    std::array::from_fn(|i| [0, 1].map(|n| a[i][n] + (b[i][n] - a[i][n]) * t))
}
/// How far from the ship's middle its walls are, so far along it and up.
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
    deck(&f);
    if level < 3 {
        pod_room(&f);
        hold(&f);
        cockpit(&f);
    }
    walls(level)
}
/// Its walls, its ceilings and its floor, the hatch's doorway cut in them.
fn walls(level: Level) -> Vec<f32> {
    let [sides, floors] = [Mesh::new(level), Mesh::new(level)];
    let (dark, script, panes) = ((paint::ROOM, mat::ROOM), (paint::GILT, mat::SCRIPT), (paint::SMOKED, mat::SMOKED));
    for side in [1.0, -1.0] {
        // (What is written on it goes on from one stretch to the next: how far along it each of its two tiers is.)
        let mut gone = [0.0; 3];
        for w in SECTIONS.windows(2).filter(|w| w[1].0 - w[0].0 > SHORT && w[1].0 <= SEATS) {
            let ((za, a), (zb, b)) = (w[0], w[1]);
            let (up, within) = (za >= DECK, middle((za + zb) / 2.0));
            let at = |s: &[P2; 4], i: usize, z: f64| on(side, [s[i][0], s[i][1], z]);
            let f = Fit { to: &sides, level };
            let (low, high) = if up { (panes, panes) } else { (script, if za == AFT { (paint::SMOKE, mat::ROOM) } else { script }) };
            for (i, paint) in [(0, low), (1, high), (2, if up { panes } else { dark })] {
                let foot = [at(&a, i, za), at(&b, i, zb)];
                f.going_on([foot[0], foot[1], at(&b, i + 1, zb), at(&a, i + 1, za)], within, paint, gone[i]);
                gone[i] += length(sub(foot[1], foot[0]));
            }
            if !up {
                let f = Fit { to: &floors, level };
                f.piece(&[on(0.0, [0.0, FLOOR, za]), on(0.0, [0.0, FLOOR, zb]), at(&b, 0, zb), at(&a, 0, za)], within, (paint::DECK, mat::DECKED));
            }
        }
    }
    // (To starboard alone: what is to port is far from it.)
    let mut all = holed(&sides.data(), &hatch::doorway(), |p| {
        let own = told([p[0], p[1], p[2]]);
        [own[2] + if p[0] < 0.0 { 0.0 } else { 1e3 }, own[1]]
    });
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
        let [out, foot] = [UP, FLOOR].map(|y| wall(DECK, y));
        let last = STAIR[1];
        f.piece(&[at(WELL, UP, DECK), at(out, UP, DECK), by(2.7), by(3.3), at(WELL, UP, last)], sky(3.0), floor);
        f.piece(&[at(0.0, UP, FRONT_FLOOR[2]), on(side, FRONT_FLOOR), on(side, TOE), by(SEATS), by(4.4), by(3.3), at(WELL, UP, last), at(0.0, UP, last)], sky(4.5), floor);
        let edge = UP - 0.09;
        // (Up behind the border too, that stands before it.)
        let front = [[WELL, FLOOR], [foot, FLOOR], [foot, LEDGE], [out, UP], [WELL, UP]];
        f.piece(&front.map(|[x, y]| at(x, y, DECK)), middle(-1.0), (paint::GILT, mat::SCRIPT));
        f.leafed([at(WELL, edge, DECK - 0.004), at(out, edge, DECK - 0.004)], [0.0, 0.09 * SCALE, 0.0], middle(-1.0));
        // (Down to under the steps: the belly goes up there.)
        f.piece(&[at(WELL, FLOOR, DECK), at(WELL, FLOOR, DECK + 0.14), at(WELL, UP - 0.2, last), at(WELL, UP, last), at(WELL, UP, DECK)], at(0.0, -1.0, 2.7), stone);
        let gold = (paint::GILT, mat::GILT);
        f.bar([at(WELL - 0.02, UP, DECK + 0.03), at(out, UP, DECK + 0.03)], [0.12, 0.022], [0.0, 1.0, 0.0], gold);
        f.bar([at(WELL + 0.03, UP, DECK - 0.015), at(WELL + 0.03, UP, last)], [0.10, 0.024], [0.0, 1.0, 0.0], gold);
        stair(f, side);
    }
}
/// How many steps the stair to the cockpit has, each as high as the others.
const STEPS: usize = 10;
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
    let at = |z: f64, out: f64, up: f64| {
        let [x, y] = section(z)[1];
        on(side, [x - out, y + up, z])
    };
    let seen = middle((a + b) / 2.0);
    f.piece(&[at(a, 0.015, 0.022), at(b, 0.015, 0.022), at(b, 0.074, 0.0), at(a, 0.074, 0.0)], [seen[0], seen[1] + 9.0, seen[2]], (paint::GILT, mat::GILT));
    f.piece(&[at(a, 0.015, -0.125), at(b, 0.015, -0.125), at(b, 0.074, -0.103), at(a, 0.074, -0.103)], [seen[0], seen[1] - 9.0, seen[2]], (mul(paint::GILT, 0.5), mat::GILT));
    let up = [0.0, 0.103 * SCALE, 0.0];
    f.leafed([at(a, 0.074, -0.103), at(b, 0.074, -0.103)], up, seen);
}
