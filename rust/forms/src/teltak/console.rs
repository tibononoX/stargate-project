//! The console behind the Tel'tak's seats: a V whose point faces the windshield, its two arms running aft and outward; a raked cap of leaves all round it over gold boards, but for its two aft
//! faces, upright, with a border of leaves along their top; in its middle a block and a pointed prow over a smooth flaring foot, that its hood stands on (`hood`). And the two raked blocks between
//! the seats, a low desk by each. Measured on eight stills of S05E17, S04E14 and S03E12 ("The console again", docs/teltak-plan/cockpit.md). In m.
use super::fit::{Fit, on};
use super::paint;
use super::room::{FLOOR, STEP, UP, wall};
use super::shape::SCALE;
use crate::jumper::mesh::{add, mat, mul, sub, unit};
use crate::jumper::relief::keep_side;
use crate::jumper::{P2, V3};
use base::sums::length;

/// Where the fore edge of its block is along the ship, in the unit: all else of it is told from there, over the deck. How high its top is; how much of that its cap is; how high its block is over
/// that.
pub const AT: f64 = 4.95;
const HIGH: f64 = 0.80;
const CAP: f64 = 0.15;
pub const BLOCK: f64 = 0.054;
/// Its foot is on the lower floor: its arms' ends stand past the step.
const FOOT: f64 = (FLOOR - UP) * SCALE;
/// Its block: half as wide fore and aft, how long.
const STAND: [f64; 3] = [0.20, 0.26, 0.42];
/// Its aft faces: where they meet, on the ship's middle; which way each goes from there; how far to its end, along its top, at its cap's foot, at its boards' head and at the floor.
const NOTCH: f64 = -0.315;
const ALONG: P2 = [0.748, -0.664];
const ENDS: [f64; 4] = [0.936, 1.090, 1.070, 1.161];
/// Where an arm's outer side begins, by its tip, along its top.
const OUTER: P2 = [0.298, 0.222];
/// How far down its prow goes, and half how wide and how far aft its ridge is, from its top to its point.
const PROW: [[f64; 3]; 6] = [[0.0, 0.150, -0.600], [0.12, 0.150, -0.600], [0.22, 0.134, -0.585], [0.31, 0.100, -0.545], [0.385, 0.054, -0.480], [0.45, 0.0, -0.385]];

