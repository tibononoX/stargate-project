//! The wall between the Tel'tak's pod room and its hold, and the door in its middle (the owner, 2026-12-27): three leaves of a mottled grey blue, the upper one between the two lower ones' round
//! shoulders, a few pale lines let into them, set back from the pod room's wall (the owner, 2026-12-28: "the center door inside is a bit renfoncée, the panel to open it is on the perpendicular wall on its
//! left"). Measured on S04E12, 24:37 and 24:52, and the owner's still from the pod room (docs/TELTAK_PLAN.md). In the unit.
use super::fit::{Fit, on};
use super::paint;
use super::room::{FLOOR, middle, section};
use super::shape::SCALE;
use crate::jumper::mesh::{Level, Mesh, mat, mul};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// How far along the ship it is, how much further fore its face is on the pod room's side, how much further aft the hold's; where its leaves are; its doorway: from side to side, how high.
pub const AT: f64 = -1.0;
pub const HALF: f64 = 0.055;
pub const BACK: f64 = 0.20;
pub const LEAVES: f64 = AT - 0.145;
pub const DOOR: P2 = [-0.355, 0.355];
pub const DOOR_HIGH: f64 = -0.20;
/// How high its signs go on the hold's side: a gold beam from wall to wall over that, over the door.
pub const OVER: f64 = DOOR_HIGH + 0.015;
/// Where the lower leaves' round shoulders begin, by the door's middle and by its posts.
const SHOULDERS: P2 = [-1.224, -0.728];
/// Half how thick a leaf is.
pub const LEAF: f64 = 0.016;

/// The wall's two faces, the doorway's own sides.
pub fn bulkhead(f: &Fit) {
    let [l, r] = DOOR;
    for (z, way) in [(AT + HALF, 1.0), (AT - BACK, -1.0)] {
        let [_, knee, top, mid] = section(z + way * 1e-6);
        // (How high its ceiling is there; how far out its lower part goes at its top: as the side walls lean in.)
        let high = |x: f64| mid[1] + (top[1] - mid[1]) * x / top[0];
        let (low, over) = if way > 0.0 { ((paint::ROOM, mat::ROOM), (paint::ROOM, mat::ROOM)) } else { ((paint::GILT, mat::SCRIPT), (paint::SMOKE, mat::ROOM)) };
        let (out, split) = (knee[0], if way > 0.0 { knee[1] } else { OVER });
        let far = out + (top[0] - out) * (split - knee[1]) / (top[1] - knee[1]);
        let face = [0.0, 0.0, way];
        for side in [1.0, -1.0] {
            let at = |[x, y]: P2| on(side, [x, y, z]);
            let lay = |c: &[P2], paint: (V3, f64)| f.piece(&c.iter().map(|q| at(*q)).collect::<Vec<_>>(), middle(z + 2.0 * way), paint);
            lay(&[[r, FLOOR], [out, FLOOR], [out, knee[1]], [r, knee[1]]], low);
            if split > knee[1] {
                lay(&[[r, knee[1]], [out, knee[1]], [far, split], [r, split]], low);
            }
            lay(&[[r, split], [far, split], [top[0], top[1]], [r, high(r)]], over);
            lay(&[[0.0, DOOR_HIGH], [r, DOOR_HIGH], [r, high(r)], [0.0, mid[1]]], over);
            // A plated post either side of the door, on the hold's side: on the other two arches are.
            if way < 0.0 {
                f.plated([at([r + 0.07, FLOOR]), at([r + 0.07, DOOR_HIGH + 0.015])], [0.2, 0.07], face);
            }
        }
        let at = |[x, y]: P2| on(1.0, [x, y, z]);
        if way > 0.0 {
            f.plated([at([l, DOOR_HIGH + 0.07]), at([r, DOOR_HIGH + 0.07])], [0.16, 0.07], face);
        } else {
            // (Smooth, from wall to wall, a broader lip along its foot.)
            let (y, x) = (OVER + 0.075, far - 0.06);
            f.bar([at([-x, y]), at([x, y])], [0.17, 0.09], face, (paint::GILT, mat::GILT));
            f.bar([at([-x, y - 0.052]), at([x, y - 0.052])], [0.05, 0.12], face, (paint::GILT, mat::GILT));
        }
    }
    let inner = |c: [P2; 2], seen: P2| {
        let [a, b] = c;
        f.piece(
            &[on(1.0, [a[0], a[1], AT - BACK]), on(1.0, [b[0], b[1], AT - BACK]), on(1.0, [b[0], b[1], AT + HALF]), on(1.0, [a[0], a[1], AT + HALF])],
            on(1.0, [seen[0], seen[1], AT]),
            (mul(paint::ROOM, 0.6), mat::ROOM),
        );
    };
    let mid = [(l + r) / 2.0, 0.0];
    inner([[l, FLOOR], [l, DOOR_HIGH]], mid);
    inner([[r, FLOOR], [r, DOOR_HIGH]], mid);
    inner([[l, DOOR_HIGH], [r, DOOR_HIGH]], mid);
    f.piece(
        &[on(1.0, [l, FLOOR, AT - BACK]), on(1.0, [r, FLOOR, AT - BACK]), on(1.0, [r, FLOOR, AT + HALF]), on(1.0, [l, FLOOR, AT + HALF])],
        on(1.0, [mid[0], 0.0, AT]),
        (paint::DECK, mat::DECKED),
    );
}
/// The pale lines let into its leaves, long bows that cross, right over it (the owner, 2026-12-28, drawn over their still from the pod room: the two that go on behind who stands there): each by its two
/// ends and its middle, across and up; how wide they are, m.
const LINES: [[P2; 3]; 3] =
    [[[-0.035, DOOR_HIGH], [0.180, -1.00], [0.222, FLOOR]], [[0.355, -0.695], [0.005, -1.105], [-0.355, -1.645]], [[-0.355, -1.140], [0.0, -1.025], [0.355, -0.965]]];
