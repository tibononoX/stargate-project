//! The puddle jumper's own (`craft::Spec`).
use std::sync::LazyLock;

use forms::jumper::hull::make_jumper;
use forms::jumper::shape::SHAPE;

use super::{Shape, Spec, eight};
use crate::ship::{FLIGHT, HANG, LONG, STANDS, WIDE};

pub static SPEC: Spec = Spec {
    name: "the jumper",
    key: "jumper",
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
    spot: (crate::aboard::SPOT, crate::aboard::SPOT_YAW),
    seats: LazyLock::new(|| crate::seated::places().to_vec()),
    // (His hips on the seat as today's has them, and so far over and ahead of them as his posed eyes are.)
    eyes: [0.56, 0.778_917_164_687_865_8 + STANDS + 0.72, 1.586_673_821_927_888_6 + 0.002],
    own_eyes: true,
    model: |level| make_jumper(&SHAPE, level),
    reach: 12.0,
    outside: 1.0,
    headlight: || {
        let h = forms::jumper::hull::measures::headlight();
        [h.at, h.way]
    },
    rooms: None,
};