pub fn gold() -> (V3, f64) {
    (paint::GILT, mat::SATIN)
}
fn stone() -> (V3, f64) {
    (mul(paint::KERB, 0.42), mat::HEWN)
}
/// A place of its on one side: across, over the deck, fore of its block's edge.
pub fn place(s: f64, [x, z]: P2, h: f64) -> V3 {
    add(on(0.0, [0.0, UP, AT]), [s * x, h, z])
}
/// A place of its aft face there, so far along it.
fn aft(t: f64) -> P2 {
    [ALONG[0] * t, NOTCH + ALONG[1] * t]
}
/// A flat face in courses one over another, dark between them: its outline by its own two ways, up from `low`, each so high; where a place of it is, so far out of it.
fn clad(f: &Fit, outline: &[P2], [low, each]: P2, at: &dyn Fn(P2, f64) -> V3, (seen, paint): (V3, (V3, f64))) {
    let lay = |of: &[P2], out: &dyn Fn(P2) -> f64, paint: (V3, f64)| f.board(&of.iter().map(|q| at(*q, out(*q))).collect::<Vec<_>>(), seen, paint);
    if f.level > 1 {
        return lay(outline, &|_| 0.0, paint);
    }
    lay(outline, &|_| 0.0, (paint::BLACK, mat::ROOM));
    let high = outline.iter().fold(low, |m: f64, q| m.max(q[1])) - low;
    let many = (high / each).round().max(1.0);
    for k in 0..many as usize {
        let [lo, hi] = [0.06, 0.97].map(|t| low + high * (k as f64 + t) / many);
        let of = keep_side(&keep_side(outline, |q| q[1] - lo), |q| hi - q[1]);
        // (Each leans out to its foot: its edge shows.)
        lay(&of, &|q| 0.003 + 0.013 * (hi - q[1]) / (hi - lo), paint);
    }
}
/// A block of the set's: its plan at its top, its cap's foot, its body's head and its foot, each corner as its fellow's, across and along; how high the first three are, and the last.
struct Block {
    plans: [[P2; 4]; 4],
    high: [f64; 3],
    /// Its body: how high each of its courses is, of what.
    course: f64,
    paint: (V3, f64),
}
impl Block {
    /// Its faces from these corners to the next: raked, a row of leaves on each, a lip under that, then its body.
    fn faces(&self, f: &Fit, s: f64, which: &[usize]) {
        let ([top, cap, body, foot], [high, under, low]) = (self.plans, self.high);
        let heart = mul(cap.iter().fold([0.0; 3], |m, q| add(m, place(s, *q, under))), 0.25);
        for &k in which {
            let j = (k + 1) % 4;
            let [a, b, c, d] = [place(s, cap[k], under), place(s, cap[j], under), place(s, top[j], high), place(s, top[k], high)];
            let mid = mul(add(a, b), 0.5);
            let along = unit(sub(b, a));
            // (The way out of it, level.)
            let out = [along[2], 0.0, -along[0]];
            let out = if (mid[0] - heart[0]) * out[0] + (mid[2] - heart[2]) * out[2] < 0.0 { mul(out, -1.0) } else { out };
            let seen = add(mid, mul(out, 9.0));
            if f.level > 1 {
                f.plate([a, b, c, d], seen, gold());
            } else {
                f.leaves([a, b, c, d], (length(sub(b, a)) / 0.062).round().max(2.0), seen);
            }
            f.bar([add(a, mul(out, -0.012)), add(b, mul(out, -0.012))], [0.02, 0.020], out, gold());
            let face = |[t, h]: P2, o: f64| {
                let up = (h - low) / (under - low);
                let of = |k: usize| add(place(s, foot[k], h), mul(sub(place(s, body[k], h), place(s, foot[k], h)), up));
                add(add(of(k), mul(sub(of(j), of(k)), t)), mul(out, o))
            };
            clad(f, &[[0.0, low], [1.0, low], [1.0, under], [0.0, under]], [low, self.course], &face, (seen, self.paint));
        }
    }
    /// Its top: a dark flat plate.
    fn topped(&self, f: &Fit, s: f64) {
        let top = self.plans[0].map(|q| place(s, q, self.high[0]));
        f.plate(top, add(top[0], [0.0, 50.0, 0.0]), (mul(paint::ROOM, 0.7), mat::ROOM));
    }
}
/// One that stands square: from side to side, along; how much further out its cap's foot is.
fn square([x0, x1]: P2, [z0, z1]: P2, rake: f64, high: [f64; 3]) -> Block {
    let ring = |out: f64| [[x0 - out, z0 - out], [x1 + out, z0 - out], [x1 + out, z1 + out], [x0 - out, z1 + out]];
    Block { plans: [ring(0.0), ring(rake), ring(rake - 0.014), ring(rake)], high, course: 0.17, paint: stone() }
}

