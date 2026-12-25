//! The DHD's base as triangles (today's `dhd/mesh.ts`), upright under its leaning head: what closes the dish underneath, six thick legs round a
//! ribbed core; and the ground round its feet, for its shade.
use std::f64::consts::PI;

use base::sums::{cos, length, sin, tan};

use super::head::{TUCKED, deep_at};
use super::layout::{OVAL_DISH, Oval, on_oval};
use super::mesh::PART;
use super::shell::{At, Shell};
use super::{V3, or_one, smooth, unit};

/// How far the head leans towards whoever stands at it, radians; how far over the ground the dish's middle is, m.
pub const LEAN: f64 = 0.54;
pub const STANDS: f64 = 0.82;
/// The legs on one side, front to back: where each leaves the dish and where it stands, radians round from the front. In pairs, as on the prop: two
/// feet together, then two tops.
pub(crate) const LEGS: [[f64; 2]; 3] = [[0.6, 0.33], [1.2, 1.62], [2.72, 2.3]];
/// The ovals their middles are on: under the dish, on the ground.
pub(crate) const STANCE_TOP: Oval = Oval { across: 0.35, front: 0.23, back: 0.25 };
pub(crate) const STANCE_FOOT: Oval = Oval { across: 0.39, front: 0.25, back: 0.26 };
/// Down a leg (0 its top, 1 the ground): half its width, half its depth, m.
const LEG: [[f64; 3]; 6] = [[0.0, 0.1, 0.09], [0.35, 0.1, 0.092], [0.7, 0.112, 0.1], [0.95, 0.128, 0.112], [0.985, 0.127, 0.111], [1.0, 0.12, 0.104]];
/// How far round the ground its shade reaches past its feet, m.
pub const SHADE: f64 = 0.22;

/// An upright place or way (y up, z level towards whoever stands at it), in the head's own frame.
pub fn upright([x, y, z]: V3) -> V3 {
    [x, y * cos(LEAN) + z * sin(LEAN), z * cos(LEAN) - y * sin(LEAN)]
}
/// The line round its feet on the ground.
pub fn feet_at(turn: f64) -> V3 {
    let Oval { across, front, back } = STANCE_FOOT;
    let [x, z] = on_oval(Oval { across: across + 0.1, front: front + 0.1, back: back + 0.1 }, turn);
    upright([x, -STANDS, z])
}

/// Just inside the dish's underside, which leans.
fn under(z: f64) -> f64 {
    -z * tan(LEAN) - 0.1
}
fn ring<T>(n: usize, of: impl Fn(f64) -> T) -> Vec<T> {
    (0..=n).map(|i| of((i as f64 / n as f64) * 2.0 * PI)).collect()
}
/// A leg's rows down it: more of them where its measures are far apart.
fn leg_rows() -> Vec<[f64; 3]> {
    let mut rows = Vec::new();
    for (i, row) in LEG.iter().enumerate() {
        if i < LEG.len() - 1 && LEG[i + 1][0] - row[0] > 0.2 {
            rows.extend((0..4).map(|k| [0, 1, 2].map(|j| row[j] + ((LEG[i + 1][j] - row[j]) * f64::from(k)) / 4.0)));
        } else {
            rows.push(*row);
        }
    }
    rows
}
fn leg(shell: &mut Shell, [top, foot]: [f64; 2], side: f64, number: usize) {
    let [tx, tz] = on_oval(STANCE_TOP, side * top);
    let [fx, fz] = on_oval(STANCE_FOOT, side * foot);
    let ty = under(tz);
    let rows: Vec<Vec<At>> = leg_rows()
        .into_iter()
        .map(|[t, wide, deep]| {
            let s = 0.35 * t + 0.65 * smooth(t);
            let (x, y, z) = (tx + (fx - tx) * s, ty + (-STANDS - ty) * t, tz + (fz - tz) * s);
            let n = or_one(length([x, z]));
            let (ox, oz) = (x / n, z / n);
            ring(28, |a| {
                let (c, w) = (cos(a), sin(a));
                At {
                    at: upright([x + ox * c * deep - oz * w * wide, y, z + oz * c * deep + ox * w * wide]),
                    out: upright(unit([(ox * c) / deep - (oz * w) / wide, if t > 0.97 { -2.0 } else { 0.6 }, (oz * c) / deep + (ox * w) / wide])),
                }
            })
        })
        .collect();
    shell.sheet(&rows, PART.leg, number as f64);
}

/// The base: what closes the dish underneath, the legs, the core they stand round.
pub(crate) fn pedestal(shell: &mut Shell) {
    let closing = ring(64, |turn| {
        let [ex, ez] = on_oval(OVAL_DISH, turn);
        let far = length([ex, ez]);
        let [x, z] = [ex, ez].map(|v| v * (1.0 - TUCKED / far));
        let [ux, uz] = on_oval(Oval { across: 0.42, front: 0.34, back: 0.34 }, turn);
        let out = unit([x, -0.5, z]);
        vec![At { at: [x, 0.003 - deep_at(turn), z], out }, At { at: [ux, -0.12, uz], out }, At { at: [0.0, -0.13, 0.0], out: [0.0, -1.0, 0.0] }]
    });
    shell.sheet(&closing, PART.under, -1.0);
    for (number, (l, side)) in LEGS.iter().flat_map(|l| [(*l, 1.0), (*l, -1.0)]).enumerate() {
        leg(shell, l, side, number);
    }
    let core: Vec<Vec<At>> = [false, true]
        .iter()
        .map(|&foot| {
            ring(40, |turn| {
                let [x, z] = on_oval(Oval { across: 0.3, front: 0.18, back: 0.2 }, turn);
                At { at: upright([x, if foot { -STANDS } else { under(z) }, z]), out: upright(unit([x, 0.0, z])) }
            })
        })
        .collect();
    shell.sheet(&core, PART.core, -1.0);
}

/// The ground round its feet, for its shade.
pub(crate) fn floor(shell: &mut Shell) {
    let (w, d) = (STANCE_FOOT.across + 0.11 + SHADE, STANCE_FOOT.front + 0.11 + SHADE);
    let rows: Vec<Vec<At>> = [-1.0, 1.0].iter().map(|&z| [-1.0, 1.0].iter().map(|&x| At { at: upright([x * w, -STANDS, z * d]), out: upright([x, 0.0, z]) }).collect()).collect();
    shell.sheet(&rows, PART.floor, -1.0);
}
