//! The Tel'tak's pod room: its escape pods against the wall before the hold, posts of gold plates between them, leaning beams, a coffered ceiling with small lamps.
//! Measured on S03E07, 5:17 and S03E12, 6:53 (docs/TELTAK_PLAN.md).
use super::bulkhead::{AT, HALF};
use super::fit::{Fit, on};
use super::paint;
use super::room::{BESIDE, BY, DECK, FLOOR, UP, ledge, middle, section};
use crate::jumper::mesh::{Corner, How, add, dot, mat, mul, sub, unit};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// Where its pods stand either side of the door, from the ship's middle, in the unit; how far fore of the wall their middle is; how much larger than told they are: some 2.2 m high.
const PODS: P2 = [0.86, 1.34];
const OUT: f64 = 0.45;
const LARGE: f64 = 1.25;
/// Where the post beside them is.
const POST: f64 = 1.70;

pub fn pod_room(f: &Fit) {
    let from = AT + HALF;
    for side in [1.0, -1.0] {
        for x in PODS {
            let foot = on(side, [x, FLOOR, from + OUT]);
            let large = f.to.elsewhere(move |p| add(foot, mul(sub(p, foot), LARGE)), |n| n);
            pod(&Fit { to: &large, level: f.level }, foot);
        }
        // (The hatch's doorway parts it, and the alcove's across from it.)
        for w in [[from, BESIDE - 0.01], [BESIDE + 0.01, 0.31], [1.85, DECK - 0.01]] {
            ledge(f, side, w);
        }
        // From the deck by the stair, leaning aft up to the ceiling.
        let at = on(side, [1.25, UP, 2.44]);
        f.block((at, [0.19, 0.27]), (add(at, [0.0, 0.17, 0.0]), [0.17, 0.25]), (paint::GILT, mat::GILT));
        f.beam([on(side, [1.25, UP + 0.045, 2.44]), on(side, [0.80, 0.84, 1.42])], [0.30, 0.34], false);
        ceiling(f, side);
        // A post beside the pods, an arch over it along the wall as that leans in.
        let post = |y: f64| on(side, [POST, y, from]);
        f.plated([post(FLOOR), post(-0.10)], [0.24, 0.12], [0.0, 0.0, 1.0]);
        f.plated([on(side, [POST, -0.12, from]), on(side, [1.40, 0.42, from + 0.40])], [0.24, 0.12], [-0.4 * side, -0.4, 1.0]);
    }
    by_the_hatch(f);
}
/// Coffers of dark plates between gold ribs, a small lamp in some.
fn ceiling(f: &Fit, side: f64) {
    let from = AT + HALF;
    let at = |t: f64, z: f64, down: f64| {
        let [_, _, top, mid] = section(z);
        on(side, [top[0] * t, mid[1] + (top[1] - mid[1]) * t - down, z])
    };
    let down = [0.0, -1.0, 0.0];
    for t in [0.04, 0.96] {
        f.plated([at(t, from, 0.0), at(t, DECK, 0.0)], [0.16, 0.09], down);
    }
    let many = 4;
    let z = |k: f64| from + (DECK - from) * k / f64::from(many);
    for k in 1..many {
        f.plated([at(0.08, z(f64::from(k)), 0.0), at(0.92, z(f64::from(k)), 0.0)], [0.16, 0.09], down);
    }
    if f.level > 1 {
        return;
    }
    for k in 0..many {
        let (k, seen) = (f64::from(k), middle(z(f64::from(k))));
        for [a, b] in [[0.12, 0.48], [0.52, 0.88]] {
            let c = [[a, 0.12], [b, 0.12], [b, 0.88], [a, 0.88]].map(|[t, s]| at(t, z(k + s), 0.026));
            f.piece(&c, seen, (mul(paint::ROOM, 0.7), mat::ROOM));
        }
        let lamp = [[0.46, 0.44], [0.54, 0.44], [0.54, 0.56], [0.46, 0.56]].map(|[t, s]| at(t, z(k + s), 0.037));
        f.board(&lamp, seen, (paint::LIT, mat::LIT));
    }
}
/// On the wall aft of the hatch: what opens it.
fn by_the_hatch(f: &Fit) {
    let wall = on(-1.0, [BY, -1.10, 0.23]);
    let at = |x: f64, y: f64, z: f64| add(wall, [x, y, z]);
    f.piece(&[at(0.03, -0.2, -0.12), at(0.03, -0.2, 0.12), at(0.03, 0.14, 0.12), at(0.03, 0.14, -0.12)], middle(1.0), (paint::GILT, mat::GILT));
    for k in 0..6 {
        let (y, z) = (-0.13 + 0.09 * f64::from(k / 2), -0.045 + 0.09 * f64::from(k % 2));
        let c = [[-0.028, -0.026], [0.028, -0.026], [0.028, 0.026], [-0.028, 0.026]].map(|[a, b]| at(0.036, y + b, z + a));
        f.board(&c, middle(1.0), if k == 5 { (paint::RED, mat::LIT) } else { (paint::ROOM, mat::ROOM) });
    }
}

