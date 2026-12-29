//! How a character holds himself (today's `lib/character/rig/pose.ts`), in words an animator uses, and every bone's turn from it: his hips where
//! they are, his back bone by bone, his arms by their joints or by where his hands hold on, his legs by where his feet are. Whatever moves him
//! (`sim::person`) makes a `Hold`; holds blend into one another. Pure.
mod arms;
pub use arms::put_out;

use super::math::{NO_TURN, Quat, RAD, V3, across, add, add_k, arc, clamp, cross, facing, length, mix, scale, sub, times, turn, turn_x, turn_y, turn_z, unit};
use super::model::Model;
use super::skeleton::{BONES, Sided, bone, parent, sided};
use base::sums::{acos, cos, sin};

/// How a part of him is bent: forward, turned to his left, his left side up; radians.
pub type Bend = [f64; 3];
/// An arm by its joints, radians: forward, out to the side, turned in; the elbow; the palm turned back, the wrist bent in; the fingers closed; the
/// shoulder blade up and ahead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arm {
    pub flex: f64,
    pub out: f64,
    pub turn: f64,
    pub elbow: f64,
    pub roll: f64,
    pub wrist: f64,
    pub fist: f64,
    pub up: f64,
    pub ahead: f64,
}
impl Arm {
    /// Its numbers in today's order, and back.
    pub fn list(&self) -> [f64; 9] {
        [self.flex, self.out, self.turn, self.elbow, self.roll, self.wrist, self.fist, self.up, self.ahead]
    }
    pub fn of([flex, out, turn, elbow, roll, wrist, fist, up, ahead]: [f64; 9]) -> Arm {
        Arm { flex, out, turn, elbow, roll, wrist, fist, up, ahead }
    }
}
/// Where a hand holds on (m, in the world): its knuckles' place, the way its fingers go and the way its palm faces; where the elbow points.
/// `share`: how much of it, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grip {
    pub at: V3,
    pub fingers: V3,
    pub palm: V3,
    pub elbow: V3,
    pub share: f64,
}
/// His hips from where he is, m: to his left (`aside`), over the ground, ahead; his back, bone by bone; his arms; his chest filled, m (`breath`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    pub aside: f64,
    pub up: f64,
    pub ahead: f64,
    pub hips: Bend,
    pub spine: Bend,
    pub chest: Bend,
    pub upper: Bend,
    pub neck: Bend,
    pub head: Bend,
    pub arms: [Arm; 2],
    pub grips: [Option<Grip>; 2],
    pub breath: f64,
}
/// How much what is under a place rises a metre, along x and along z.
pub type Grade = [f64; 2];
/// Where a foot is: its ankle (m, in the world), the way it points, its sole's slope over the ground (toes up), its toes' bend; the ground's own
/// slope there (`grade`). `knee`: which way the knee goes, when not ahead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FootAt {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub heading: f64,
    pub slope: f64,
    pub bend: f64,
    pub grade: Grade,
    pub knee: Option<V3>,
}
/// Level, laid along the ground there.
pub fn tilt_of([x, z]: Grade) -> Quat {
    if x == 0.0 && z == 0.0 { NO_TURN } else { arc([0.0, 1.0, 0.0], unit([-x, 1.0, -z])) }
}

