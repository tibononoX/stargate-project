//! The wall between the Tel'tak's pod room and its hold, and the door in it, to port: three leaves of a mottled grey blue, the upper one between the two lower ones' round
//! shoulders. Measured on S04E12, 24:37 and 24:52 (docs/TELTAK_PLAN.md). In the unit.
use super::fit::{Fit, on};
use super::paint;
use super::room::{FLOOR, middle, section};
use crate::jumper::mesh::{Level, Mesh, mat, mul};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// How far along the ship it is, half its thickness; its doorway: from the ship's middle to port, how high.
pub const AT: f64 = -1.0;
pub const HALF: f64 = 0.055;
pub const DOOR: P2 = [0.33, 1.03];
pub const DOOR_HIGH: f64 = -0.24;
/// How high its signs go on the hold's side: a gold beam from wall to wall over that, over the door.
pub const OVER: f64 = DOOR_HIGH + 0.015;
/// Where the lower leaves' round shoulders begin, by the door's middle and by its posts.
const SHOULDERS: P2 = [-1.167, -0.623];
/// Half how thick a leaf is.
const LEAF: f64 = 0.016;

/// The wall's two faces, the doorway's own sides.
pub fn bulkhead(f: &Fit) {
    let [l, r] = DOOR;
    for (z, way) in [(AT + HALF, 1.0), (AT - HALF, -1.0)] {
        let s = section(z + way * 1e-6);
        let [_, knee, top, mid] = s;
        // (How high its ceiling is there.)
        let high = |x: f64| if x < top[0] { mid[1] + (top[1] - mid[1]) * x / top[0] } else { top[1] + (knee[1] - top[1]) * (x - top[0]) / (knee[0] - top[0]) };
        let at = |[x, y]: P2| on(1.0, [x, y, z]);
        let seen = middle(z + 4.0 * way);
        let (low, over) = if way > 0.0 { ((paint::ROOM, mat::ROOM), (paint::ROOM, mat::ROOM)) } else { ((paint::GILT, mat::SCRIPT), (paint::SMOKE, mat::ROOM)) };
        // (From where to where across, and how high, its lower part goes: as the side walls lean in.)
        let out = knee[0];
        let split = if way > 0.0 { knee[1] } else { OVER };
        let far = out + (top[0] - out) * (split - knee[1]) / (top[1] - knee[1]);
        let lay = |c: &[P2], paint: (V3, f64)| f.piece(&c.iter().map(|q| at(*q)).collect::<Vec<_>>(), seen, paint);
        lay(&[[-out, FLOOR], [l, FLOOR], [l, knee[1]], [-out, knee[1]]], low);
        lay(&[[r, FLOOR], [out, FLOOR], [out, knee[1]], [r, knee[1]]], low);
        if split > knee[1] {
            lay(&[[-out, knee[1]], [l, knee[1]], [l, split], [-far, split]], low);
            lay(&[[r, knee[1]], [out, knee[1]], [far, split], [r, split]], low);
        }
        lay(&[[-far, split], [l, split], [l, high(l)], [0.0, mid[1]], [-top[0], top[1]]], over);
        lay(&[[r, split], [far, split], [r, high(r)]], over);
        lay(&[[l, DOOR_HIGH], [r, DOOR_HIGH], [r, high(r)], [top[0], top[1]], [l, high(l)]], over);
        // A plated post either side of the door, a lintel over it.
        let face = [0.0, 0.0, way];
        for x in [l - 0.075, r + 0.075] {
            f.plated([at([x, FLOOR]), at([x, DOOR_HIGH + 0.015])], [0.2, 0.07], face);
        }
        if way > 0.0 {
            f.plated([at([l - 0.15, DOOR_HIGH + 0.075]), at([r + 0.075, DOOR_HIGH + 0.075])], [0.16, 0.07], face);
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
            &[on(1.0, [a[0], a[1], AT - HALF]), on(1.0, [b[0], b[1], AT - HALF]), on(1.0, [b[0], b[1], AT + HALF]), on(1.0, [a[0], a[1], AT + HALF])],
            on(1.0, [seen[0], seen[1], AT]),
            (mul(paint::ROOM, 0.6), mat::ROOM),
        );
    };
    let mid = [(l + r) / 2.0, 0.0];
    inner([[l, FLOOR], [l, DOOR_HIGH]], mid);
    inner([[r, FLOOR], [r, DOOR_HIGH]], mid);
    inner([[l, DOOR_HIGH], [r, DOOR_HIGH]], mid);
    f.piece(
        &[on(1.0, [l, FLOOR, AT - HALF]), on(1.0, [r, FLOOR, AT - HALF]), on(1.0, [r, FLOOR, AT + HALF]), on(1.0, [l, FLOOR, AT + HALF])],
        on(1.0, [mid[0], 0.0, AT]),
        (paint::DECK, mat::DECKED),
    );
}
/// The door's three leaves, shut: the upper one, port's, starboard's.
pub fn leaves(level: Level) -> [Vec<f32>; 3] {
    let ([l, r], mid) = (DOOR, (DOOR[0] + DOOR[1]) / 2.0);
    let n = [10, 6, 4, 2][level];
    // (Its shoulder, from its post over to the middle: a quarter of an ellipse.)
    let round = |post: f64| -> Vec<P2> {
        let a = |k: usize| PI / 2.0 * k as f64 / n as f64;
        (0..=n).map(|k| [post + (mid - post) * sin(a(k)), SHOULDERS[0] + (SHOULDERS[1] - SHOULDERS[0]) * cos(a(k))]).collect()
    };
    std::array::from_fn(|k| {
        let to = Mesh::new(level);
        let f = Fit { to: &to, level };
        for way in [1.0, -1.0] {
            let at = |[x, y]: P2| on(1.0, [x, y, AT + way * LEAF]);
            let seen = middle(AT + 5.0 * way);
            let paint = (mul(paint::POD, 0.72), mat::ROOM);
            for post in [(l, k != 1), (r, k != 2)].into_iter().filter(|p| p.1).map(|p| p.0) {
                let arc = round(post);
                for w in arc.windows(2) {
                    let end = if k == 0 { DOOR_HIGH } else { FLOOR };
                    f.piece(&[at([w[0][0], end]), at([w[1][0], end]), at(w[1]), at(w[0])], seen, paint);
                    // (Its edge: dark, a finger wide.)
                    let lip = if k == 0 { 0.016 } else { -0.016 };
                    let over = |q: P2| on(1.0, [q[0], q[1] + lip, AT + way * (LEAF + 0.002)]);
                    let on_ = |q: P2| on(1.0, [q[0], q[1], AT + way * (LEAF + 0.002)]);
                    f.piece(&[on_(w[0]), on_(w[1]), over(w[1]), over(w[0])], seen, (paint::BLACK, mat::ROOM));
                }
            }
            if k > 0 {
                let x = mid + if k == 1 { 0.006 } else { -0.006 };
                f.bar([at([x, FLOOR]), at([x, SHOULDERS[0]])], [0.016, 0.003], [0.0, 0.0, way], (paint::BLACK, mat::ROOM));
            }
        }
        to.data()
    })
}
