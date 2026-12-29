//! How he goes otherwise than as recorded (today's `lib/character/anim/style.ts`): the settings of a walk, a jog and a sprint, each a line of
//! numbers over the recording's, what he is like and what he feels over them. The numbers are the owner's saved ones (today's
//! `web/src/defaults/style.ts` over the code's own), held to today's by `tests/person_moves.rs`. Pure.
use super::motion::{KEPT, Moment, joint_at, kept_of};
use base::sums::{acos, atan2, length as long, tanh};
use forms::person::math::{Quat, RAD, V3, about, add, between, clamp, dot, least, mix, most, sign, sub, times, turn, turn_x, turn_y, turn_z, unit};
use forms::person::skeleton::{Sided, bone, reference, sided};

/// A gait's settings, in today's order: his feet (how far apart they come down, how long his steps are, how high they are lifted, shares; how far
/// out his toes point, degrees); his hips (how much they go up and down, tip, turn; how much higher, cm); his back's lean, degrees, his shoulders'
/// turn, his head up, degrees; his arms (their swing, a share; further ahead, out, their elbows' bend, of the one ahead and the one behind,
/// degrees; the forearm's swing; his elbows out, his hands out, degrees); his balance and his sway, cm; how much his upper body tips.
pub const KEYS: [&str; 23] = [
    "apart", "stride", "lift", "toes", "bob", "tip", "twist", "rise", "lean", "shoulders", "head", "swing", "ahead", "out", "elbow", "elbowAhead", "elbowBehind", "forearm", "elbowsOut", "handsOut", "balance", "sway", "tipping",
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub apart: f64,
    pub stride: f64,
    pub lift: f64,
    pub toes: f64,
    pub bob: f64,
    pub tip: f64,
    pub twist: f64,
    pub rise: f64,
    pub lean: f64,
    pub shoulders: f64,
    pub head: f64,
    pub swing: f64,
    pub ahead: f64,
    pub out: f64,
    pub elbow: f64,
    pub elbow_ahead: f64,
    pub elbow_behind: f64,
    pub forearm: f64,
    pub elbows_out: f64,
    pub hands_out: f64,
    pub balance: f64,
    pub sway: f64,
    pub tipping: f64,
}
impl Style {
    pub const fn of(v: [f64; 23]) -> Style {
        let [apart, stride, lift, toes, bob, tip, twist, rise, lean, shoulders, head, swing, ahead, out, elbow, elbow_ahead, elbow_behind, forearm, elbows_out, hands_out, balance, sway, tipping] = v;
        Style { apart, stride, lift, toes, bob, tip, twist, rise, lean, shoulders, head, swing, ahead, out, elbow, elbow_ahead, elbow_behind, forearm, elbows_out, hands_out, balance, sway, tipping }
    }
    pub const fn list(&self) -> [f64; 23] {
        [
            self.apart, self.stride, self.lift, self.toes, self.bob, self.tip, self.twist, self.rise, self.lean, self.shoulders, self.head, self.swing, self.ahead, self.out, self.elbow, self.elbow_ahead, self.elbow_behind, self.forearm,
            self.elbows_out, self.hands_out, self.balance, self.sway, self.tipping,
        ]
    }
}
/// The walk's, the jog's, the sprint's (today's `STYLE`).
pub const STYLE: [Style; 3] = [
    Style::of([0.65, 1.04, 0.5, 0.0, 0.65, 0.6, 0.35, -0.5, 0.0, 0.65, 3.0, 0.7, -2.0, 2.5, -19.0, 0.0, 8.0, 0.4, -4.0, 21.0, 5.5, 0.0, 0.3]),
    Style::of([0.8, 1.12, 1.2, 1.0, 1.15, 0.95, 0.9, 0.25, -4.0, 1.4, 5.0, 1.1, -2.0, -2.5, -23.0, 16.0, 10.0, 0.5, 0.0, 4.0, 5.0, 1.0, 1.0]),
    Style::of([1.0, 1.06, 1.3, 0.0, 1.6, 1.5, 1.55, 1.5, -5.5, 1.15, 6.0, 1.15, -8.0, 0.0, -19.0, 7.0, -9.0, 1.8, 0.0, 0.0, 13.5, 0.0, 1.0]),
];
/// What he is like, over those settings (today's `TRAITS`): how much of him moves, how long his steps are (shares); his lean, degrees; how
/// broadly he holds himself (a share); his elbows' bend, degrees; -1 light on his feet, 1 heavy; how much he answers to what he feels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traits {
    pub energy: f64,
    pub stride: f64,
    pub lean: f64,
    pub width: f64,
    pub arms: f64,
    pub weight: f64,
    pub senses: f64,
}
pub const TRAITS: Traits = Traits { energy: 1.0, stride: 1.0, lean: 0.0, width: 1.0, arms: 0.0, weight: 0.0, senses: 1.0 };
/// What he feels: gathering speed (under 0: braking) and turning (to his left; under 0: his right), m/s²; the ground rising ahead of him, a
/// grade; how tired he is, 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Felt {
    pub push: f64,
    pub veer: f64,
    pub climb: f64,
    pub tired: f64,
}