fn bend3(a: Bend, b: Bend, t: f64) -> Bend {
    [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
}
pub fn mix_arm(a: &Arm, b: &Arm, t: f64) -> Arm {
    let (a, b) = (a.list(), b.list());
    Arm::of(std::array::from_fn(|k| mix(a[k], b[k], t)))
}
/// From one hold to another; hands let go of one thing as they reach for the next.
pub fn mix_hold(a: &Hold, b: &Hold, t: f64) -> Hold {
    if t <= 0.0 {
        return *a;
    }
    if t >= 1.0 {
        return *b;
    }
    let way = |p: V3, q: V3| unit(add_k(scale(p, 1.0 - t), q, t));
    let grip = |i: usize| match (a.grips[i], b.grips[i]) {
        (Some(p), Some(q)) => {
            Some(Grip { at: [mix(p.at[0], q.at[0], t), mix(p.at[1], q.at[1], t), mix(p.at[2], q.at[2], t)], fingers: way(p.fingers, q.fingers), palm: way(p.palm, q.palm), elbow: way(p.elbow, q.elbow), share: mix(p.share, q.share, t) })
        }
        (Some(p), None) => Some(Grip { share: p.share * (1.0 - t), ..p }),
        (None, Some(q)) => Some(Grip { share: q.share * t, ..q }),
        _ => None,
    };
    Hold {
        aside: mix(a.aside, b.aside, t),
        up: mix(a.up, b.up, t),
        ahead: mix(a.ahead, b.ahead, t),
        hips: bend3(a.hips, b.hips, t),
        spine: bend3(a.spine, b.spine, t),
        chest: bend3(a.chest, b.chest, t),
        upper: bend3(a.upper, b.upper, t),
        neck: bend3(a.neck, b.neck, t),
        head: bend3(a.head, b.head, t),
        arms: [mix_arm(&a.arms[0], &b.arms[0], t), mix_arm(&a.arms[1], &b.arms[1], t)],
        grips: [grip(0), grip(1)],
        breath: mix(a.breath, b.breath, t),
    }
}

pub fn bent([forward, left, roll]: Bend) -> Quat {
    times(times(turn_y(left), turn_x(forward)), turn_z(roll))
}

/// A limb of two bones from its root to where its end should be (as near as it reaches), its middle joint towards `pole`; `back`: an elbow, which
/// folds the other way from a knee. The upper bone's turn, the lower's, where its end is.
pub fn limb(root: V3, end: V3, a: f64, b: f64, pole: V3, back: bool) -> (Quat, Quat, V3) {
    let line = sub(end, root);
    let d = clamp(length(line), (a - b).abs() + 0.02, a + b - 0.0001);
    let down = unit(line);
    let mut front = across(pole, down);
    // (A pole along the limb says nothing: any way across will do.)
    if length(front) < 1e-4 {
        front = across([0.0, 0.0, 1.0], down);
    }
    let front = unit(front);
    let angle = acos(clamp((a * a + d * d - b * b) / (2.0 * a * d), -1.0, 1.0));
    let first = add_k(scale(down, cos(angle)), front, sin(angle));
    let middle = add_k(root, first, a);
    let last = add_k(root, down, d);
    let second = unit(sub(last, middle));
    let ahead = if back { scale(front, -1.0) } else { front };
    let bone = |way: V3| {
        let y = scale(way, -1.0);
        let x = unit(cross(y, ahead));
        facing(x, y, cross(x, y))
    };
    (bone(first), bone(second), last)
}

/// The turns of every bone, in the world, and where each joint is; how far each hand's first finger is held out of the others, 0 to 1 (his left first).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Posed {
    pub turns: [Quat; BONES],
    pub at: [V3; BONES],
    pub points: [f64; 2],
}
/// Where he is: his feet's place, the way he faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub facing: f64,
}
/// What a place of a hand must move by to be clear of what is round him.
pub type Clear<'a> = &'a dyn Fn(V3) -> V3;
/// How much of a hand's push it takes now (from his chest), not all at once: which side, the push.
pub type Gently<'a> = &'a mut dyn FnMut(usize, V3) -> V3;

