//! How he holds himself as he goes (today's `lib/character/anim/holds.ts`): standing at ease, at a walk, a run and a sprint, crouched, in the
//! air. Angles in degrees here, as an animator sets them. Pure.
use super::feet::{Gait, LEG};
use base::sums::{cos, sin};
use forms::person::math::{RAD, TAU, between, least, mix};
use forms::person::pose::{Arm, Bend, Hold, STRAIGHT, mix_arm};

/// Whose recordings they go by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figure {
    Man,
    Woman,
}
/// What of him is a person's own: how much their hips tip and turn at each step; how much further out their arms hang; standing, how far apart
/// their feet are (m, from their middle), how much they tip their hips over one leg, and how short of straight their legs stay (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Manner {
    pub hips: f64,
    pub clear: f64,
    pub apart: f64,
    pub ease: f64,
    pub bent: f64,
    pub motion: Figure,
}
/// Today's `MANNERS`: the man's with how he stands as the owner saved it (today's `web/src/defaults/style.ts`, its `stand`), the woman's.
pub const MAN: Manner = Manner { hips: 0.6, clear: 2.0, apart: 0.13, ease: 0.12, bent: 0.000399, motion: Figure::Man };
pub const WOMAN: Manner = Manner { hips: 1.35, clear: 2.5, apart: 0.105, ease: 1.35, bent: 0.004, motion: Figure::Woman };
/// A figure's, by its name (anyone else: the man's).
pub fn manner_of(who: &str) -> Manner {
    if who == "woman" { WOMAN } else { MAN }
}

fn deg(a: f64, b: f64, c: f64) -> Bend {
    [a * RAD, b * RAD, c * RAD]
}
/// An arm from its angles in degrees, in the order of `Arm`'s.
fn arm(a: [f64; 9]) -> Arm {
    Arm::of(a.map(|v| v * RAD))
}

/// Going at a pace: `phase` of his stride (0: his left heel comes down), `speed` m/s; `load`: how tired he is, 0 to 1.
pub fn going_hold(phase: f64, gait: &Gait, speed: f64, manner: &Manner, load: f64) -> Hold {
    let p = phase * TAU;
    let run = gait.run;
    let sprint = between(4.4, 6.0, speed);
    let full = least(1.1, gait.full);
    // A wave of one stride, at its most at `at` of it; of one step.
    let wave = |at: f64| cos(p - at * TAU);
    let twice = |at: f64| cos(2.0 * (p - at * TAU));
    let bob = mix(0.018 * full * full * twice(0.28), -0.043 * twice(0.13), run);
    let height = mix(LEG - 0.007 - 0.018 * full * full, 0.902 - 0.012 * sprint, run) + bob;
    let lean = mix(3.4 + 1.2 * full, mix(7.5, 15.0, sprint), run) + 3.0 * load * (1.0 - sprint);
    let nod = mix(1.1 * full * twice(0.04), 2.2 * twice(0.2), run);
    let turned = mix(5.2 * full, 7.5, run) * manner.hips * wave(0.0);
    let against = mix(7.0 * full, mix(13.0, 15.0, sprint), run) * wave(0.01);
    let drop = mix(3.8 * full, 4.2, run) * manner.hips * wave(mix(0.2, 0.13, run));
    let over = mix(1.8 * full, 2.4, run) * wave(mix(0.3, 0.15, run));
    let arms = [0.0, 1.0].map(|s: f64| {
        let at = s * 0.5;
        let c = wave(at);
        let late = wave(at + 0.07);
        let later = wave(at + 0.16);
        let walking = arm([-4.0 - 19.0 * c * full, 8.0 + manner.clear - 1.5 * c, 20.0 - 8.0 * c * full, 20.0 - 11.0 * late * full, 34.0 - 8.0 * c, 5.0 + 9.0 * later * full, 27.0 + 5.0 * later, 0.5 - 1.2 * twice(0.28) * full, -4.5 * c * full]);
        let jogging = arm([-13.0 - 35.0 * c, 15.0 - 4.0 * c, 32.0 - 15.0 * c, 88.0 - 15.0 * late, 14.0, 4.0 + 7.0 * later, 66.0, 2.0 + 2.5 * twice(0.16), -7.5 * c]);
        let racing = arm([-8.0 - 55.0 * c, 13.0 - 3.0 * c, 22.0 - 12.0 * c, 90.0 - 20.0 * late, 4.0, 2.0 + 8.0 * later, 34.0, 3.0 + 3.0 * twice(0.16), -9.0 * c]);
        mix_arm(&walking, &mix_arm(&jogging, &racing, sprint), run)
    });
    Hold {
        aside: mix(0.021 * full, 0.009, run) * wave(mix(0.3, 0.14, run)),
        up: height,
        ahead: 0.0,
        hips: deg(lean * 0.3 + nod * 0.4, -turned, drop),
        spine: deg(lean * 0.26 + nod * 0.3, turned * 0.6 + against * 0.25, -drop * 0.6 - over * 0.4),
        chest: deg(lean * 0.24 + nod * 0.3, turned * 0.4 + against * 0.4, -drop * 0.3 - over * 0.4),
        upper: deg(lean * 0.2 + 1.0, against * 0.35, -drop * 0.1 - over * 0.2),
        neck: deg(-lean * 0.42 - nod * 0.4, -against * 0.5, over * 0.5),
        head: deg(-lean * 0.4 - nod * 0.5, -against * 0.5, over * 0.5),
        arms,
        ..STRAIGHT
    }
}

