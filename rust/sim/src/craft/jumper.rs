//! The puddle jumper's own (`craft::Spec`).
use std::sync::LazyLock;

use forms::jumper::hull::make_jumper;
use forms::jumper::lit;
use forms::jumper::pods::places::Ways;
use forms::jumper::ramp::ramp_down;
use forms::jumper::shape::SHAPE;

use super::plan::{Glow, Group, Lamp, Mark, Tint, Way, both};
use super::{FromOutside, Little, Numbers, Plan, Shape, Spec, eight};
use crate::aboard::groups::Night;
use crate::airs::{Airs, Hole, Room};
use crate::ship::{FLIGHT, HANG, LONG, STANDS, WIDE};

pub static SPEC: Spec = Spec {
    name: "the jumper",
    known: &[
        ("Sensors", "Life signs"),
        ("Hides by", "Cloaking device"),
        ("Weapons", "Six drones"),
        ("Other", "Dials the gate from its seat"),
    ],
    key: "jumper",
    hud: super::Hud::Rim,
    sign: "THE JUMPER",
    tall: 2.9,
    numbers: Numbers {
        flight: FLIGHT,
        shape: Shape {
            stands: STANDS,
            over: 0.0,
            size: [WIDE, 2.9, LONG],
            feet: [[-1.0, -HANG, -3.2], [1.0, -HANG, -3.2], [-1.0, -HANG, 0.0], [1.0, -HANG, 0.0], [-1.0, -HANG, 3.3], [1.0, -HANG, 3.3]],
            heavy: [0.0; 3],
            lies: [-0.5 * WIDE, 0.5 * WIDE, -0.5 * LONG, 0.5 * LONG],
            balls: eight([0.55, 1.0], [-3.3, -1.1, 1.1, 3.3]),
            ball: 1.25,
            hull: 5.2,
            pods: [2.4, 0.5],
        },
        room: [WIDE, 2.75, LONG],
        spot: (crate::aboard::SPOT, crate::aboard::SPOT_YAW),
        // (His hips on the seat as today's has them, and so far over and ahead of them as his posed eyes are.)
        eyes: [0.56, 0.778_917_164_687_865_8 + STANDS + 0.72, 1.586_673_821_927_888_6 + 0.002],
        reach: 12.0,
        outside: FromOutside { far: 1.0, low: 1.0, down: 0.0 },
        small: [1.0, 0.0],
    },
    marks: &[[0.0, 0.0, 1.25, 3.7]],
    outline: &[[-1.8, -4.55], [1.8, -4.55], [1.8, 2.8], [0.9, 4.55], [-0.9, 4.55], [-1.8, 2.8]],
    orbits_open: false,
    shows_ground: 80.0,
    seats: LazyLock::new(|| crate::seated::places().to_vec()),
    openings: LazyLock::new(crate::aboard::lamps::openings),
    own_eyes: true,
    model: |level| make_jumper(&SHAPE, level),
    nooks: Some(forms::jumper::nooks::nooks),
    little: Little {
        lit: || lit::lit(&make_jumper(&SHAPE, 3)),
        posed: || {
            let ways = Ways::new();
            Box::new(move |[ramp, pods, _], to| {
                *to = lit::posed(&ways, ramp * ramp_down(STANDS), pods);
                lit::PARTS
            })
        },
        of: |k| k.min(3),
        corners: |ramp| {
            let mix = |a: f64, b: f64| a + (b - a) * ramp;
            // (Its hull's, its pods', its ramp's end.)
            [[1.9, 2.75, -4.1], [1.6, 2.75, 1.0], [1.6, 0.0, 4.5], [1.9, 0.0, -2.6], [3.1, 0.1, -2.9], [3.1, 0.1, 1.5], [1.1, mix(2.4, -0.4), mix(-4.1, -5.9)]]
        },
    },
    headlight: || {
        let h = forms::jumper::hull::measures::headlight();
        [h.at, h.way]
    },
    plan: PLAN,
    rooms: None,
};
/// Where its ramp's hinge is along it, and the wall between its rooms (`forms::jumper::cabin`).
const HINGE: f64 = -2.623;
const WALL: f64 = -0.263;
/// Its lamps as its cabin has them (`forms::jumper::cabin`): the slab over each room, the two small ones over its ramp, those in its walls' bays, its desks' panels.
const fn slab(z: f64) -> Lamp {
    Lamp { at: [0.0, 1.9, z], bright: 1.0, soft: 0.7, falls: 0.6 }
}
const fn spot(x: f64, z: f64) -> Lamp {
    Lamp { at: [x, 1.9, z], bright: 0.25, soft: 0.1, falls: 1.0 }
}
const BAYS: [f64; 5] = [HINGE + 0.24, HINGE + 0.85, HINGE + 1.56, WALL + 0.9, WALL + 1.6];
const fn in_walls() -> ([Lamp; 10], [Glow; 10]) {
    let (mut lamps, mut glows, mut k) = ([slab(0.0); 10], [[0.0; 4]; 10], 0);
    while k < 10 {
        let (z, s) = (BAYS[k / 2], if k % 2 == 0 { 1.0 } else { -1.0 });
        lamps[k] = Lamp { at: [s * 0.85, 1.6, z], bright: 0.10, soft: 0.10, falls: 1.2 };
        glows[k] = [s, z, 0.05, 0.16];
        k += 1;
    }
    (lamps, glows)
}
const IN_WALLS: ([Lamp; 10], [Glow; 10]) = in_walls();
const fn desk(x: f64) -> Lamp {
    Lamp { at: [x, 1.1, 2.1], bright: 0.26, soft: 0.12, falls: 1.2 }
}
const PLAN: Plan = Plan {
    groups: &[
        Group {
            name: "Cockpit",
            says: "Overhead, between the seats and the door.",
            mark: Mark::Overhead,
            night: Night::Goes,
            white: 1.0,
            tint: Tint::Plain,
            lamps: &[slab(0.694)],
            glows: &[[0.0, 0.694, 0.4, 0.28], [0.3182, 0.134, 0.05, 0.05], [-0.3182, 0.134, 0.05, 0.05]],
        },
        Group {
            name: "Aft cabin",
            says: "Overhead, over the benches and the ramp.",
            mark: Mark::Overhead,
            night: Night::Stays,
            white: 1.0,
            tint: Tint::Plain,
            lamps: &[slab(-1.417), spot(0.36, -3.0), spot(-0.36, -3.0)],
            glows: &[[0.0, -1.417, 0.4, 0.3], [0.36, -3.0, 0.05, 0.05], [-0.36, -3.0, 0.05, 0.05]],
        },
        Group { name: "Side lamps", says: "In the walls of both rooms.", mark: Mark::Side, night: Night::Lowers, white: 0.9, tint: Tint::Warm, lamps: &IN_WALLS.0, glows: &IN_WALLS.1 },
        Group {
            name: "Dashboard",
            says: "The desks and the console before the seats.",
            mark: Mark::Desk,
            night: Night::Lowers,
            white: 1.0,
            tint: Tint::Cool,
            lamps: &[desk(0.6), desk(-0.6)],
            glows: &both([0.62, 2.17, 0.34, 0.42]),
        },
    ],
    doors: [
        Way { name: "Ramp", says: "Off the ground, asked for twice.", mark: Mark::Ramp, shut: ([0.0, 0.4, -3.35], [0.75, 0.45]), open: ([0.0, 0.0, -3.85], [0.75, 1.2]) },
        Way { name: "Cabin door", says: "Between the cockpit and the aft cabin.", mark: Mark::Door, shut: ([0.0, 1.0, 0.02], [0.46, 0.13]), open: ([0.0, 1.0, 0.02], [0.46, 0.13]) },
    ],
    floor: 0.169,
    cut: 1.32,
    wide: 1.2,
    wall: [-0.02, 0.37],
    head: ([0.0, 0.1, 3.84], 0.62),
    head_says: "Under the nose.",
    spans: [[-1.95, -5.15], [1.95, 6.1]],
    airs: Airs {
        rooms: &[Room { name: "Cockpit", holds: 10.9 }, Room { name: "Aft cabin", holds: 9.9 }],
        // (Its ramp lets all through its doorway once its end is some 0.8 m from it.)
        holes: &[Hole { of: 1, to: None, wide: 3.5, by: [0.0, 0.25] }, Hole { of: 0, to: Some(1), wide: 1.37, by: [0.0, 1.0] }],
    },
    // (Over its walls, clear of its lamps and its seats.)
    air_at: &[[1.44, 1.1], [1.44, -1.45]],
    aft: HINGE,
    named: [0, 1, 2, 3],
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Its map's numbers are its cabin's.
    #[test]
    fn its_plan_is_of_its_cabin() {
        use forms::jumper::cabin::{bulkhead_at, floor};
        assert!((HINGE - forms::jumper::ramp::hinge()[1]).abs() < 2e-3 && (WALL - bulkhead_at()).abs() < 2e-3 && (PLAN.floor - floor()).abs() < 2e-3);
        let ([x, y, z], [_, up, along]) = (PLAN.head.0, forms::jumper::hull::measures::headlight().at);
        assert!(x == 0.0 && (y + PLAN.floor - up).abs() < 0.2 && (z - along).abs() < 0.1, "its headlight: {up} {along}");
    }
}
