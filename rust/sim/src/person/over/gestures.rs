//! What his hands find to do when he stands (today's `lib/character/anim/gestures.ts`): a hand on his belt, his vest, his holster, his cap, a
//! device, his neck. Each is where a hand holds on to himself, over how he holds himself. Pure.
//! Not here: today's `cold` and `shield`, his answers to the cold and to sand, hail or the gate's burst in his face: Play in 3D tells his body
//! nothing of the weather (`walked` without its `scene`).
use base::sums::sin;
use crate::person::body::steps::Frame;
use forms::person::math::{PI, RAD, V3, ease, most, scale, sub, unit};
use forms::person::pose::{Arm, Bend, Grip, Hold, Posed, Spot, on_bone, posed, way_on};
use forms::person::skeleton::{Sided, bone, reference, sided};

/// A hand on himself: what carries the place it holds, the place, the way its fingers go, the way its palm faces, where the elbow points; how
/// closed it is, degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    pub on: usize,
    pub at: V3,
    pub fingers: V3,
    pub palm: V3,
    pub elbow: V3,
    pub fist: f64,
}
/// How long it takes, s; how long to get into it, and out; his hands; added to how he holds himself: his trunk, his head (degrees: forward, to
/// his left, his left side up); a small motion while there, m: up and down, so many times a second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gesture {
    pub long: f64,
    pub into: f64,
    pub hands: [Option<Touch>; 2],
    pub trunk: Option<Bend>,
    pub head: Option<Bend>,
    pub shakes: Option<[f64; 2]>,
}
const fn touch(on: usize, at: V3, fingers: V3, palm: V3, elbow: V3, fist: f64) -> Option<Touch> {
    Some(Touch { on, at, fingers, palm, elbow, fist })
}
/// Today's `GESTURES`, those he makes of himself: belt, vest, holster, cap, device, neck.
pub const GESTURES: [Gesture; 6] = [
    Gesture {
        long: 9.0,
        into: 0.7,
        hands: [touch(bone::HIPS, [0.115, 0.985, 0.145], [-0.55, -0.75, 0.1], [-0.2, -0.1, -1.0], [0.9, 0.0, -0.5], 45.0), touch(bone::HIPS, [-0.115, 0.985, 0.145], [0.55, -0.75, 0.1], [0.2, -0.1, -1.0], [-0.9, 0.0, -0.5], 45.0)],
        trunk: Some([-1.0, 0.0, 0.0]),
        head: None,
        shakes: None,
    },
    Gesture {
        long: 10.0,
        into: 0.7,
        hands: [
            touch(bone::UPPER_CHEST, [0.088, 1.318, 0.182], [-0.35, 0.75, 0.1], [-0.1, 0.1, -1.0], [0.6, -0.8, -0.2], 62.0),
            touch(bone::UPPER_CHEST, [-0.088, 1.318, 0.182], [0.35, 0.75, 0.1], [0.1, 0.1, -1.0], [-0.6, -0.8, -0.2], 62.0),
        ],
        trunk: None,
        head: None,
        shakes: None,
    },
    Gesture { long: 11.0, into: 0.6, hands: [None, touch(sided(Sided::UpperLeg, 1), [-0.222, 0.868, 0.02], [0.1, -1.0, 0.25], [1.0, 0.1, 0.0], [-0.6, 0.0, -1.0], 30.0)], trunk: None, head: None, shakes: None },
    Gesture {
        long: 2.1,
        into: 0.5,
        hands: [None, touch(bone::HEAD, [-0.045, 1.735, 0.168], [0.7, 0.35, -0.2], [0.1, -0.7, -0.6], [-0.8, -0.5, 0.3], 48.0)],
        trunk: None,
        head: Some([9.0, 0.0, 0.0]),
        shakes: Some([0.004, 2.2]),
    },
    Gesture {
        long: 3.4,
        into: 0.5,
        hands: [touch(bone::CHEST, [-0.06, 1.2, 0.335], [-1.0, 0.15, 0.15], [0.0, -1.0, -0.25], [0.8, -0.7, 0.1], 40.0), touch(bone::CHEST, [0.075, 1.265, 0.345], [0.75, -0.5, -0.1], [0.1, -0.8, -0.4], [-0.7, -0.8, 0.0], 55.0)],
        trunk: Some([5.0, 0.0, 0.0]),
        head: Some([24.0, 6.0, 0.0]),
        shakes: Some([0.006, 3.2]),
    },
    Gesture {
        long: 2.6,
        into: 0.6,
        hands: [None, touch(bone::NECK, [-0.03, 1.565, -0.108], [0.9, 0.2, -0.2], [0.1, -0.1, 1.0], [-0.9, 0.55, 0.35], 30.0)],
        trunk: Some([2.0, 0.0, 0.0]),
        head: Some([14.0, 12.0, -5.0]),
        shakes: Some([0.012, 1.5]),
    },
];
/// What he does of himself now and then, standing: which of `GESTURES` (today's `IDLE`).
pub const IDLE: [usize; 8] = [0, 1, 2, 3, 4, 5, 0, 1];

