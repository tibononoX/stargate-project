//! The Tel'tak's hatch: eight-sided, to starboard, through the brow's foot and the side under it. Its hull is made whole and then cut through, straight across
//! the ship, so that the hatch's outer side is the very piece of hull that was there and nothing of its outline can part from the hole it fills.
use super::moves::hatch_box;
use super::paint;
use crate::jumper::mesh::{Corner, How, Level, Mesh, STRIDE, add, mat, mul, sub, unit};
use crate::jumper::{P2, V3};
use base::sums::length;

/// How far short of its hull the hatch's inner side stays where it is thinnest, m; how much smaller than its hole it is; how near the middle nothing is of the
/// hull's side any more, m.
const THIN: f64 = 0.16;
const LOOSE: f64 = 0.985;
const FRAME_IN: f64 = 1.05;
/// How far behind its hull what is let into it goes, at the most, m.
const LET_IN: f64 = 0.08;
/// How far in the hull goes from one place of the outline to the next where that is a step, m.
const STEPS: f64 = 0.1;
/// How much of its corners is cut off, a share of its half width and height.
const CORNERS: P2 = [0.46, 0.42];
/// How many places along each side the hull's own shape is followed by, and how many ribs the frame has, at each level.
const PLACES: [usize; 4] = [10, 6, 3, 2];
const RIBS: [usize; 4] = [14, 10, 4, 1];
type At = [f32; STRIDE];

/// Its outline, along the ship and up, anticlockwise, times `size`.
pub fn outline(size: f64) -> [P2; 8] {
    let [[z, y], [w, h]] = hatch_box();
    let (a, b) = (1.0 - CORNERS[0], 1.0 - CORNERS[1]);
    [[1.0, -b], [1.0, b], [a, 1.0], [-a, 1.0], [-1.0, b], [-1.0, -b], [-a, -1.0], [a, -1.0]].map(|[p, q]| [z + p * w * size, y + q * h * size])
}
fn flat(c: &At) -> P2 {
    [f64::from(c[2]), f64::from(c[1])]
}
/// How far a place is on the inner side of a side of the outline.
fn within([a, b]: [P2; 2], q: P2) -> f64 {
    (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0])
}
/// The part of a convex piece on the side of a line where `side` is over 0.
fn kept(piece: &[At], side: impl Fn(P2) -> f64) -> Vec<At> {
    let mut out = Vec::new();
    for (k, a) in piece.iter().enumerate() {
        let b = &piece[(k + 1) % piece.len()];
        let (da, db) = (side(flat(a)), side(flat(b)));
        if da >= 0.0 {
            out.push(*a);
        }
        if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
            let t = (da / (da - db)) as f32;
            let mut c: At = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
            let n = unit([f64::from(c[3]), f64::from(c[4]), f64::from(c[5])]);
            (c[3], c[4], c[5]) = (n[0] as f32, n[1] as f32, n[2] as f32);
            // (What it is made of is told by number: of one piece, never between two.)
            (c[13], c[14], c[15]) = (a[13], a[14], a[15]);
            out.push(c);
        }
    }
    out
}
fn place(c: &At) -> V3 {
    [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]
}
/// The middle of one of a piece's numbers.
fn mean(p: &[At], k: usize) -> f64 {
    p.iter().map(|c| f64::from(c[k])).sum::<f64>() / p.len() as f64
}
fn area(p: &[At]) -> f64 {
    let sum = (1..p.len().saturating_sub(1)).fold([0.0; 3], |s, k| add(s, crate::jumper::mesh::cross(sub(place(&p[k]), place(&p[0])), sub(place(&p[k + 1]), place(&p[0])))));
    length(sum) / 2.0
}
fn fan(to: &mut Vec<f32>, piece: &[At]) {
    for k in 1..piece.len().saturating_sub(1) {
        for c in [&piece[0], &piece[k], &piece[k + 1]] {
            to.extend_from_slice(c);
        }
    }
}

