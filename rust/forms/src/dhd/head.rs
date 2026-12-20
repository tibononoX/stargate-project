//! The DHD's head as triangles (today's `dhd/mesh.ts`): an oval dish with a thick rounded rim, which goes on behind as two arms, thinner and thinner,
//! clear of the dish and open between them; a raised key for each symbol; the toothed band and the pleated collar round the dome.
use std::f64::consts::PI;

use base::sums::{atan2, cos, length, power, sin};

use super::layout::{DhdKey, GAP, OVAL_DISH, OVAL_RIM, around, key_outline, on_oval};
use super::mesh::PART;
use super::shell::{At, Shell};
use super::{V3, least, sign, smooth, sub, unit};

/// Where the arms end, radians round from the back.
pub const ARM_END: f64 = 0.52;
/// The rim at the front, at the side, at an arm's end: half its width, half its height, its middle's height over the dish, m.
const RIM: [[f64; 3]; 3] = [[0.061, 0.061, -0.018], [0.047, 0.05, -0.008], [0.02, 0.026, 0.012]];
const PLEATS: usize = 32;

/// The rim so far round: its middle, how thick it is.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct RimAt {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub across: f64,
    pub up: f64,
}
/// The rim so far round from the front (radians, up to the arms' ends on either side).
pub fn rim_at(turn: f64) -> RimAt {
    let side = turn.abs();
    let quarter = PI / 2.0;
    let behind = side > quarter;
    let t = if behind { (side - quarter) / (quarter - ARM_END) } else { smooth(side / quarter) };
    let [a, b] = if behind { [RIM[1], RIM[2]] } else { [RIM[0], RIM[1]] };
    let [x, z] = on_oval(OVAL_RIM, turn);
    RimAt { x, z, y: a[2] + (b[2] - a[2]) * t, across: a[0] + (b[0] - a[0]) * t, up: a[1] + (b[1] - a[1]) * t }
}

pub(crate) fn rim(shell: &mut Shell) {
    let (sides, steps) = (16usize, 112usize);
    // From one arm's end, round the front, to the other's.
    let rows: Vec<Vec<At>> = (0..=steps)
        .map(|i| {
            let turn = (PI - ARM_END) * ((2 * i) as f64 / steps as f64 - 1.0);
            let at = rim_at(turn);
            let lifts = smooth((turn.abs() - 1.3) / 0.6);
            // Out of the oval, level.
            let out = unit([at.x / power(OVAL_RIM.across, 2.0), 0.0, at.z / power(if at.z > 0.0 { OVAL_RIM.front } else { OVAL_RIM.back }, 2.0)]);
            (0..=sides)
                .map(|j| {
                    let a = (j as f64 / sides as f64) * 2.0 * PI;
                    let (c, s) = (cos(a), sin(a));
                    // A little squarer than an ellipse; an arm is round underneath.
                    let square = if s < 0.0 { 0.8 + 0.2 * lifts } else { 0.8 };
                    let (u, v) = (sign(c) * power(c.abs(), square) * at.across, sign(s) * power(s.abs(), square) * at.up);
                    At { at: [at.x + out[0] * u, at.y + v, at.z + out[2] * u], out: unit([(out[0] * c) / at.across, s / at.up, (out[2] * c) / at.across]) }
                })
                .collect()
        })
        .collect();
    shell.sheet(&rows, PART.rim, -1.0);
    // The arms' ends, cut flat.
    let middle = |row: &[At]| row[1..].iter().fold([0.0; 3], |m: V3, c| [m[0] + c.at[0] / sides as f64, m[1] + c.at[1] / sides as f64, m[2] + c.at[2] / sides as f64]);
    for (end, next) in [(&rows[0], &rows[1]), (&rows[steps], &rows[steps - 1])] {
        let out = unit(sub(middle(end), middle(next)));
        let centre = shell.corner(middle(end), out, PART.rim, -1.0);
        let at: Vec<usize> = end.iter().map(|c| shell.corner(c.at, out, PART.rim, -1.0)).collect();
        for i in 1..at.len() {
            shell.triangles.extend_from_slice(&[centre, at[i - 1], at[i]]);
        }
    }
}

/// How much of its back's shape the dish has, so far round from the front (radians): none in front, where its edge is inside the rim.
fn back_at(turn: f64) -> f64 {
    smooth((atan2(sin(turn), cos(turn)).abs() - 0.95) / 0.65)
}
/// Between its front's and its back's.
fn between(turn: f64, front: f64, back: f64) -> f64 {
    front + (back - front) * back_at(turn)
}
/// How far under it goes there, m; how far inside its oval it turns under.
pub(crate) fn deep_at(turn: f64) -> f64 {
    between(turn, 0.05, 0.088)
}
pub(crate) const TUCKED: f64 = 0.02;
const DISH_FOOT: f64 = 0.4;