pub fn console(f: &Fit) {
    let sky = place(0.0, [0.0, 0.0], 50.0);
    for s in [1.0, -1.0] {
        let at = |q: P2, h: f64| place(s, q, h);
        // (Its tip, its outer side and what looks on the block's post; the corners in that order, the last by the post.)
        let arm = Block {
            plans: [
                [[0.128, 0.222], OUTER, aft(ENDS[0]), [0.135, 0.0]],
                [[0.078, 0.280], [0.358, 0.280], aft(ENDS[1]), [0.085, 0.0]],
                [[0.085, 0.268], [0.348, 0.268], aft(ENDS[2]), [0.092, 0.0]],
                [[0.075, 0.300], [0.388, 0.300], aft(ENDS[3]), [0.082, 0.0]],
            ],
            high: [HIGH, HIGH - CAP, FOOT],
            course: 0.125,
            paint: gold(),
        };
        arm.faces(f, s, &[0, 1, 3]);
        let [inner, tip, end, post] = arm.plans[0].map(|q| at(q, HIGH));
        f.piece(&[at([0.0, NOTCH], HIGH), post, tip, end], sky, gold());
        f.piece(&[post, inner, tip], sky, gold());
        aft_face(f, s);
        prow(f, s);
    }
    // The block its hood stands on, a fine line round its top; the post it goes down by between its arms' tips.
    let [fore, back, long] = STAND;
    let ring = |less: f64, h: f64| [[-fore + less, -less], [fore - less, -less], [back - less, less - long], [less - back, less - long]].map(|q| place(1.0, q, h));
    for (less, lo, hi) in [(0.0, HIGH, HIGH + BLOCK - 0.011), (0.004, HIGH + BLOCK - 0.011, HIGH + BLOCK)] {
        let (a, b) = (ring(less, lo), ring(less, hi));
        for k in 0..4 {
            let c = [a[k], a[(k + 1) % 4], b[(k + 1) % 4], b[k]];
            let mid = mul(add(c[0], c[1]), 0.5);
            let heart = place(0.0, [0.0, -0.5 * long], 0.0);
            f.plate(c, add(mid, mul([mid[0] - heart[0], 0.0, mid[2] - heart[2]], 9.0)), gold());
        }
        f.plate(b, sky, gold());
    }
    f.piece(&[[-0.135, 0.0], [0.135, 0.0], [0.135, HIGH], [-0.135, HIGH]].map(|[x, h]| place(1.0, [x, -0.003], h)), place(0.0, [0.0, 9.0], 0.4), gold());
}
/// One of its aft faces: boards, a lip, a border of leaves over it that its raked side cuts short.
fn aft_face(f: &Fit, s: f64) {
    let out = [-ALONG[1].abs() * s, 0.0, -ALONG[0]];
    let at = |[t, h]: P2, o: f64| add(place(s, aft(t), h), mul(out, o));
    let (seen, under) = (at([0.5, 0.4], 9.0), HIGH - CAP);
    clad(f, &[[0.0, FOOT], [ENDS[3], FOOT], [ENDS[2], under], [0.0, under]], [FOOT, 0.125], &at, (seen, gold()));
    f.piece(&[[0.0, under], [ENDS[1], under], [ENDS[0], HIGH], [0.0, HIGH]].map(|q| at(q, 0.012)), seen, gold());
    f.piece(&[at([0.0, HIGH], 0.0), at([ENDS[0], HIGH], 0.0), at([ENDS[0], HIGH], 0.012), at([0.0, HIGH], 0.012)], at([0.5, 50.0], 0.0), gold());
    f.bar([at([0.12, under], 0.0), at([ENDS[1], under], 0.0)], [0.018, 0.024], out, gold());
    // (Its corner with the arm's outer side, too sharp for the boards of both to meet: a plain edge from the one's face to the other's, all the way down, and over the lip.)
    let run = [aft(ENDS[0])[0] - OUTER[0], aft(ENDS[0])[1] - OUTER[1]];
    let side = unit([-s * run[1], 0.0, run[0]]);
    let ends = |k: usize, h: f64, o: f64| [at([ENDS[k], h], o), add(place(s, aft(ENDS[k]), h), mul(side, o))];
    let past = add(at([ENDS[3], 0.4], 0.0), mul([s * ALONG[0], 0.0, ALONG[1]], 9.0));
    for (k, lo, j, hi) in [(3, FOOT, 2, under), (1, under, 0, HIGH)] {
        let ([a, b], [d, c]) = (ends(k, lo, 0.016), ends(j, hi, 0.016));
        f.piece(&[a, b, c, d], past, gold());
    }
    f.bar(ends(1, under, 0.010), [0.020, 0.014], [s * ALONG[0], 0.0, ALONG[1]], gold());
    if f.level > 0 {
        return;
    }
    // (Side by side, all as high, cut off by the slope of its raked end: the owner's still from behind, 2026-12-28.)
    let (from, each, foot) = (0.205, 0.058, under + 0.012);
    let full = HIGH - 0.006 - foot;
    let last = ENDS[0] + full / CAP * (ENDS[1] - ENDS[0]) - 0.004;
    let line = |t: f64| full * ((last + 0.004 - t) / (last + 0.004 - ENDS[0])).min(1.0);
    for k in 0..((last - from) / each).ceil() as usize {
        let near = from + each * k as f64;
        let far = (near + each).min(last);
        for w in [near, ENDS[0].clamp(near, far), far].windows(2).filter(|w| w[1] - w[0] > 1e-4) {
            let corners = [[w[0], 0.0], [w[1], 0.0], [w[1], line(w[1])], [w[0], line(w[0])]];
            f.told_as(corners.map(|[t, h]| at([t, foot + h], 0.016)), corners.map(|[t, h]| [(t - near) / each, h]), [each, full], seen, (paint::GILT, mat::LEAFED));
        }
    }
}
/// Half how wide its smooth foot is, so far down from its head, and how far aft.
fn foot_there(down: f64) -> P2 {
    let w = 0.083 + 0.346 * (down - 0.233);
    [w, NOTCH + ALONG[1] / ALONG[0] * w - 0.025]
}
/// A place down the middle of that, so high over the deck; the way out of it, the way up it.
pub fn foot_at(h: f64) -> (V3, [V3; 2]) {
    let there = |h: f64| place(0.0, [0.0, foot_there(HIGH + BLOCK - h)[1]], h);
    let up = unit(sub(there(h + 0.1), there(h)));
    (there(h), [[0.0, up[2], -up[1]], up])
}
/// One side of its prow: a pointed shield with a ridge down it, its head level with the block's; under it a smooth foot, flat, that flares to the floor.
fn prow(f: &Fit, s: f64) {
    let head = HIGH + BLOCK;
    // (Its shield of a browner gold than all round it, as the set's: the owner's still from behind, 2026-12-28.)
    let (bright, brown) = ((mul(paint::GILT, 1.12), mat::SATIN), (paint::SHIELD, mat::SATIN));
    // (Its edges lie on the aft faces; between them and its ridge it swells a little.)
    let edge = |w: f64| NOTCH + ALONG[1] / ALONG[0] * w - 0.013;
    let at = |[down, w, ridge]: [f64; 3], t: f64| place(s, [w * t, ridge + (edge(w) - ridge) * t * (0.55 + 0.45 * t)], head - down);
    let seen = place(s, [0.5, -9.0], 0.4);
    f.to.rounded(28.0, || {
        for p in PROW.windows(2) {
            for [a, b] in [[0.0, 0.5], [0.5, 1.0]] {
                let c = [at(p[0], a), at(p[0], b), at(p[1], b), at(p[1], a)];
                if p[1][1] == 0.0 { f.piece(&c[..3], seen, brown) } else { f.bent(c, seen, brown) }
            }
        }
    });
    let of = |t: f64| at(PROW[0], t);
    // (Its head on to the block, as wide all the way.)
    let (wide, block) = (PROW[0][1], 0.004 - STAND[2]);
    f.piece(&[of(0.0), of(0.5), of(1.0), place(s, [wide, block], head), place(s, [0.0, block], head)], place(0.0, [0.0, 0.0], 50.0), bright);
    f.piece(&[of(1.0), place(s, [wide, block], head), place(s, [wide, block], HIGH), place(s, [wide, edge(wide)], HIGH)], place(s, [9.0, -0.4], HIGH), bright);
    // (It stands before the boards' ends: its two edges are straight.)
    let off = |down: f64, back: f64| {
        let [w, z] = foot_there(down);
        place(s, [w, z + back], head - down)
    };
    let foot = |down: f64| off(down, 0.0);
    let middle = |down: f64| {
        let p = foot(down);
        [on(0.0, [0.0; 3])[0], p[1], p[2]]
    };
    let low = head - FOOT;
    f.piece(&[middle(low), foot(low), foot(0.233), middle(0.233)], seen, bright);
    f.piece(&[foot(low), off(low, 0.025), off(0.233, 0.025), foot(0.233)], place(s, [9.0, -0.6], 0.4), gold());
}
/// The two blocks between the seats, a gap between them; by each, further fore, a lower desk.
pub fn desk(f: &Fit) {
    for s in [1.0, -1.0] {
        let tall = square([0.105, 0.245], [1.17, 1.49], 0.075, [0.70, 0.53, 0.0]);
        let low = square([0.335, 0.475], [1.70, 1.92], 0.030, [0.47, 0.36, 0.0]);
        for b in [tall, low] {
            b.faces(f, s, &[0, 1, 2, 3]);
            b.topped(f, s);
        }
    }
}
/// The long counter by a seat (S05E17, 12:49): along its wall from the step to under the windshield, its cap raked on the seat's side and at its aft end: how high it is, its cap; from where to where, in
/// the unit; how deep its top is there; how far out the wall is at its fore end.
pub fn counter(f: &Fit, s: f64) {
    const TALL: P2 = [0.62, 0.17];
    const LONG: P2 = [STEP + 0.06, 5.72];
    const DEEP: P2 = [0.22, 0.15];
    const FAR: f64 = 1.25;
    let [aft, fore] = LONG.map(|z| (z - AT) * SCALE);
    let out = |h: f64| wall(LONG[0], UP + h / SCALE) * SCALE;
    let ring = |h: f64, less: f64| [[FAR - DEEP[1] - less, fore], [out(TALL[0]) - DEEP[0] - less, aft - less], [out(h), aft - less], [FAR, fore]];
    let foot = TALL[0] - TALL[1];
    let painted = (mul(paint::SMOKED, 0.85), mat::SMOKED);
    let b = |course: f64| Block { plans: [ring(TALL[0], 0.0), ring(foot, 0.07), ring(foot, 0.056), ring(0.0, 0.07)], high: [TALL[0], foot, 0.0], course, paint: painted };
    b(0.115).faces(f, s, &[0]);
    // (Its end is plain, a flat plate on it: the owner's still from behind, 2026-12-28.)
    b(9.0).faces(f, s, &[1]);
    b(9.0).topped(f, s);
    if f.level < 2 {
        let [low, high] = [ring(0.0, 0.07), ring(foot, 0.056)].map(|r| [r[1], r[2]]);
        let on_it = |t: f64, h: f64, out: f64| {
            let at = |[a, b]: [P2; 2]| [0, 1].map(|i| a[i] + (b[i] - a[i]) * t);
            let ([x, z], [u, w]) = (at(low), at(high));
            place(s, [x + (u - x) * h / foot, z + (w - z) * h / foot - out], h)
        };
        let ring = [[0.17, 0.13], [0.60, 0.13], [0.54, 0.41], [0.17, 0.41]];
        let heart = on_it(0.37, 0.27, 0.0);
        f.piece(&ring.map(|[t, h]| on_it(t, h, 0.028)), add(heart, [0.0, 0.0, -9.0]), painted);
        for k in 0..4 {
            let ([a, b], [c, d]) = (ring[k], ring[(k + 1) % 4]);
            let mid = on_it(0.5 * (a + c), 0.5 * (b + d), 0.0);
            f.piece(&[on_it(a, b, 0.0), on_it(c, d, 0.0), on_it(c, d, 0.028), on_it(a, b, 0.028)], add(heart, mul(sub(mid, heart), 9.0)), painted);
        }
    }
}