/// How much he puts into it by his speed, m/s: 0 an easy walk, 1 a jog, 2 a sprint; a little more or less within each.
const VIGOUR: [[f64; 2]; 9] = [[0.8, -0.1], [1.5, 0.0], [2.0, 0.05], [3.0, 0.97], [3.8, 1.02], [4.2, 1.06], [5.4, 1.94], [6.0, 2.0], [8.4, 2.1]];
fn along(line: &[[f64; 2]], v: f64) -> f64 {
    line.iter().enumerate().fold(0.0, |was, (k, [at, d])| if k > 0 { mix(was, *d, between(line[k - 1][0], *at, v)) } else { *d })
}
/// (A stride pushes him on and holds him back by itself, under 1.5 m/s²: nothing he answers to.)
fn beyond(a: f64) -> f64 {
    sign(a) * most(0.0, a.abs() - 1.5)
}

/// A style at a speed: the gaits' settings, and how far he leans into a turn, degrees (`bank`), his hips, cm (`inward`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Styled {
    pub s: Style,
    pub bank: f64,
    pub inward: f64,
}
/// At a speed, m/s, with what he feels (today's `styleAt`).
pub fn style_at(speed: f64, felt: &Felt) -> Styled {
    let Traits { energy, stride, lean, width, arms, weight, senses } = TRAITS;
    let (push, veer) = (beyond(felt.push) * senses, beyond(felt.veer) * senses);
    let up = clamp(felt.climb * senses, -0.6, 0.6);
    let (rising, falling) = (most(0.0, up), most(0.0, -up));
    let tired = between(0.25, 0.9, felt.tired) * senses * (1.0 - between(2.0, 3.0, speed));
    let v = clamp(along(&VIGOUR, speed) + clamp(0.03 * push + 0.6 * rising, -0.2, 0.2), -0.2, 2.2);
    let (walk, jog, sprint) = (STYLE[0].list(), STYLE[1].list(), STYLE[2].list());
    let s = Style::of(std::array::from_fn(|k| if v < 1.0 { mix(walk[k], jog[k], v) } else { mix(jog[k], sprint[k], v - 1.0) }));
    let livelier = |share: f64| 1.0 + (energy - 1.0) * share;
    let long = stride * stride - 1.0;
    let s = Style {
        apart: s.apart * width,
        stride: s.stride * stride * (1.0 - 0.5 * rising - 0.25 * falling) * (1.0 - 0.06 * tired),
        lift: s.lift * livelier(0.3) * (1.0 - 0.25 * weight) * (1.0 - 0.15 * tired) + 0.8 * rising,
        bob: s.bob * livelier(0.5) * (1.0 + 0.3 * weight) * (1.0 + long),
        tip: s.tip * livelier(0.8),
        twist: s.twist * livelier(0.8) * stride,
        tipping: s.tipping * livelier(0.6) * (1.0 + 0.3 * weight),
        shoulders: s.shoulders * livelier(0.8) * stride,
        swing: s.swing * livelier(0.8) * stride * (1.0 - 0.15 * weight) * (1.0 - 0.2 * tired),
        forearm: s.forearm * livelier(0.6),
        rise: s.rise - 3.0 * long - 2.0 * weight - rising - 3.0 * falling - 0.6 * tired,
        lean: s.lean + lean + clamp(0.5 * push, -6.0, 6.0) + 24.0 * rising + 4.0 * tired,
        head: s.head - 5.0 * tired,
        balance: s.balance - 0.35 * lean + clamp(0.8 * push, -10.0, 4.0) + 4.0 * rising,
        sway: s.sway + 2.0 * (width - 1.0),
        out: s.out + 8.0 * (width - 1.0),
        elbows_out: s.elbows_out + 15.0 * (width - 1.0),
        elbow: s.elbow + arms,
        ..s
    };
    Styled { s, bank: clamp(0.7 * veer, -9.0, 9.0), inward: clamp(0.7 * veer, -6.0, 6.0) }
}

/// About where his arms swing from, degrees ahead, walking and running; how high his hips are on the whole, m.
const ARMS: [f64; 2] = [4.0, -16.0];
const HIPS: [f64; 2] = [0.945, 0.935];
/// How bent his elbows are on the whole, degrees, by his speed; how straight and how folded the settings may make them.
const ELBOWS: [[f64; 2]; 4] = [[2.0, 35.0], [3.2, 92.0], [4.8, 113.0], [6.0, 98.0]];
const FOLDS: [f64; 2] = [3.0, 150.0];

