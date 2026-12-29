//! An arm of a pose (today's `posed`, its arms): by its joints; from there to what its hand holds, or clear of himself and of what he stands by.
use super::{Clear, Gently, Grip, Hold, Posed, Posing, limb};
use crate::person::model::Model;
use crate::person::math::{NO_TURN, Quat, V3, across, add, add_k, arc, blend, clamp, cross, dot, facing, least, length, mix, scale, sub, times, turn, turn_x, turn_y, turn_z, undo, unit};
use crate::person::skeleton::{BONES, Sided, bone, sided};
use base::sums::{atan2, cos, sin};

/// From one way an elbow points to another, round the arm's line `axis`, by way of `outward`.
fn swept(a: V3, b: V3, t: f64, axis: V3, outward: V3) -> V3 {
    let x = unit(across(outward, axis));
    let y = cross(axis, x);
    let angle = |v: V3| atan2(dot(v, y), dot(v, x));
    let at = mix(angle(a), angle(b), t);
    add_k(scale(x, cos(at)), y, sin(at))
}

/// How far a hand keeps from the middle of a thigh, and how wide and deep his hips are to it, m (on the average man).
const THIGH: f64 = 0.135;
const WIDE: f64 = 0.215;
const DEEP: f64 = 0.185;
const LOW: f64 = -0.16;
const HIGH: f64 = 0.4;
/// What a place of a hand must move by to be clear of his hips and thighs.
fn clear_of_him(p: V3, turns: &[Quat; BONES], at: &[V3; BONES], size: f64) -> V3 {
    let mut by = [0.0; 3];
    let own = turn(undo(turns[0]), sub(p, at[0]));
    if own[1] > LOW * size && own[1] < HIGH * size {
        let round = base::sums::length([own[0] / (WIDE * size), own[2] / (DEEP * size)]);
        // (Gently in at its ends.)
        let share = least(least(1.0, (own[1] / size - LOW) / 0.08), (HIGH - own[1] / size) / 0.12);
        if round < 1.0 && round > 0.05 {
            by = add(by, turn(turns[0], [own[0] * (1.0 / round - 1.0) * share, 0.0, own[2] * (1.0 / round - 1.0) * share]));
        }
    }
    for side in 0..2 {
        let (a, b) = (at[sided(Sided::UpperLeg, side)], at[sided(Sided::LowerLeg, side)]);
        let bone = sub(b, a);
        let along = clamp(dot(sub(add(p, by), a), bone) / dot(bone, bone), 0.0, 1.0);
        let off = sub(add(p, by), add_k(a, bone, along));
        let far = length(off);
        if far < THIGH * size && far > 1e-4 {
            by = add_k(by, off, (THIGH * size) / far - 1.0);
        }
    }
    by
}