/// The dish's profile so far round: from under the dial out to its oval edge, over in a wide soft roll and under.
fn dish_profile(turn: f64, far: f64) -> Vec<[f64; 2]> {
    let roll = 8usize;
    // Where it starts to curve over (wider at its sides, where the dial leaves it room), how far out it goes, how low it is there.
    let (from, to, low) = (far - between(turn, 0.012, least(0.12, far - 0.434)), far + between(turn, 0.012, 0.03), between(turn, 0.024, 0.05));
    let deep = deep_at(turn);
    let quarter = |j: usize| (cos(((j + 1) as f64 / roll as f64) * (PI / 2.0)), sin(((j + 1) as f64 / roll as f64) * (PI / 2.0)));
    let mut profile: Vec<[f64; 2]> = [[0.0, -0.004], [0.4, -0.005], [0.8, -0.002], [1.0, 0.0]].iter().map(|&[k, y]| [DISH_FOOT + (from - DISH_FOOT) * k, y]).collect();
    profile.extend((0..roll).map(quarter).map(|(c, s)| [from + (to - from) * s, -low * (1.0 - c)]));
    profile.extend((0..roll).map(quarter).map(|(c, s)| [far - TUCKED + (to - far + TUCKED) * c, -low - (deep - low) * s]));
    profile
}
/// The dish: from under the dial out to its oval edge. Behind, where the arms leave it, it curves over in a wide soft roll and under.
pub(crate) fn dish(shell: &mut Shell) {
    let round = 160usize;
    let rows: Vec<Vec<At>> = (0..=round)
        .map(|i| {
            let turn = (i as f64 / round as f64) * 2.0 * PI;
            let [ox, oz] = on_oval(OVAL_DISH, turn);
            let far = length([ox, oz]);
            let way = [ox / far, oz / far];
            let profile = dish_profile(turn, far);
            (0..profile.len())
                .map(|j| {
                    let [r, y] = profile[j];
                    let (before, after) = (profile[j.saturating_sub(1)], profile[(j + 1).min(profile.len() - 1)]);
                    let (run, rise) = (after[0] - before[0], after[1] - before[1]);
                    At { at: [way[0] * r, y, way[1] * r], out: unit([-way[0] * rise, run, -way[1] * rise]) }
                })
                .collect()
        })
        .collect();
    shell.sheet(&rows, PART.dish, -1.0);
}

/// A key: its top a little inside its edge, the bevel down to the dial round it.
pub(crate) fn key(shell: &mut Shell, k: &DhdKey, index: usize) {
    let segments = 6;
    let top = key_outline(k, GAP / 2.0 + 0.003, segments, super::layout::KEY_HEIGHT);
    let foot = key_outline(k, GAP / 2.0, segments, 0.0);
    let n = top.len();
    // (In strips from arc to arc: the top is a piece of a cone.)
    let half = n / 2;
    for i in 1..half {
        shell.flat(&[top[i - 1], top[i], top[n - 1 - i], top[n - i]], PART.key, index as f64);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        shell.flat(&[top[i], foot[i], foot[j], top[j]], PART.bevel, index as f64);
    }
}

/// Round the dome: a flat band with small teeth pointing out, and under them a steep pleated skirt down to the keys, a ridge under each tooth's
/// point. Radii and heights, m: the band's inside, between two teeth, a tooth's point, its top.
pub(crate) const BAND: [f64; 4] = [0.111, 0.1195, 0.1305, 0.151];
const RIDGE: [[f64; 2]; 2] = [[0.1305, 0.149], [0.1515, 0.111]];
const VALLEY: [[f64; 2]; 2] = [[0.1195, 0.147], [0.1405, 0.109]];

pub(crate) fn collar(shell: &mut Shell) {
    let ring = |r: f64, y: f64, i: f64| -> V3 {
        let [x, z] = around(r, (i / (2 * PLEATS) as f64) * 2.0 * PI);
        [x, y, z]
    };
    // A ridge at each even step, a valley at each odd one.
    for i in (0..2 * PLEATS).step_by(2) {
        let i = i as f64;
        let (before, after) = (i - 1.0, i + 1.0);
        let [inside, between, point, top] = BAND;
        shell.flat(&[ring(inside, top, before), ring(between, top, before), ring(between, top, after), ring(inside, top, after)], PART.band, -1.0);
        shell.flat(&[ring(between, top, before), ring(point, top - 0.002, i), ring(between, top, after)], PART.band, -1.0);
        for side in [before, after] {
            shell.flat(&[ring(RIDGE[0][0], RIDGE[0][1], i), ring(RIDGE[1][0], RIDGE[1][1], i), ring(VALLEY[1][0], VALLEY[1][1], side), ring(VALLEY[0][0], VALLEY[0][1], side)], PART.collar, -1.0);
        }
    }
}
