//! The puddle jumper's own (`craft::Spec`).
use std::sync::LazyLock;

use forms::jumper::hull::make_jumper;
use forms::jumper::lit;
use forms::jumper::pods::places::Ways;
use forms::jumper::ramp::ramp_down;
use forms::jumper::shape::SHAPE;

use super::{FromOutside, Little, Shape, Spec, eight};
use crate::ship::{FLIGHT, HANG, LONG, STANDS, WIDE};

/// Its pods' ways out, worked out once.
static WAYS: LazyLock<Ways> = LazyLock::new(Ways::new);

pub static SPEC: Spec = Spec {
    name: "the jumper",
    key: "jumper",
    hud: super::Hud::Rim,
    sign: "THE JUMPER",
    tall: 2.9,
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
    orbits_open: false,
    spot: (crate::aboard::SPOT, crate::aboard::SPOT_YAW),
    seats: LazyLock::new(|| crate::seated::places().to_vec()),
    // (His hips on the seat as today's has them, and so far over and ahead of them as his posed eyes are.)
    eyes: [0.56, 0.778_917_164_687_865_8 + STANDS + 0.72, 1.586_673_821_927_888_6 + 0.002],
    own_eyes: true,
    model: |level| make_jumper(&SHAPE, level),
    reach: 12.0,
    little: Little {
        lit: || lit::lit(&make_jumper(&SHAPE, 3)),
        posed: |ramp, pods, to| {
            *to = lit::posed(&WAYS, ramp * ramp_down(STANDS), pods);
            lit::PARTS
        },
        of: |k| k.min(3),
        size: 1.0,
        lower: 0.0,
        sections: [[-0.5, 1.0, 1.0], [0.2, 1.0, 1.0], [0.5, 0.86, 0.72]],
        corners: |ramp| {
            let mix = |a: f64, b: f64| a + (b - a) * ramp;
            // (Its hull's, its pods', its ramp's end.)
            [[1.9, 2.75, -4.1], [1.6, 2.75, 1.0], [1.6, 0.0, 4.5], [1.9, 0.0, -2.6], [3.1, 0.1, -2.9], [3.1, 0.1, 1.5], [1.1, mix(2.4, -0.4), mix(-4.1, -5.9)]]
        },
    },
    outside: FromOutside { far: 1.0, low: 1.0, down: 0.0 },
    headlight: || {
        let h = forms::jumper::hull::measures::headlight();
        [h.at, h.way]
    },
    rooms: None,
};
