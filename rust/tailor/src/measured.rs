//! His measures as a tailor takes them, m, and where cloth is laid round him.
use crate::body::Body;
use crate::v::{P, Q, add_k, cross, dot, lerp, scale, sub, unit};

pub struct Measured {
    /// How large he is beside the average man.
    pub size: f32,
    /// His neck's side on his shoulder, and his shoulder's end.
    pub neck: P,
    pub tip: P,
    /// His arm: shoulder, elbow, wrist (the left; the right is its mirror).
    pub arm: [P; 3],
    /// His leg: hip, knee, ankle.
    pub leg: [P; 3],
    pub neck_at: P,
    /// Where his belt goes, his crotch, and his boots' top: how high.
    pub waist: f32,
    pub crotch: f32,
    pub boot: f32,
    pub chest_round: f32,
    pub waist_round: f32,
    pub hip_round: f32,
    pub wrist_round: f32,
    pub calf_round: f32,
}
impl Measured {
    pub fn of(b: &Body) -> Measured {
        let size = b.stood.size as f32;
        let j = |n: &str| b.joint(n);
        let (hips, neck_at) = (j("hips"), j("neck"));
        let arm = ["leftUpperArm", "leftLowerArm", "leftHand"].map(j);
        let leg = ["leftUpperLeg", "leftLowerLeg", "leftFoot"].map(j);
        // (The top of his shoulder, so far aside: the highest of it from behind to ahead.)
        let top = |x: f32| {
            let mut best = [x, 0.0, 0.0];
            for k in -12..=8 {
                let z = arm[0][2] + 0.01 * k as f32;
                // (From under his jaw.)
                let mut y = neck_at[1] + 0.035 * size;
                while y > hips[1] && b.far.at([x, y, z]).0 > 0.001 {
                    y -= 0.002;
                }
                if y > best[1] {
                    best = [x, y, z];
                }
            }
            best
        };
        let waist = hips[1] + 0.065 * size;
        let middle = |y: f32| [0.0, y, hips[2]];
        let up = [0.0, 1.0, 0.0];
        let mut crotch = hips[1];
        while (-8..=8).any(|k| b.far.at([0.0, crotch, hips[2] + 0.01 * k as f32]).0 < 0.004) && crotch > 0.3 {
            crotch -= 0.002;
        }
        // (A little over where cloth would first meet between his legs: it is cut to be drawn down.)
        crotch += 0.02 * size;
        let boot = 0.235 * size;
        let shin = |y: f32| crate::v::mix(leg[1], leg[2], (leg[1][1] - y) / (leg[1][1] - leg[2][1]));
        let down = unit(sub(arm[2], arm[1]));
        let chest = arm[0][1] - 0.13 * size;
        Measured {
            size,
            neck: top(0.078 * size),
            tip: top(arm[0][0] + 0.012 * size),
            arm,
            leg,
            neck_at,
            waist,
            crotch,
            boot,
            chest_round: b.round([0.0, chest, arm[0][2]], up, 0.215 * size).round,
            waist_round: b.round(middle(waist), up, 0.215 * size).round,
            hip_round: b.round(middle(hips[1] - 0.05 * size), up, 0.225 * size).round,
            wrist_round: b.round(add_k(arm[2], down, -0.02), down, 0.08).round,
            calf_round: b.round(shin(boot), up, 0.09).round,
        }
    }
    /// How high his trousers' waistband begins; and how high the jacket's own ends: the belt goes over it, the cloth hangs over the belt.
    pub fn belted(&self) -> f32 {
        self.waist - 0.035 * self.size
    }
    pub fn band(&self) -> f32 {
        self.waist + 0.027 * self.size
    }
    pub fn told(&self) -> String {
        let p = |p: P| format!("({:.3} {:.3} {:.3})", p[0], p[1], p[2]);
        format!(
            "size {:.3}; neck {} tip {} neck joint {}; arm {} {} {}; leg {} {} {}; waist {:.3} crotch {:.3} boot {:.3}; round: chest {:.3} waist {:.3} hips {:.3} wrist {:.3} calf {:.3}",
            self.size, p(self.neck), p(self.tip), p(self.neck_at), p(self.arm[0]), p(self.arm[1]), p(self.arm[2]), p(self.leg[0]), p(self.leg[1]), p(self.leg[2]), self.waist, self.crotch, self.boot,
            self.chest_round, self.waist_round, self.hip_round, self.wrist_round, self.calf_round
        )
    }
}
/// Where, so high, so far round him (0: behind, a quarter: his right, a half: ahead), cloth lies so far off his trunk.
pub fn round_him(b: &Body, middle: P, turn: f32, off: f32) -> P {
    let a = turn * std::f32::consts::TAU;
    let way = [-a.sin(), 0.0, -a.cos()];
    // (From outside in: there may be more than one surface within.)
    let mut r = 0.36;
    while r > 0.02 && b.far.at(add_k(middle, way, r)).0 > off {
        r -= 0.002;
    }
    add_k(middle, way, r)
}
/// Where cloth lies round his trunk, a quarter of the way round from `from`, by how high: as far apart along him as it is on the cloth, or it would begin in creases.
pub struct Quarter {
    foot: f32,
    lines: Vec<Vec<P>>,
}
impl Quarter {
    const EACH: f32 = 0.01;
    const MANY: usize = 24;
    pub fn of(b: &Body, [low, high]: Q, z: f32, [from, to]: Q, off: f32) -> Quarter {
        let lines = (0..=((high - low) / Quarter::EACH).ceil() as usize + 1)
            .map(|k| {
                let y = low + k as f32 * Quarter::EACH;
                let rough: Vec<P> = (0..=Quarter::MANY).map(|i| round_him(b, [0.0, y, z], lerp(from, to, i as f32 / Quarter::MANY as f32), off)).collect();
                let gone: Vec<f32> = rough.iter().scan((0.0, rough[0]), |(g, was), p| { *g += crate::v::length(sub(*p, *was)); *was = *p; Some(*g) }).collect();
                let all = gone[Quarter::MANY];
                (0..=Quarter::MANY)
                    .map(|i| {
                        let want = all * i as f32 / Quarter::MANY as f32;
                        let j = gone.partition_point(|g| *g < want).clamp(1, Quarter::MANY);
                        crate::v::mix(rough[j - 1], rough[j], ((want - gone[j - 1]) / (gone[j] - gone[j - 1]).max(1e-6)).clamp(0.0, 1.0))
                    })
                    .collect()
            })
            .collect();
        Quarter { foot: low, lines }
    }
    /// `share`: of the quarter.
    pub fn at(&self, y: f32, share: f32) -> P {
        let (k, i) = (((y - self.foot) / Quarter::EACH).clamp(0.0, self.lines.len() as f32 - 1.001), share.clamp(0.0, 0.9999) * Quarter::MANY as f32);
        let line = |l: &[P]| crate::v::mix(l[i as usize], l[i as usize + 1], i.fract());
        let p = crate::v::mix(line(&self.lines[k as usize]), line(&self.lines[k as usize + 1]), k.fract());
        [p[0], y, p[2]]
    }
}
/// Where along so much `room` a cloth `long` m long lies, so far from its upper end: all of what it has too much of is in its last hand's breadths, where it hangs or gathers.
pub fn slack(far: f32, long: f32, room: f32) -> f32 {
    let low = (6.0 * (long - room)).clamp(0.02, long);
    if far < long - low { far } else { long - low + (far - long + low) * (room - long + low) / low }
}
/// The two ends of a piece so high up on it.
pub fn ends(line: &[Q], v: f32) -> (f32, f32) {
    let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
    let v = v.clamp(line.iter().fold(f32::INFINITY, |l, p| l.min(p[1])) + 1e-4, line.iter().fold(f32::NEG_INFINITY, |h, p| h.max(p[1])) - 1e-4);
    for i in 0..line.len() {
        let (a, b) = (line[i], line[(i + 1) % line.len()]);
        if (a[1] - v) * (b[1] - v) <= 0.0 && a[1] != b[1] {
            let u = a[0] + (b[0] - a[0]) * (v - a[1]) / (b[1] - a[1]);
            (lo, hi) = (lo.min(u), hi.max(u));
        }
    }
    (lo, hi)
}
/// Round a limb of so many joints: `down` m from its first (past its last, on), turned from its outer side towards `ahead`, so far from its middle.
pub fn round_limb(joints: &[P], down: f32, turn: f32, r: f32) -> P {
    let mut left = down;
    let mut k = 0;
    loop {
        let d = sub(joints[k + 1], joints[k]);
        let l = crate::v::length(d);
        if left <= l || k + 2 == joints.len() {
            let axis = scale(d, 1.0 / l);
            let side = [joints[0][0].signum(), 0.35, 0.0];
            let out = unit(add_k(side, axis, -dot(side, axis)));
            let ahead = scale(cross(out, axis), -joints[0][0].signum());
            let c = add_k(joints[k], axis, left);
            return add_k(add_k(c, out, r * turn.cos()), ahead, r * turn.sin());
        }
        left -= l;
        k += 1;
    }
}
pub fn mirrored(p: P) -> P {
    [-p[0], p[1], p[2]]
}