const LINE: f64 = 0.010;
/// Those of a leaf: as much of each as is on it, a hair out of its face.
fn lines(f: &Fit, k: usize, at: &dyn Fn(P2) -> V3, seen: V3) {
    let paint = (paint::LINED, mat::ROOM);
    // (Which leaf a place is on, up to their edges; else none.)
    let of = |[x, y]: P2| {
        let t = ((x.abs() - DOOR[1]) / DOOR[1]).clamp(-1.0, 0.0);
        let high = SHOULDERS[0] + (SHOULDERS[1] - SHOULDERS[0]) * (1.0 - t * t).sqrt();
        if y > high + 0.003 {
            0
        } else if y > high - 0.003 || x.abs() < 0.003 {
            9
        } else if x > 0.0 {
            1
        } else {
            2
        }
    };
    const FINE: usize = 160;
    for [a, m, b] in LINES {
        let place = |n: f64| {
            let t = n / FINE as f64;
            let [p, q, r] = [(1.0 - t) * (1.0 - 2.0 * t), 4.0 * t * (1.0 - t), t * (2.0 * t - 1.0)];
            [0, 1].map(|i| a[i] * p + m[i] * q + b[i] * r)
        };
        let off = |n: usize, by: f64| {
            let (p, [c, d]) = (place(n as f64), [n as f64 - 0.5, n as f64 + 0.5].map(place));
            let [x, y] = [d[0] - c[0], d[1] - c[1]];
            at([p[0] - y / x.hypot(y) * by, p[1] + x / x.hypot(y) * by])
        };
        let mut from = None;
        for n in 0..=FINE {
            let there = n < FINE && of(place(n as f64)) == k && of(place(n as f64 + 1.0)) == k;
            match from {
                None if there => from = Some(n),
                Some(a) if !there || n - a >= 12 => {
                    let half = 0.5 * LINE / SCALE;
                    f.piece(&[off(a, -half), off(n, -half), off(n, half), off(a, half)], seen, paint);
                    from = there.then_some(n);
                }
                _ => {}
            }
        }
    }
}
/// The door's three leaves, shut: the upper one, port's, starboard's.
pub fn leaves(level: Level) -> [Vec<f32>; 3] {
    let ([l, r], mid) = (DOOR, (DOOR[0] + DOOR[1]) / 2.0);
    let n = [20, 8, 4, 2][level];
    // (Its shoulder, from its post over to the middle: a quarter of an ellipse.)
    let round = |post: f64| -> Vec<P2> {
        let a = |k: usize| PI / 2.0 * k as f64 / n as f64;
        (0..=n).map(|k| [post + (mid - post) * sin(a(k)), SHOULDERS[0] + (SHOULDERS[1] - SHOULDERS[0]) * cos(a(k))]).collect()
    };
    std::array::from_fn(|k| {
        let to = Mesh::new(level);
        let f = Fit { to: &to, level };
        for way in [1.0, -1.0] {
            let at = |[x, y]: P2| on(1.0, [x, y, LEAVES + way * LEAF]);
            let seen = middle(LEAVES + 5.0 * way);
            // (How wide the dark is by its edge: a fine line from the pod room, a broad one from the hold.)
            let dark = if way > 0.0 { 0.0032 } else { 0.0065 };
            let paint = (mul(paint::POD, 0.72), mat::STEEL);
            for post in [(l, k != 1), (r, k != 2)].into_iter().filter(|p| p.1).map(|p| p.0) {
                let arc = round(post);
                for w in arc.windows(2) {
                    let end = if k == 0 { DOOR_HIGH } else { FLOOR };
                    f.piece(&[at([w[0][0], end]), at([w[1][0], end]), at(w[1]), at(w[0])], seen, paint);
                    // (Its edge, dark, as wide all along.)
                    let edge = |[x, y]: P2, by: f64| {
                        let [a, b] = [(x - post) / (mid - post).powi(2), (y - SHOULDERS[0]) / (SHOULDERS[1] - SHOULDERS[0]).powi(2)];
                        let by = if k == 0 { by } else { -by } / a.hypot(b);
                        on(1.0, [x + by * a, y + by * b, LEAVES + way * (LEAF + 0.002)])
                    };
                    f.piece(&[edge(w[0], 0.0), edge(w[1], 0.0), edge(w[1], dark), edge(w[0], dark)], seen, (paint::BLACK, mat::ROOM));
                }
            }
            // (On the pod room's side alone: the hold's is plain, S04E12, 24:37 and 24:52.)
            if level < 2 && way > 0.0 {
                lines(&f, k, &|[x, y]| on(1.0, [x, y, LEAVES + way * (LEAF + 0.0025)]), seen);
            }
            if k > 0 {
                let x = mid + if k == 1 { 0.5 * dark } else { -0.5 * dark };
                f.bar([at([x, FLOOR]), at([x, SHOULDERS[0]])], [dark * SCALE, 0.003], [0.0, 0.0, way], (paint::BLACK, mat::ROOM));
            }
        }
        to.data()
    })
}
