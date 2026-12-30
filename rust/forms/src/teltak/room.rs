//! The Tel'tak's inside (docs/TELTAK_PLAN.md, T4): the hold; a wall with a door in its middle; its pod room, where the hatch is; a stair up to its cockpit, whose floor is a deck over that
//! one's. Its two sides are each other's mirror (the owner, 2026-12-27), its walls straight on by the hatch, that is cut in the one to starboard
//! (the owner, 2026-12-28). Gold walls in two tiers of signs, a ledge between them, a dark coffered ceiling, a dark polished floor. In the pictures' unit as the hull is, but for what is told in m.
use super::cockpit::cockpit;
use super::cut::holed;
use super::fit::{Fit, on};
use super::hatch;
use super::hold::hold;
use super::pod_room::pod_room;
use super::shape::{LET_IN, SCALE, pane_in, placed, told};
use super::{bulkhead, paint};
use crate::jumper::mesh::{Level, Mesh, add, mat, mul, sub};
use crate::jumper::{P2, V3};
use base::sums::length;

/// Its floor, one from its hatch's sill to the hold's end, a step over the ground; the cockpit's, one step over it (the owner, 2026-12-28: "keeping one step to get in through the hatch, then one
/// step inside for the flight deck"); where the cockpit's walls begin, fore of the hatch; where its deck does, by the console's end ("the step to get to the flight deck should be much further
/// away"); where the hold ends aft; in the unit.
pub const FLOOR: f64 = -1.80;
pub const UP: f64 = -1.632;
pub const DECK: f64 = 2.16;
pub const STEP: f64 = 4.56;
pub const AFT: f64 = -4.5;
/// How high the pod room's ledge is, where its walls begin to lean: the hatch's shoulders are at that height.
pub const LEDGE: f64 = -0.51;
/// How far out its lower walls are (the owner, 2026-12-28: "overall the rooms needs to be wider, height is fine"): the pod room's, its hatch shut just within the hull behind it; the hold's.
pub const WIDE: f64 = 2.08;
pub const HOLD_WIDE: f64 = 2.08;
/// The pod room's ceiling where it is high, one from side to side: how high in its middle, how much lower for each step out.
pub const CEILING: P2 = [0.75, 0.15];
/// How high it is over the pods and the door, level (the show's, that goes up again before them: the owner, 2026-12-28); how far along it is low, and is up again.
pub const SOFFIT: f64 = 0.14;
pub const LOW: P2 = [0.20, 0.65];
/// How far out its walls are where that goes up, where it is up, and by the deck: in one straight line from the first, nearer as the hull is.
const NARROWS: [f64; 3] = [2.006, 1.977, 1.88];
/// Its section at a few places along it: how far along, its floor's edge (across, up), where its wall begins to lean, where it meets the ceiling, the ceiling's
/// middle. As far out as the hull leaves it, and its wings on their way in (the owner, 2026-12-27: "the rooms bigger (taking more of the internal space)"). Either side alike.
type Section = (f64, [P2; 4]);
const SECTIONS: [Section; 12] = [
    (AFT, HOLD),
    (bulkhead::AT - bulkhead::BACK, HOLD),
    (bulkhead::AT + bulkhead::HALF, [[WIDE, FLOOR], [WIDE, LEDGE], [1.80, SOFFIT], [0.0, SOFFIT]]),
    (LOW[0], [[NARROWS[0], FLOOR], [NARROWS[0], LEDGE], [1.72, SOFFIT], [0.0, SOFFIT]]),
    (LOW[1], [[NARROWS[1], FLOOR], [NARROWS[1], LEDGE], [1.28, 0.558], [0.0, CEILING[0]]]),
    (DECK, [[NARROWS[2], FLOOR], [NARROWS[2], LEDGE], [1.18, 0.573], [0.0, CEILING[0]]]),
    (DECK, [[1.84, UNDER], [1.62, -0.65], [1.18, 0.573], [0.0, CEILING[0]]]),
    COCKPIT[0],
    COCKPIT[1],
    COCKPIT[2],
    COCKPIT[3],
    (9.0, COCKPIT[3].1),
];
/// The cockpit's, fore of where its deck begins.
const COCKPIT: [Section; 4] = [
    (2.7, [[1.84, UNDER], [1.58, -0.723], [0.92, 0.197], [0.0, 0.657]]),
    (3.3, [[1.84, UNDER], [1.48, -0.765], [0.86, 0.155], [0.0, 0.715]]),
    (4.4, [[1.80, UNDER], [1.34, -0.862], [0.845, -0.032], [0.0, 0.298]]),
    (SEATS, [[1.64, UNDER], [1.13, -0.911], [0.85, -0.101], [0.0, 0.124]]),
];
/// How far out its floor goes before the step, from where its walls begin to there: the hull is nearer so low, and its walls' foot goes in to it.
const SKIRT: P2 = [1.74, 1.20];
fn skirt(z: f64) -> f64 {
    SKIRT[0] + (SKIRT[1] - SKIRT[0]) * (z - DECK) / (STEP - DECK)
}
/// Where the cockpit's walls end, a hair under its floor; where its front begins.
const UNDER: f64 = UP - 0.02;
pub const SEATS: f64 = 4.95;
/// How high the hold's ledge is, where its walls begin to lean.
pub const HOLD_LEDGE: f64 = -0.65;
const HOLD: [P2; 4] = [[HOLD_WIDE, FLOOR], [HOLD_WIDE, HOLD_LEDGE], [1.20, 0.385], [0.0, 0.795]];
/// No room is shorter than this along the ship, in the unit: what is, between two of those places, is one place's two sections, or the wall's own thickness.
const SHORT: f64 = 0.30;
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
    if z > DECK && z < STEP && y < UNDER {
        return skirt(z) + (s[0][0] - skirt(z)) * ((y - FLOOR) / (UNDER - FLOOR)).max(0.0);
    }
    let k = if y < s[1][1] { 0 } else { 1 };
    let [a, b] = [s[k], s[k + 1]];
    a[0] + (b[0] - a[0]) * ((y - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0)
}
/// Where the front of it is, behind the windshield: how far behind that; the corners its floor ends by.
pub const BEHIND: f64 = 0.04;
const TOE: V3 = [1.0, UP, 5.98];
const FRONT_FLOOR: V3 = [0.74, UP, 6.60];

