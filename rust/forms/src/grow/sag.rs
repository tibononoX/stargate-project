// A crown's boughs sunk under their own weight (docs/seeded-trees-plan/10, "Sagging boughs"; the Rust game's alone): each joint of a bough turned down
// about the one before it as a beam bends, by the wood it bears beyond, how far out that hangs and its own length, over its radius to the fourth, by its
// world's gravity; half of it kept, the tree has straightened the rest again with its reaction wood. Its trunks and its leader stand as they grew. Only
// where its joints are moves: how many there are, their order and their links stay as they were.
use base::sums::{atan2, length};

use super::{Skeleton, V3, add, cross, mul, rot, sub, unit};

/// A bough's turn (rad) for each m⁴ of what it bears times its reach and its length over its radius to the fourth, by 1 g: a beam's, 4 ρ g / E with green
/// wood's 900 kg/m³ and 7 GPa (some 5e-6), twice that for wood's creep under a load borne for years. So a broad crown's longest level bough sinks its tip
/// 0.97 m by 1 g as the middle one of 40 (22 of them 0.5 to 1.5 m, the thick ones less), 0.47 m by 0.5 g, 1.25 m by 2 g (`forms/tests/sag.rs`).
const BEND: f64 = 1e-5;
/// What it keeps of that turn: its reaction wood straightens the rest.
const KEPT: f64 = 0.5;
/// The most one joint turns, rad: a twig's own is never a hinge.
const MOST: f64 = 0.2;
/// The most a bough turns down from its foot on the trunk to its end, rad: a weeping crown is its own species', not its weight's.
const ALL: f64 = 0.3;

/// A turn as three columns, and where it takes the foot of its world.
#[derive(Clone, Copy)]
struct Moved {
    cols: [V3; 3],
    by: V3,
}
impl Moved {
    const NONE: Moved = Moved { cols: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], by: [0.0; 3] };
    fn at(&self, p: V3) -> V3 {
        add(self.by, add(add(mul(self.cols[0], p[0]), mul(self.cols[1], p[1])), mul(self.cols[2], p[2])))
    }
    /// Then turned about `pivot`, about `axis`, by `a`.
    fn turned(&self, pivot: V3, axis: V3, a: f64) -> Moved {
        Moved { cols: self.cols.map(|c| rot(c, axis, a)), by: add(pivot, rot(sub(self.by, pivot), axis, a)) }
    }
}

/// A crown's skeleton with its boughs sagging on a world of so much gravity (g): none at 0.
pub fn sagged(mut t: Skeleton, gravity: f64) -> Skeleton {
    let joints = &t.joints;
    let n = joints.len();
    if gravity <= 0.0 || n < 2 {
        return t;
    }
    // Each one's wood (its radius squared times its length, m³ but π) and where it hangs, summed over all it bears.
    let mut long = vec![0.0; n];
    let (mut wood, mut first) = (vec![0.0; n], vec![[0.0; 3]; n]);
    for i in 1..n {
        let on = joints[i].parent as usize;
        long[i] = length(sub(joints[i].p, joints[on].p));
        wood[i] = joints[i].r * joints[i].r * long[i];
        first[i] = mul(add(joints[i].p, joints[on].p), 0.5 * wood[i]);
    }
    for i in (1..n).rev() {
        let on = joints[i].parent;
        // (A joint comes after the one it grows from: a crown is grown so.)
        debug_assert!(on >= 0 && (on as usize) < i);
        if on > 0 {
            let on = on as usize;
            wood[on] += wood[i];
            first[on] = add(first[on], first[i]);
        }
    }
    // From its foot out, each joint's wood turned as the one before it was, then turned down about it, if it is a bough's.
    let mut moved = vec![Moved::NONE; n];
    let mut bent = vec![0.0; n];
    let mut sunk = vec![[0.0; 3]; n];
    sunk[0] = joints[0].p;
    for i in 1..n {
        let j = &joints[i];
        let on = j.parent as usize;
        let (mut m, mut so) = (moved[on], bent[on]);
        if j.order > 0 && wood[i] > 0.0 {
            let pivot = m.at(joints[on].p);
            let out = sub(m.at(mul(first[i], 1.0 / wood[i])), pivot);
            let level = [out[0], 0.0, out[2]];
            let reach = length(level);
            if reach > 1e-9 {
                // (Never past hanging straight down: its weight no longer turns it there.)
                let room = 0.5 * std::f64::consts::FRAC_PI_2 - 0.5 * atan2(-out[1], reach);
                let a = (KEPT * BEND * gravity * wood[i] * reach * long[i] / j.r.powi(4)).min(MOST).min(room).min(ALL - so).max(0.0);
                m = m.turned(pivot, unit(cross([0.0, 1.0, 0.0], level)), a);
                so += a;
            }
        }
        (moved[i], bent[i]) = (m, so);
        sunk[i] = m.at(j.p);
    }
    for (j, p) in t.joints.iter_mut().zip(sunk) {
        j.p = p;
    }
    t.top = t.joints.iter().fold(0f64, |s, j| s.max(j.p[1]));
    t
}