/// Crouched, his hips this high.
pub const DUCKED: f64 = 0.55;
/// Crouched: his hips behind his feet, his back over his knees, his head up; `going`: 0 waiting, 1 on his way.
pub fn crouched_hold(phase: f64, going: f64, full: f64) -> Hold {
    let c = cos(phase * TAU) * full * going;
    let bob = 0.014 * cos(2.0 * (phase * TAU - 1.7)) * going;
    Hold {
        up: mix(DUCKED, DUCKED + 0.055, going) + bob,
        ahead: -0.1,
        hips: deg(21.0, -5.0 * c, 2.0 * c),
        spine: deg(13.0, 4.0 * c, -c),
        chest: deg(11.0, 5.0 * c, -c),
        upper: deg(8.0, 3.0 * c, 0.0),
        neck: deg(-20.0, -3.0 * c, 0.0),
        head: deg(-24.0, -4.0 * c, 0.0),
        arms: [1.0, -1.0].map(|s: f64| arm([60.0 - s * 10.0 * c, 17.0, 30.0, 92.0 + s * 5.0 * c, 24.0, 6.0, 42.0, 4.0, 8.0])),
        ..STRAIGHT
    }
}

/// In the air, how much of it is leaving the ground, the top, and coming down (one in all): `rising` 1 as he leaves it, -1 falling.
pub fn shares(rising: f64) -> [f64; 3] {
    let (up, down) = (between(0.4, 0.97, rising), between(0.05, 0.7, -rising));
    [up, 1.0 - up - down, down]
}
fn of(k: [f64; 3], v: [f64; 3]) -> f64 {
    k[0] * v[0] + k[1] * v[1] + k[2] * v[2]
}
/// In the air: his legs straight as he leaves the ground, his arms thrown up; his arms out on the way down. `apart`: he leapt running, his `lead`
/// leg ahead; `fell`: how long he has been falling, s.
pub fn air_hold(rising: f64, apart: f64, lead: usize, fell: f64, time: f64) -> Hold {
    let k = shares(rising);
    let flail = between(0.5, 1.1, fell);
    let arms = [0usize, 1].map(|s| {
        let other = if s == lead { -1.0 } else { 1.0 };
        let jump = arm([of(k, [112.0, 30.0, 18.0]) + if s == 1 { 5.0 } else { -5.0 }, of(k, [16.0, 40.0, 50.0]), of(k, [6.0, -8.0, -20.0]), of(k, [40.0, 62.0, 42.0]), of(k, [10.0, 24.0, 44.0]), of(k, [-6.0, 2.0, -8.0]), of(k, [22.0, 34.0, 16.0]), of(k, [12.0, 5.0, 8.0]), of(k, [6.0, 3.0, 0.0])]);
        let leap = arm([
            of(k, [26.0 + 56.0 * other, 22.0 + 46.0 * other, 22.0 + 18.0 * other]),
            of(k, [16.0, 26.0, 46.0]),
            of(k, [16.0, 8.0, -14.0]),
            of(k, [72.0, 64.0, 48.0]),
            of(k, [14.0, 22.0, 40.0]),
            of(k, [0.0, 0.0, -8.0]),
            of(k, [40.0, 34.0, 18.0]),
            of(k, [6.0, 5.0, 8.0]),
            8.0 * other * (1.0 - k[2]),
        ]);
        let own = mix_arm(&jump, &leap, apart);
        let s = s as f64;
        Arm { out: own.out + flail * (22.0 + 12.0 * sin(time * 9.0 + s * 2.4)) * RAD, flex: own.flex + flail * 16.0 * cos(time * 9.0 + s * 2.4) * RAD, ..own }
    });
    let lean = mix(of(k, [-3.0, 9.0, 11.0]), of(k, [9.0, 12.0, 9.0]), apart);
    let twist = apart * if lead == 1 { -1.0 } else { 1.0 } * of(k, [9.0, 7.0, 2.0]);
    Hold {
        up: mix(of(k, [1.02, 0.935, 0.952]), of(k, [1.0, 0.94, 0.945]), apart),
        hips: deg(lean * 0.4, -twist * 0.6, 0.0),
        spine: deg(lean * 0.3, twist * 0.8, 0.0),
        chest: deg(lean * 0.3, twist * 0.6, 0.0),
        upper: deg(2.0, twist * 0.2, 0.0),
        neck: deg(-lean * 0.35 + of(k, [-6.0, 2.0, 9.0]), -twist * 0.5, 0.0),
        head: deg(-lean * 0.35 + of(k, [-8.0, 2.0, 11.0]), -twist * 0.5, 0.0),
        arms,
        ..STRAIGHT
    }
}
/// A foot then, the one ahead or the other: how far ahead of his hips, how much higher than the ground he left, m; its sole's slope, degrees.
pub fn air_foot(rising: f64, apart: f64, leads: bool) -> [f64; 3] {
    let k = shares(rising);
    let one = |jump: [f64; 3], leap: [f64; 3]| mix(of(k, jump), of(k, leap), apart);
    if leads {
        [one([-0.02, 0.06, 0.08], [0.3, 0.42, 0.32]), one([0.0, 0.14, 0.01], [0.24, 0.25, 0.02]), one([-56.0, -24.0, -16.0], [-18.0, -6.0, 4.0])]
    } else {
        [one([-0.06, -0.2, -0.03], [-0.42, -0.4, -0.2]), one([0.0, 0.07, 0.02], [0.02, 0.17, 0.17]), one([-60.0, -42.0, -26.0], [-64.0, -62.0, -46.0])]
    }
}