impl Gesture {
    /// Whether a hand of it comes up to his face: before his eyes, seen through them.
    pub fn at_face(&self) -> bool {
        self.hands.iter().flatten().any(|h| h.on == bone::HEAD || h.on == bone::NECK)
    }
}
/// How far into a gesture he is, 0 to 1, `t` s from its start.
pub fn into_gesture(g: &Gesture, t: f64) -> f64 {
    ease(t / g.into) * ease((g.long - t) / g.into)
}
/// What his hands are at now, over his hold.
pub(super) fn does(f: &mut Frame<'_>, hold: Hold) -> Hold {
    let Some((name, t)) = f.st.gesture else { return hold };
    let (of, model, t) = (&GESTURES[name], f.who.model, most(0.0, t));
    let spot = Spot { x: f.at.x, y: f.a.level * f.size, z: f.at.z, facing: f.s.hips_face };
    let legs = [f.s.feet[0].at, f.s.feet[1].at];
    gestured(&hold, &|h| posed(model, spot, h, &legs, None, None), of, into_gesture(of, t) * (1.0 - f.going), t, f.size)
}
/// A hold with a gesture over it, `share` of it, `t` s into it; `pose`: him, held so.
pub fn gestured(hold: &Hold, pose: &dyn Fn(&Hold) -> Posed, g: &Gesture, share: f64, t: f64, size: f64) -> Hold {
    if share <= 0.001 {
        return *hold;
    }
    let plus = |b: Bend, by: Option<Bend>, k: f64| by.map_or(b, |by| [b[0] + by[0] * RAD * k * share, b[1] + by[1] * RAD * k * share, b[2] + by[2] * RAD * k * share]);
    let arm = |i: usize| {
        let a = hold.arms[i];
        Arm { fist: a.fist + (g.hands[i].map_or(a.fist / RAD, |h| h.fist) * RAD - a.fist) * share, ..a }
    };
    let held = Hold { up: hold.up - 0.0 * share, spine: plus(hold.spine, g.trunk, 0.4), chest: plus(hold.chest, g.trunk, 0.35), upper: plus(hold.upper, g.trunk, 0.25), neck: plus(hold.neck, g.head, 0.4), head: plus(hold.head, g.head, 0.6), arms: [arm(0), arm(1)], ..*hold };
    let him = pose(&held);
    let shake = g.shakes.map_or(0.0, |s| s[0] * sin(t * s[1] * PI * 2.0));
    let grip = |i: usize| {
        let Some(h) = g.hands[i] else { return hold.grips[i] };
        let b = h.on;
        Some(Grip { at: on_bone(&him, b, scale(sub([h.at[0], h.at[1] + shake, h.at[2]], reference(b)), size)), fingers: unit(way_on(&him, b, h.fingers)), palm: unit(way_on(&him, b, h.palm)), elbow: unit(way_on(&him, bone::UPPER_CHEST, h.elbow)), share })
    };
    Hold { grips: [grip(0), grip(1)], ..held }
}