/// The hull with its hole, and what was cut out of it: each a convex piece.
fn cut(hull: &[f32]) -> (Vec<f32>, Vec<Vec<At>>) {
    let o = outline(1.0);
    let sides: [[P2; 2]; 8] = std::array::from_fn(|k| [o[k], o[(k + 1) % 8]]);
    let (mut rest, mut out) = (Vec::with_capacity(hull.len()), Vec::new());
    for t in hull.chunks_exact(3 * STRIDE) {
        let mut inside: Vec<At> = t.chunks_exact(STRIDE).filter_map(|c| c.try_into().ok()).collect();
        // (To starboard alone, and clear of all of it on one side: as it was.)
        if inside.iter().any(|c| c[0] > 0.0) || sides.iter().any(|s| inside.iter().all(|c| within(*s, flat(c)) <= 0.0)) {
            rest.extend_from_slice(t);
            continue;
        }
        let mut beyond: Vec<Vec<At>> = Vec::new();
        for s in sides {
            let off = kept(&inside, |q| -within(s, q));
            if off.len() > 2 && area(&off) > 1e-7 {
                beyond.push(off);
            }
            inside = kept(&inside, |q| within(s, q));
            if inside.len() < 3 {
                break;
            }
        }
        if inside.len() < 3 || area(&inside) < 1e-7 {
            rest.extend_from_slice(t);
            continue;
        }
        for piece in &beyond {
            fan(&mut rest, piece);
        }
        out.push(inside);
    }
    (rest, out)
}
/// How far out to starboard the pieces are at a place of the outline: the furthest of them there.
fn skin(pieces: &[Vec<At>], q: P2) -> Option<f64> {
    let mut far: Option<f64> = None;
    for p in pieces {
        for k in 1..p.len() - 1 {
            let [a, b, c] = [&p[0], &p[k], &p[k + 1]];
            let [fa, fb, fc] = [flat(a), flat(b), flat(c)];
            let whole = within([fa, fb], fc);
            if whole.abs() < 1e-9 {
                continue;
            }
            let (u, v) = (within([fc, fa], q) / whole, within([fa, fb], q) / whole);
            if u >= -1e-6 && v >= -1e-6 && u + v <= 1.0 + 1e-6 {
                let x = f64::from(a[0]) * (1.0 - u - v) + f64::from(b[0]) * u + f64::from(c[0]) * v;
                far = Some(far.map_or(x, |f| f.min(x)));
            }
        }
    }
    far
}
/// Places round the outline, how far out the hull and the room's wall are at each. Where the hull steps in, from the brow to what is under it, the very place
/// twice, once by each: no side of the hatch goes askew from the one to the other.
fn ring(outer: &[Vec<At>], walls: &[Vec<At>], level: Level) -> Vec<(P2, [f64; 2])> {
    let ([middle, _], o, many) = (hatch_box(), outline(1.0), PLACES[level]);
    let near = |q: P2| [middle[0] + (q[0] - middle[0]) * 0.996, middle[1] + (q[1] - middle[1]) * 0.996];
    let (mut last, mut wall) = (-2.4, -FRAME_IN);
    let mut at = |q: P2| {
        last = skin(outer, near(q)).unwrap_or(last);
        wall = skin(walls, near(q)).unwrap_or(wall);
        [last, wall]
    };
    let along = |a: P2, b: P2, t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let place = |k: usize| along(o[k / many % 8], o[(k / many + 1) % 8], (k % many) as f64 / many as f64);
    let mut all = Vec::new();
    for k in 0..8 * many {
        let (p, q) = (place(k), place(k + 1));
        let (mut before, mut after) = (at(p), at(q));
        all.push((p, before));
        if (before[0] - after[0]).abs() < STEPS {
            continue;
        }
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..12 {
            let m = (lo + hi) / 2.0;
            let x = at(along(p, q, m));
            if (x[0] - before[0]).abs() < (x[0] - after[0]).abs() { (lo, before) = (m, x) } else { (hi, after) = (m, x) }
        }
        all.extend([(along(p, q, hi), before), (along(p, q, hi), after)]);
    }
    all
}
/// The hatch cut out of the hull and of the room's wall: the hull, the room with the hole's frame from the one to the other, and the hatch.
pub fn hatched(hull: &[f32], room: &[f32], level: Level) -> [Vec<f32>; 3] {
    let ((rest, mut pieces), (mut room, walls)) = (cut(hull), cut(room));
    // (Of the hull's outer side alone: what faces in, or lies edge on, was behind it.)
    let out_of = |p: &Vec<At>| mean(p, 3) < -0.12 && p.iter().all(|c| f64::from(c[0]) < -FRAME_IN);
    let outer: Vec<Vec<At>> = pieces.iter().filter(|p| out_of(p)).cloned().collect();
    // (And the walls round what is let into it, close behind.)
    pieces.retain(|p| out_of(p) || (mean(p, 3) < 0.75 && skin(&outer, [mean(p, 2), mean(p, 1)]).is_some_and(|x| (mean(p, 0) - x).abs() < LET_IN)));
    // Round it: the hatch's own sides, and the hole's frame, ribbed, both following the hull where they meet it.
    let (sides, frame) = (Mesh::new(level), Mesh::new(level));
    let [middle, _] = hatch_box();
    let ring = ring(&outer, &walls, level);
    // Its outer side is the hull that was there; its inner one the room's wall that was, as much further out as it can be.
    let out = (ring.iter().map(|(_, [x, wall])| wall - x).fold(f64::INFINITY, f64::min) - THIN).max(0.0);
    let mut door = Vec::new();
    for (of, out) in [(&pieces, 0.0), (&walls, out)] {
        for p in of {
            let moved = |c: &At| {
                let mut c = *c;
                c[0] -= out as f32;
                (c[1], c[2]) = ((middle[1] + (f64::from(c[1]) - middle[1]) * LOOSE) as f32, (middle[0] + (f64::from(c[2]) - middle[0]) * LOOSE) as f32);
                c
            };
            let moved: Vec<At> = p.iter().map(moved).collect();
            fan(&mut door, &moved);
        }
    }
    for (k, (p, [px, pw])) in ring.iter().enumerate() {
        let (q, [qx, qw]) = ring[(k + 1) % ring.len()];
        if length([p[0] - q[0], p[1] - q[1]]) < 1e-9 {
            continue;
        }
        let away = unit([0.0, p[0] - q[0], q[1] - p[1]]);
        let small = |r: P2| [middle[0] + (r[0] - middle[0]) * LOOSE, middle[1] + (r[1] - middle[1]) * LOOSE];
        let quad = |to: &Mesh, [a, b]: [P2; 2], x: [[f64; 2]; 2], n: V3, col: V3| {
            let at = [[x[0][0], a[1], a[0]], [x[0][1], b[1], b[0]], [x[1][1], b[1], b[0]], [x[1][0], a[1], a[0]]];
            to.poly(&at.map(|p| Corner { p, n, l: Some([p[2], p[0]]), lit: None }), col, mat::STONE, How::facing(n));
        };
        quad(&sides, [small(*p), small(q)], [[*px, qx], [pw - out, qw - out]], away, paint::FRAME);
        let ribs = 2 * RIBS[level];
        for r in 0..ribs {
            let at = |x: f64, wall: f64, k: usize| x + (wall - x) * k as f64 / ribs as f64;
            let col = if r % 2 == 0 { paint::EDGE } else { mul(paint::FRAME, 0.6) };
            quad(&frame, [*p, q], [[at(*px, *pw, r), at(qx, qw, r)], [at(*px, *pw, r + 1), at(qx, qw, r + 1)]], mul(away, -1.0), col);
        }
    }
    door.extend(sides.data());
    room.extend(frame.data());
    [rest, room, door]
}