/// A moment in a style: his bones' turns, his hips, his ankles (from where he is, the way he faces).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub turns: [Quat; KEPT],
    pub hips: V3,
    pub ankles: [V3; 2],
}
/// A kept bone's turn.
pub(super) fn at(b: usize) -> usize {
    kept_of(b).unwrap_or(0)
}
/// An arm in a style: swung, bent, turned out.
fn arm(turns: &mut [Quat; KEPT], s: &Styled, i: usize, run: f64, elbows: f64) {
    let Styled { s, .. } = s;
    let out = if i == 1 { -1.0 } else { 1.0 };
    let [upper, lower, hand] = [Sided::UpperArm, Sided::LowerArm, Sided::Hand].map(|b| at(sided(b, i)));
    let by = |turns: &mut [Quat; KEPT], i: usize, q: Quat| turns[i] = times(q, turns[i]);
    let down = turn(turns[upper], [0.0, -1.0, 0.0]);
    let now = atan2(down[2], most(0.15, -down[1]));
    let off = now - mix(ARMS[0], ARMS[1], run) * RAD;
    let more = off * (s.swing - 1.0) + s.ahead * RAD;
    let [shoulder, elbow, wrist] = [Sided::UpperArm, Sided::LowerArm, Sided::Hand].map(|b| reference(sided(b, i)));
    let bones = |turns: &[Quat; KEPT]| (turn(turns[upper], sub(elbow, shoulder)), turn(turns[lower], sub(wrist, elbow)));
    let (a, b) = bones(turns);
    let bent = acos(clamp(dot(unit(a), unit(b)), -1.0, 1.0)) / RAD;
    let set = s.elbow + s.elbow_ahead * between(0.0, 0.5, off) + s.elbow_behind * between(0.0, 0.5, -off) + (bent - elbows) * (s.forearm - 1.0);
    let fold = clamp(set, least(0.0, FOLDS[0] - bent), most(0.0, FOLDS[1] - bent));
    let whole = times(turn_z(out * s.out * RAD), turn_x(-more));
    by(turns, upper, whole);
    for b in [lower, hand] {
        by(turns, b, times(whole, turn_x(-fold * RAD)));
    }
    let hands = about(unit(turn(turns[upper], [0.0, 1.0, 0.0])), out * s.hands_out * RAD);
    for b in [upper, lower, hand] {
        by(turns, b, hands);
    }
    let (a, b) = bones(turns);
    let pointing = about(unit(add(a, b)), out * s.elbows_out * RAD);
    for b in [upper, lower, hand] {
        by(turns, b, pointing);
    }
    for b in [Sided::UpperLeg, Sided::LowerLeg, Sided::Foot, Sided::Toes] {
        by(turns, at(sided(b, i)), turn_y(out * s.toes * RAD));
    }
}
/// Today's `styled`; no style: the moment as it was recorded.
pub fn styled(m: &Moment, style: Option<&Styled>, speed: f64) -> Held {
    let ankles = [0, 1].map(|side| joint_at(&m.turns, m.hips, sided(Sided::Foot, side)));
    let Some(style) = style else { return Held { turns: m.turns, hips: m.hips, ankles } };
    let s = &style.s;
    let run = between(2.0, 3.0, speed);
    let mut turns = m.turns;
    let yaw = |turns: &[Quat; KEPT], b: usize| {
        let z = turn(turns[at(b)], [0.0, 0.0, 1.0]);
        atan2(z[0], z[2])
    };
    let roll = |turns: &[Quat; KEPT], b: usize| {
        let x = turn(turns[at(b)], [1.0, 0.0, 0.0]);
        atan2(x[1], long([x[0], x[2]]))
    };
    let on = tanh((ankles[1][1] - ankles[0][1]) / 0.12);
    let hips = roll(&turns, bone::HIPS);
    turns[0] = times(times(turn_y(yaw(&turns, bone::HIPS) * (s.twist - 1.0)), turn_z(hips * (s.tip - 1.0))), turns[0]);
    for (b, k) in [(bone::SPINE, 0.5), (bone::CHEST, 1.0), (bone::UPPER_CHEST, 1.0)] {
        let q = times(turn_z(roll(&turns, b) * (s.tipping - 1.0) - k * style.bank * RAD), times(turn_y(yaw(&turns, b) * (s.shoulders - 1.0)), turn_x(k * s.lean * RAD)));
        turns[at(b)] = times(q, turns[at(b)]);
    }
    turns[at(bone::NECK)] = times(times(turn_z(-0.5 * style.bank * RAD), turn_x((0.5 * s.lean - 0.5 * s.head) * RAD)), turns[at(bone::NECK)]);
    turns[at(bone::HEAD)] = times(turn_x(-s.head * RAD), turns[at(bone::HEAD)]);
    let elbows = along(&ELBOWS, speed);
    for i in 0..2 {
        arm(&mut turns, style, i, run, elbows);
    }
    let rest = mix(HIPS[0], HIPS[1], run);
    let hips = [m.hips[0] + (s.sway * on + style.inward) / 100.0, rest + (m.hips[1] - rest) * s.bob + s.rise / 100.0, m.hips[2]];
    let placed = ankles.map(|[x, y, z]| [x * s.apart, 0.095 + (y - 0.095) * s.lift, m.hips[2] + (z - m.hips[2]) * s.stride - s.balance / 100.0]);
    Held { turns, hips, ankles: placed }
}