/// A pose being made.
struct Posing<'a> {
    model: &'a Model,
    turns: [Quat; BONES],
    places: [V3; BONES],
}
impl Posing<'_> {
    fn place(&mut self, b: usize) {
        let up = parent(b).unwrap_or(0);
        self.places[b] = add(self.places[up], turn(self.turns[up], self.model.offsets[b]));
    }
    fn legs(&mut self, feet: &[FootAt; 2]) {
        let (offsets, size) = (&self.model.offsets, self.model.size);
        for (side, f) in feet.iter().enumerate() {
            let [thigh, shin, foot, toes] = [Sided::UpperLeg, Sided::LowerLeg, Sided::Foot, Sided::Toes].map(|b| sided(b, side));
            self.place(thigh);
            let pelvis = turn(self.turns[0], [0.0, 0.0, 1.0]);
            // The knee bends between the ways his hips and his foot point, a little out.
            let pole = f.knee.unwrap_or_else(|| add_k([sin(f.heading), 0.0, cos(f.heading)], unit([pelvis[0], 0.0, pelvis[2]]), 0.8));
            let (upper, lower, _) = limb(self.places[thigh], [f.x * size, f.y * size, f.z * size], length(offsets[shin]), length(offsets[foot]), pole, false);
            self.turns[thigh] = upper;
            self.turns[shin] = lower;
            self.turns[foot] = times(times(tilt_of(f.grade), turn_y(f.heading)), turn_x(-f.slope));
            self.turns[toes] = times(self.turns[foot], turn_x(-f.bend));
            for b in [shin, foot, toes] {
                self.place(b);
            }
        }
    }
}

/// Every bone for someone at `at`, held so, his feet there (today's `posed`): lengths of the hold and the feet's in the average man's, `model.size`
/// times as long for this one.
pub fn posed(model: &Model, at: Spot, hold: &Hold, feet: &[FootAt; 2], clear: Option<Clear>, mut gently: Option<Gently>) -> Posed {
    let (offsets, size) = (&model.offsets, model.size);
    let mut p = Posing { model, turns: [NO_TURN; BONES], places: [[0.0; 3]; BONES] };
    let body = turn_y(at.facing);
    // (His hips' middle over his hips' joints.)
    let over = offsets[0][1] - (offsets[0][1] + offsets[sided(Sided::UpperLeg, 0)][1]);
    p.places[0] = add([at.x, at.y + hold.up * size + over, at.z], turn(body, [hold.aside * size, 0.0, hold.ahead * size]));
    for (b, how) in [(bone::HIPS, hold.hips), (bone::SPINE, hold.spine), (bone::CHEST, hold.chest), (bone::UPPER_CHEST, hold.upper), (bone::NECK, hold.neck), (bone::HEAD, hold.head)] {
        if b > 0 {
            p.place(b);
        }
        p.turns[b] = times(if b > 0 { p.turns[b - 1] } else { body }, bent(how));
    }
    p.places[bone::UPPER_CHEST] = add(p.places[bone::UPPER_CHEST], turn(p.turns[bone::CHEST], [0.0, hold.breath * 0.4, hold.breath]));
    p.place(bone::NECK);
    p.place(bone::HEAD);
    p.legs(feet);
    for side in 0..2 {
        p.arm(side, hold, clear, &mut gently);
    }
    Posed { turns: p.turns, at: p.places, points: [0.0; 2] }
}

/// A hand's place and a point's on him, for a grip on himself (his cap, his belt): `p` from a bone's joint, m.
pub fn on_bone(posed: &Posed, bone: usize, p: V3) -> V3 {
    add(posed.at[bone], turn(posed.turns[bone], p))
}
pub fn way_on(posed: &Posed, bone: usize, w: V3) -> V3 {
    turn(posed.turns[bone], w)
}

/// Standing at ease, arms at his sides.
pub const EASY_ARM: Arm = Arm { flex: -2.0 * RAD, out: 8.0 * RAD, turn: 18.0 * RAD, elbow: 16.0 * RAD, roll: 28.0 * RAD, wrist: 6.0 * RAD, fist: 24.0 * RAD, up: 0.0, ahead: 2.0 * RAD };
pub const STRAIGHT: Hold =
    Hold { aside: 0.0, up: 0.948, ahead: 0.0, hips: [0.0; 3], spine: [0.0; 3], chest: [0.0; 3], upper: [0.0; 3], neck: [0.0; 3], head: [0.0; 3], arms: [EASY_ARM, EASY_ARM], grips: [None, None], breath: 0.0 };