impl Posing<'_> {
    /// An arm to where its wrist should be, its elbow that way.
    fn reach(&mut self, [arm, fore, hand]: [usize; 3], wrist: V3, elbow: V3) {
        let offsets = &self.model.offsets;
        let (upper, lower, _) = limb(self.places[arm], wrist, length(offsets[fore]), length(offsets[hand]), elbow, true);
        self.turns[arm] = upper;
        self.turns[fore] = lower;
        for b in [fore, hand] {
            self.place(b);
        }
    }
    /// The way his elbow points, his arm as it is; and out, down and back: where an elbow goes from one way to another, never in through him.
    fn elbow_ways(&self, side: usize) -> [V3; 2] {
        let s = if side == 1 { -1.0 } else { 1.0 };
        let [arm, fore, hand] = [Sided::UpperArm, Sided::LowerArm, Sided::Hand].map(|b| sided(b, side));
        let crook = add(across(sub(self.places[fore], self.places[arm]), unit(sub(self.places[hand], self.places[arm]))), turn(self.turns[arm], [0.0, 0.0, -0.02]));
        [crook, turn(self.turns[bone::UPPER_CHEST], [s, -0.7, -0.4])]
    }
    /// His hand to what it holds, from where it is by his joints (`elbow_ways`); the way his elbow points then.
    fn grips(&mut self, side: usize, g: &Grip, [crook, outward]: [V3; 2]) -> V3 {
        let (s, share) = (if side == 1 { -1.0 } else { 1.0 }, g.share);
        let [arm, fore, hand, fingers] = [Sided::UpperArm, Sided::LowerArm, Sided::Hand, Sided::Fingers].map(|b| sided(b, side));
        // The hand as it holds: its fingers along y, down; its palm towards his middle.
        let y = scale(unit(g.fingers), -1.0);
        let inward = unit(across(g.palm, y));
        let x = scale(inward, -s);
        let held = facing(x, y, cross(x, y));
        // (On his forearm, it turns from one way to the other as a wrist does.)
        let own = times(undo(self.turns[fore]), self.turns[hand]);
        let from = self.places[hand];
        let wrist = sub(g.at, turn(held, self.model.offsets[fingers]));
        let mut pole = g.elbow;
        self.reach([arm, fore, hand], wrist, pole);
        let then = times(undo(self.turns[fore]), held);
        if share < 0.999 {
            // (Round his shoulder, not through it.)
            let (a, b) = (sub(from, self.places[arm]), sub(wrist, self.places[arm]));
            let to = add_k(self.places[arm], turn(blend(NO_TURN, arc(unit(a), unit(b)), share), unit(a)), mix(length(a), length(b), share));
            pole = swept(crook, g.elbow, share, unit(sub(to, self.places[arm])), outward);
            self.reach([arm, fore, hand], to, pole);
        }
        self.turns[hand] = times(self.turns[fore], blend(own, then, share));
        pole
    }
    pub(super) fn arm(&mut self, side: usize, hold: &Hold, clear: Option<Clear>, gently: &mut Option<Gently>) {
        let (size, chest) = (self.model.size, bone::UPPER_CHEST);
        let s = if side == 1 { -1.0 } else { 1.0 };
        let a = hold.arms[side];
        let [blade, arm, fore, hand, thumb, fingers, tips] = [Sided::Shoulder, Sided::UpperArm, Sided::LowerArm, Sided::Hand, Sided::Thumb, Sided::Fingers, Sided::Fingertips].map(|b| sided(b, side));
        let knuckles = self.model.offsets[fingers];
        self.place(blade);
        self.turns[blade] = times(self.turns[chest], times(turn_z(s * (a.up + hold.breath * 2.0)), turn_y(-s * a.ahead)));
        self.place(arm);
        self.turns[arm] = times(times(times(self.turns[chest], turn_z(s * a.out)), turn_x(-a.flex)), turn_y(-s * a.turn));
        self.turns[fore] = times(self.turns[arm], turn_x(-a.elbow));
        self.turns[hand] = times(times(self.turns[fore], turn_y(-s * a.roll)), times(turn_z(-s * a.wrist), turn_x(-0.06)));
        for b in [fore, hand] {
            self.place(b);
        }
        let g = hold.grips[side].filter(|g| g.share > 0.001);
        let share = g.map_or(0.0, |g| g.share);
        // Where his hand is by his joints; from there to what it holds, or clear of himself and of what he stands by.
        let ways = self.elbow_ways(side);
        let outward = ways[1];
        let pole = g.map_or(ways[0], |g| self.grips(side, &g, ways));
        let own = self.places[hand];
        let tip = turn(self.turns[hand], scale(knuckles, 1.4));
        let mut push = [0.0; 3];
        for _ in 0..2 {
            if share >= 0.999 {
                break;
            }
            let points = [add(own, push), add(add(own, push), tip)];
            let by = points.map(|p| add(clear_of_him(p, &self.turns, &self.places, size), clear.map_or([0.0; 3], |clear| clear(p))));
            let by = if length(by[0]) > length(by[1]) { by[0] } else { by[1] };
            if length(by) < 1e-4 {
                break;
            }
            push = add_k(push, by, 1.0 - share);
        }
        if let Some(gently) = gently {
            push = turn(self.turns[chest], gently(side, turn(undo(self.turns[chest]), push)));
        }
        if length(push) > 1e-4 {
            // (Its elbow goes out the further it has to move: never across him.)
            let (wrist, held) = (self.turns[fore], self.turns[hand]);
            self.reach([arm, fore, hand], add(own, push), add_k(unit(pole), outward, 0.8 * least(1.0, length(push) / (0.1 * size))));
            self.turns[hand] = times(self.turns[fore], times(undo(wrist), held));
        }
        self.place(thumb);
        self.place(fingers);
        self.turns[fingers] = times(self.turns[hand], turn_z(-s * a.fist));
        self.place(tips);
        self.turns[tips] = times(self.turns[fingers], turn_z(-s * a.fist * 1.15));
        self.turns[thumb] = times(self.turns[hand], times(turn_x(a.fist * 0.12), turn_z(-s * a.fist * 0.4)));
    }
}
/// Someone in a pose already made, one hand put out to what it holds (`g`), its fingers closed by so much (`fist`, radians), its first finger out of them as `points` has it: nothing else of him moves.
pub fn put_out(model: &Model, pose: &Posed, side: usize, g: &Grip, (fist, points): (f64, f64)) -> Posed {
    if g.share <= 0.0 {
        return *pose;
    }
    let mut p = Posing { model, turns: pose.turns, places: pose.at };
    let [hand, thumb, fingers, tips] = [Sided::Hand, Sided::Thumb, Sided::Fingers, Sided::Fingertips].map(|b| sided(b, side));
    let s = if side == 1 { -1.0 } else { 1.0 };
    let within = |of: usize, b: usize| times(undo(pose.turns[of]), pose.turns[b]);
    p.grips(side, g, p.elbow_ways(side));
    // (Its fingers from how they were in it to how they hold.)
    for (of, b, to) in [(hand, fingers, turn_z(-s * fist)), (fingers, tips, turn_z(-s * fist * 1.15)), (hand, thumb, times(turn_x(fist * 0.12), turn_z(-s * fist * 0.4)))] {
        p.place(b);
        p.turns[b] = times(p.turns[of], blend(within(of, b), to, g.share));
    }
    let mut pointed = pose.points;
    pointed[side] = mix(pointed[side], points, g.share);
    Posed { turns: p.turns, at: p.places, points: pointed }
}