/// Standing at ease: his weight `on` his left leg (1) or his right (-1), his hips out over it, his shoulders the other way.
pub fn easy_hold(on: f64, manner: &Manner) -> Hold {
    let k = manner.ease;
    let man = manner.motion == Figure::Man;
    let eased = if man { 0.0 } else { least(0.007, manner.bent * 1.75) * on.abs() };
    let arms = [(-2.0, 1.0, 15.0), (1.0, -1.0, 19.0)].map(|(flex, s, elbow): (f64, f64, f64)| arm([flex, 8.0 + manner.clear + s * on * 1.5, 22.0, elbow, 34.0, 7.0, 27.0, -1.0, 3.0]));
    Hold {
        aside: 0.036 * on * k,
        up: LEG - manner.bent - eased,
        hips: deg(1.5, 5.0 * on * least(1.0, k), if man { 0.0 } else { 4.0 * on * k }),
        spine: deg(-1.0, -2.0 * on, -3.0 * on * k),
        chest: deg(1.0, -on, -2.0 * on * k),
        upper: deg(2.5, -2.0 * on, -1.6 * on * k),
        neck: deg(1.0, 0.0, 1.6 * on),
        head: deg(-2.0, 0.0, 1.0 * on),
        arms,
        ..STRAIGHT
    }
}