/// The middle of it, for what faces in.
pub fn middle(z: f64) -> V3 {
    placed([0.0, if z > DECK { -0.75 } else { -0.6 }, z])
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
        let [ring, pane] = [BEHIND, LET_IN].map(|deep| pane_in(deep).map(|p| on(side, p)));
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
/// How far out the deck's edge ends, within the console's side: it meets that, and goes nowhere round it (the owner, 2026-12-28: "the console should go down to the floor from the back", "the steps only
/// meet the console to its side"); how far fore the lower floor goes on between that one's aft faces, on the ship's middle, under it.
const MEETS: f64 = 0.48;
const NOTCHED: f64 = 4.80;
/// The cockpit's floor: the pod room's goes on to the console's aft faces; to either side of that a step up, to the wall, of plain stone, a gold edge along its top.
fn deck(f: &Fit) {
    let sky = on(0.0, [0.0, 9.0, 4.0]);
    for side in [1.0, -1.0] {
        let at = |x: f64, y: f64, z: f64| on(side, [x, y, z]);
        let by = |z: f64| at(section(z)[0][0], UP, z);
        let stone = (paint::KERB, mat::HEWN);
        // (By its wall it goes down as the wall's foot does.)
        f.piece(&[at(MEETS, FLOOR, STEP), at(skirt(STEP), FLOOR, STEP), at(section(STEP)[0][0], UNDER, STEP), by(STEP), at(MEETS, UP, STEP)], on(side, [0.3, -1.7, 0.0]), stone);
        // (Let in to a hair of its top: over it by all it is thick, one tripped on it.)
        f.bar([at(MEETS, UP, STEP), by(STEP)].map(|p| add(p, [0.0, -0.0125, 0.03])), [0.10, 0.014], [0.0, 1.0, 0.0], (paint::GILT, mat::GILT));
        f.piece(&[at(0.0, FLOOR, STEP), at(MEETS, FLOOR, STEP), at(0.0, FLOOR, NOTCHED)], sky, (paint::DECK, mat::DECKED));
        f.piece(&[at(0.0, FLOOR, DECK), at(0.0, FLOOR, STEP), at(skirt(STEP), FLOOR, STEP), at(skirt(DECK), FLOOR, DECK)], sky, (paint::DECK, mat::DECKED));
        // (From each place its walls' foot turns at to the next: straight over one, daylight came in between the two.)
        let turns: Vec<f64> = [DECK].into_iter().chain(COCKPIT.map(|c| c.0).into_iter().filter(|z| *z < STEP)).chain([STEP]).collect();
        for [a, b] in turns.windows(2).map(|w| [w[0], w[1]]) {
            let wall = |z: f64| at(section(z + 1e-6)[0][0], UNDER, z);
            f.piece(&[at(skirt(a), FLOOR, a), at(skirt(b), FLOOR, b), wall(b), wall(a)], middle(3.0), (paint::SMOKED, mat::SMOKED));
        }
        let [foot, knee, top, _] = section(DECK + 1e-6);
        let out = NARROWS[2];
        f.piece(
            &[at(0.0, UP, NOTCHED), at(MEETS, UP, STEP), by(STEP), by(SEATS), on(side, TOE), on(side, FRONT_FLOOR), at(0.0, UP, FRONT_FLOOR[2])],
            sky,
            (paint::DECK, mat::DECKED),
        );
        // (From the pod room's wall in to the cockpit's, that is nearer: the canopy's side is behind it.)
        for c in [
            [at(skirt(DECK), FLOOR, DECK), at(out, FLOOR, DECK), at(out, UNDER, DECK), at(foot[0], UNDER, DECK)],
            [at(foot[0], UNDER, DECK), at(out, UNDER, DECK), at(out, LEDGE, DECK), at(knee[0], knee[1], DECK)],
            [at(knee[0], knee[1], DECK), at(out, LEDGE, DECK), at(top[0], top[1], DECK), at(top[0], top[1], DECK)],
        ] {
            f.piece(if c[2] == c[3] { &c[..3] } else { &c }, middle(0.0), (paint::GILT, mat::SCRIPT));
        }
    }
}
/// A floor one stands on: from where to where along the ship, either side alike, from wall to wall (`section`); how high. In the unit.
pub struct Storey {
    pub along: P2,
    pub high: f64,
}
/// Both of them: from the hold's end to the console's, then the flight deck.
pub fn floors() -> [Storey; 2] {
    [Storey { along: [AFT, STEP], high: FLOOR }, Storey { along: [STEP, FRONT_FLOOR[2]], high: UP }]
}
/// Where a wall leans in, so far along the ship: across, up; fore of its last section on to the windshield's low corner.
fn knee(z: f64) -> P2 {
    let [x, y] = section(z.min(SEATS))[1];
    let low = pane_in(BEHIND)[2];
    let t = ((z - SEATS) / (low[2] - SEATS)).max(0.0);
    [x + (low[0].abs() - x) * t, y + (low[1] - y) * t]
}
/// The ledge between a wall's two tiers, from one place along the ship to another: a border of leaves over a rounded rail.
pub fn ledge(f: &Fit, side: f64, [a, b]: P2) {
    let at = |z: f64, out: f64, up: f64| {
        let [x, y] = knee(z);
        on(side, [x - out, y + up, z])
    };
    let seen = middle((a + b) / 2.0);
    f.piece(&[at(a, 0.015, 0.022), at(b, 0.015, 0.022), at(b, 0.074, 0.0), at(a, 0.074, 0.0)], [seen[0], seen[1] + 9.0, seen[2]], (paint::GILT, mat::GILT));
    f.piece(&[at(a, 0.015, -0.125), at(b, 0.015, -0.125), at(b, 0.074, -0.103), at(a, 0.074, -0.103)], [seen[0], seen[1] - 9.0, seen[2]], (mul(paint::GILT, 0.5), mat::GILT));
    if b > SEATS {
        // (Closed where it ends, by the windshield's corner.)
        f.piece(
            &[at(b, 0.0, 0.022), at(b, 0.015, 0.022), at(b, 0.074, 0.0), at(b, 0.074, -0.103), at(b, 0.015, -0.125), at(b, 0.0, -0.125)],
            add(at(b, 0.04, 0.0), [0.0, 0.0, 9.0]),
            (mul(paint::GILT, 0.8), mat::GILT),
        );
    }
    let up = [0.0, 0.103 * SCALE, 0.0];
    f.leafed([at(a, 0.074, -0.103), at(b, 0.074, -0.103)], up, seen);
}
/// What glows behind a ledge's lip: a thin strip of rose along it, whose light goes up the wall (the owner, 2026-12-28: "the red gentle light on the walls").
pub fn glows(f: &Fit, side: f64, [a, b]: P2) {
    let at = |z: f64, out: f64, up: f64| {
        let [x, y] = knee(z);
        on(side, [x - out, y + up, z])
    };
    let seen = add(middle((a + b) / 2.0), [0.0, 9.0, 0.0]);
    f.piece(&[at(a, 0.026, 0.021), at(b, 0.026, 0.021), at(b, 0.046, 0.0135), at(a, 0.046, 0.0135)], seen, (mul(paint::ROSE, 0.55), mat::LIT));
}
