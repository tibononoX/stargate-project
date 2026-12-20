//! A blade of the iris (today's `gate3d/mesh.ts` `bladeEdges`, `bladeMesh`), open, held at the top, going anticlockwise: its face, a thin bright
//! bevel along both edges, and what it keeps in the dark: the shadow it casts on the next, a gap that widens from the middle of the star out.
use base::sums::{length, power};

use super::build::Build;
use super::frame::raised;
use super::layout::{BLADES, DEG, polar};
use super::{Mesh, V2, V3, mix, part, stone};

const HOOK: f64 = 0.0864;
/// A blade's edges so far along it (degrees): an arc of the ring, then a long point.
pub fn blade_edges(along: f64) -> V2 {
    let t = ((along - BLADES.taper) / (BLADES.sweep - BLADES.taper)).max(0.0);
    // (What of it goes past the middle, shut, is hooked the way it swirls.)
    let near = BLADES.inner + HOOK * power(((t - 0.45) / 0.55).max(0.0), 2.0);
    [near, near + (BLADES.outer - BLADES.inner) * (1.0 - power(t, 1.8))]
}

const STEPS: f64 = 30.0;
fn along_at(i: f64) -> f64 {
    mix(-3.0, BLADES.sweep, i / STEPS)
}
fn at(r: f64, i: f64, up: f64) -> V3 {
    raised(r, -along_at(i) * DEG, mix(BLADES.low, BLADES.high, along_at(i).max(0.0) / BLADES.sweep) + up)
}
fn leaning(k: f64, a: f64) -> V3 {
    let [x, y] = polar(k, a * DEG);
    let n = length([k, 1.0]);
    [x / n, y / n, 1.0 / n]
}
/// From where it is held (what shows of it, shut, is a little further round) to its point, gently.
fn facing(i: f64) -> V3 {
    let t = ((along_at(i) - 40.0) / 34.0).max(0.0).min(1.0);
    let k = t * t * (3.0 - 2.0 * t);
    let (a, c) = (polar(1.0, -26.0 * DEG), polar(0.3, 165.0 * DEG));
    let (x, y) = (mix(a[0], c[0], k), mix(a[1], c[1], k));
    let n = length([x, y, 1.0]);
    [x / n, y / n, 1.0 / n]
}
/// How far past the middle, shut.
fn past(j: f64) -> f64 {
    ((along_at(j) - 64.0) / (BLADES.sweep - 64.0)).max(0.0)
}
/// (The gap lies on the point before it, hardly lower than it; how far it opens, as the star forms, is in its way out.)
fn gap(j: f64) -> V3 {
    let [x, y] = polar(-0.0155 * power(past(j), 1.2) * (5.0 * (1.0 - past(j))).min(1.0), -along_at(j) * DEG);
    [x, y, 0.0]
}

pub fn blade_mesh() -> Mesh {
    let mut b = Build::default();
    let bevel: f64 = 0.0042;
    for step in 0..STEPS as u32 {
        let i = f64::from(step);
        let ([n0, f0], [n1, f1]) = (blade_edges(along_at(i)), blade_edges(along_at(i + 1.0)));
        let (w0, w1) = (bevel.min((f0 - n0) / 3.0), bevel.min((f1 - n1) / 3.0));
        b.plate_each(
            &[at(n0 + w0, i, 0.0), at(f0 - w0, i, 0.0), at(f1 - w1, i + 1.0, 0.0), at(n1 + w1, i + 1.0, 0.0)],
            &[facing(i), facing(i), facing(i + 1.0), facing(i + 1.0)],
            stone::BLADE,
            part::BLADE,
            0.0,
        );
        // (Their own way out: from the blade, across it.)
        b.plate(&[at(n0, i, 0.0), at(n0 + w0, i, 0.0), at(n1 + w1, i + 1.0, 0.0), at(n1, i + 1.0, 0.0)], leaning(-0.9, -along_at(i + 0.5)), stone::BLADE, part::EDGE, 0.0);
        b.plate(&[at(f0 - w0, i, 0.0), at(f0, i, 0.0), at(f1, i + 1.0, 0.0), at(f1 - w1, i + 1.0, 0.0)], leaning(0.9, -along_at(i + 0.5)), stone::BLADE, part::EDGE, 0.0);
        // (How far it falls is in its way out's third number.)
        let fall = 0.0035 + 0.004 * ((i + 0.5) / STEPS) + 0.004 * past(i + 0.5);
        let cast = [at(n0 - 0.0012, i, -0.0005), at(f0 + 0.0012, i, -0.0005), at(f1 + 0.0012, i + 1.0, -0.0005), at(n1 - 0.0012, i + 1.0, -0.0005)];
        b.plate(&cast, [0.0, 0.0, fall], stone::DEEP, part::CAST, if past(i + 1.0) > 0.0 { 1.0 } else { 0.0 });
        if past(i + 1.0) > 0.0 {
            let none = [0.0; 3];
            b.plate_each(
                &[at(n0, i, 0.0001), at(n0, i, 0.0001), at(n1, i + 1.0, 0.0001), at(n1, i + 1.0, 0.0001)],
                &[gap(i), none, none, gap(i + 1.0)],
                stone::DEEP,
                part::CAST,
                2.0,
            );
        }
    }
    b.done()
}