type Ring = Vec<(V3, V3)>;
/// A strip of round pieces from one ring of places, each with its way out, to another.
fn strip(f: &Fit, a: &Ring, b: &Ring, paint: (V3, f64)) {
    for k in 0..a.len() - 1 {
        let c = [a[k], a[k + 1], b[k + 1], b[k]].map(|(p, n)| Corner { p, n, l: None, lit: None });
        f.to.poly(&c, paint.0, paint.1, How::default());
    }
}
/// An escape pod, m, its foot's middle given: a tall ribbed cylinder on a flared foot, a slab behind it on another; a thick ribbed pipe from its head back to that.
fn pod(f: &Fit, foot: V3) {
    let steel = (paint::POD, mat::STEEL);
    let groove = (mul(paint::POD, 0.3), mat::STEEL);
    let base = (mul(paint::POD, 0.85), mat::STEEL);
    f.block((foot, [0.23, 0.25]), (add(foot, [0.0, 0.3, 0.0]), [0.165, 0.18]), base);
    let slab = add(foot, [0.0, 0.0, -0.33]);
    f.block((slab, [0.2, 0.13]), (add(slab, [0.0, 0.34, 0.0]), [0.15, 0.075]), base);
    let (bands, round) = ([8, 6, 4, 1][f.level], [18, 12, 8, 6][f.level]);
    // The slab, in as many plates.
    let long = 1.26;
    for k in 0..bands {
        let [a, b] = [0.04, 0.96].map(|t| 0.34 + (long - 0.06) * (f64::from(k) + t) / f64::from(bands));
        f.block((add(slab, [0.0, a, 0.0]), [0.15, 0.065]), (add(slab, [0.0, b, 0.0]), [0.15, 0.065]), steel);
    }
    // The cylinder: how wide it is so far up it; drawn in at its head and its foot.
    let wide = |t: f64| 0.205 * (0.80 + 0.20 * sin(PI * (0.12 + 0.76 * t.clamp(0.0, 1.0)))) * if t > 0.9 { cos((t - 0.9) / 0.14 * 0.75) } else { 1.0 };
    let ring = |t: f64, less: f64| -> Ring {
        (0..=round)
            .map(|k| 2.0 * PI * f64::from(k) / f64::from(round))
            .map(|a| {
                let out = [cos(a), 0.0, sin(a)];
                let up = unit(add([0.0, long, 0.0], mul(out, (wide(t + 0.01) - wide(t - 0.01)) / 0.02)));
                (add(foot, [out[0] * (wide(t) - less), 0.28 + long * t, out[2] * (wide(t) - less)]), unit(sub(out, mul(up, dot(out, up)))))
            })
            .collect()
    };
    for k in 0..bands {
        let at = |t: f64| (f64::from(k) + t) / f64::from(bands);
        strip(f, &ring(at(0.0), 0.0), &ring(at(0.93), 0.0), steel);
        // (A groove in it: down, along, up; but a dark line from further off.)
        if f.level == 0 {
            for (a, b, p, q) in [(0.93, 0.94, 0.0, 0.018), (0.94, 0.99, 0.018, 0.018), (0.99, 1.0, 0.018, 0.0)] {
                strip(f, &ring(at(a), p), &ring(at(b), q), groove);
            }
        } else {
            strip(f, &ring(at(0.93), 0.0), &ring(at(1.0), 0.0), groove);
        }
    }
    strip(f, &ring(1.0, 0.0), &ring(1.0 + PIPE[0] / long, 0.0), steel);
    strip(f, &ring(1.0 + PIPE[0] / long, 0.0), &ring(1.0 + PIPE[0] / long, wide(1.0 + PIPE[0] / long) - PIPE[1]), groove);
    pipe(f, add(foot, [0.0, 0.28 + long, 0.0]), round, [steel, groove]);
    // What is lit at its head, a warm band in its front.
    let lit = add(foot, [0.0, 0.28 + long * 0.93, wide(0.93) + 0.004]);
    let c = [[-0.05, -0.05], [0.05, -0.05], [0.035, 0.05], [-0.035, 0.05]].map(|[x, y]| add(lit, [x, y, 0.0]));
    f.board(&c, add(lit, [0.0, 0.0, 1.0]), (paint::LIT, mat::LIT));
}
/// How high over its head its pipe begins; how thick that is, and in its grooves.
const PIPE: [f64; 3] = [0.02, 0.135, 0.118];
/// Its pipe, of so many sides: up from its head, over and down behind it, in thick rings; a square collar where it ends.
fn pipe(f: &Fit, head: V3, round: u32, [steel, groove]: [(V3, f64); 2]) {
    let deep = 0.33;
    let bend = |t: f64| {
        let a = t * PI;
        (add(head, [0.0, PIPE[0] + 0.2 * sin(a), -deep * 0.5 * (1.0 - cos(a))]), unit([0.0, 0.2 * cos(a), -deep * 0.5 * sin(a)]))
    };
    let many = [15, 10, 6, 3][f.level];
    let turn = |t: f64, r: f64| -> Ring {
        let (at, way) = bend(t);
        let across = [0.0, -way[2], way[1]];
        (0..=round)
            .map(|k| 2.0 * PI * f64::from(k) / f64::from(round))
            .map(|a| {
                let out = add(mul(across, sin(a)), [cos(a), 0.0, 0.0]);
                (add(at, mul(out, r)), out)
            })
            .collect()
    };
    for k in 0..many {
        let [a, b] = [f64::from(k), f64::from(k + 1)].map(|v| v / f64::from(many));
        let dark = k % 3 == 2;
        let r = if dark { PIPE[2] } else { PIPE[1] };
        strip(f, &turn(a, r), &turn(b, r), if dark { groove } else { steel });
        if dark {
            // (Its two sides, from the ring before it down, and up to the one after.)
            strip(f, &turn(a, PIPE[1]), &turn(a, r), groove);
            strip(f, &turn(b, r), &turn(b, PIPE[1]), groove);
        }
    }
    let end = add(head, [0.0, -0.04, -deep]);
    f.block((end, [0.165, 0.09]), (add(end, [0.0, 0.1, 0.0]), [0.15, 0.08]), steel);
}
