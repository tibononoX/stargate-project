//! The cap: a soft olive crown on a band round his head, a curved peak.
use std::f32::consts::TAU;

use crate::pouch::{belted, grid, outs, turned};
use crate::sheet::{PLAIN, Sheet, Stuff, Tells};
use crate::stitched::{along, over, stitch};
use crate::v::{P, Q, add, add_k, length, lerp, scale, soft, sub, unit};

/// `all`: his head's places and his hair's; `head`: its joint.
pub fn cap<'a>(all: &[P], brow: f32, colours: [P; 2]) -> [Sheet<'a>; 2] {
    // (Worn a little down behind, over his hair; its peak leaves him his eyes.)
    let lean = |p: P| [p[0], p[1] - 0.09 * p[2], p[2]];
    let back = |p: P| [p[0], p[1] + 0.09 * p[2], p[2]];
    let mine: Vec<P> = all.iter().map(|p| lean(*p)).collect();
    let near: Vec<P> = mine.iter().copied().filter(|p| (p[1] - brow).abs() < 0.03 || p[1] > brow).collect();
    let top = near.iter().fold(0.0f32, |t, p| t.max(p[1]));
    let middle = scale(near.iter().fold([0.0; 3], |s, p| add(s, *p)), 1.0 / near.len().max(1) as f32);
    let far = |t: f32| -> P {
        let (s, c) = (t * TAU).sin_cos();
        let r = near.iter().map(|p| [p[0] - middle[0], p[2] - middle[2]]).filter(|d| (d[0] * c - d[1] * s).abs() < 0.02).map(|d| d[0] * s + d[1] * c).fold(0.05, f32::max);
        [middle[0] + s * r, brow, middle[2] + c * r]
    };
    // (Round his head, from ahead on to his left.)
    let ring = belted(far, [0.0, 1.0, 0.0], 48, 0.0045);
    let centre = scale(ring[..48].iter().fold([0.0; 3], |s, p| add(s, p.0)), 1.0 / 48.0);
    let high = (top - brow + 0.008).max(0.08);
    let round = move |t: f32| -> P {
        // (Evened: no corner at any of its places.)
        let a = t.rem_euclid(1.0) * 48.0 + 0.5;
        let (i, f) = (a as usize, a.fract());
        let p = |k: usize| ring[k % 48].0;
        add_k(add_k(scale(p(i + 47), 0.5 * (1.0 - f) * (1.0 - f)), p(i), 0.5 + f * (1.0 - f)), p(i + 1), 0.5 * f * f)
    };
    // Its section from the band's foot up, over and in to the middle: how much of its width, how high.
    const CUT: [[f32; 2]; 9] = [[0.985, 0.0], [1.0, 0.03], [1.008, 0.27], [1.0, 0.5], [0.965, 0.7], [0.88, 0.86], [0.7, 0.955], [0.38, 0.995], [0.0, 1.0]];
    let r = length(sub(round(0.0), centre)) * 0.5 + length(sub(round(0.25), centre)) * 0.5;
    let gone: Vec<f32> = CUT.iter().scan((0.0, CUT[0]), |(g, was), c| { *g += ((c[0] - was[0]) * r).hypot((c[1] - was[1]) * high); *was = *c; Some(*g) }).collect();
    let vs = gone.clone();
    let wide = TAU * r;
    let shell = { let (round, gone) = (round.clone(), gone.clone()); move |[u, v]: Q| {
        let k = gone.partition_point(|g| *g < v).clamp(1, gone.len() - 1);
        let t = ((v - gone[k - 1]) / (gone[k] - gone[k - 1])).clamp(0.0, 1.0);
        let (w, y) = (lerp(CUT[k - 1][0], CUT[k][0], t), lerp(CUT[k - 1][1], CUT[k][1], t));
        let p = round(u / wide);
        // (Soft cloth: it sinks here and there.)
        let dent = 0.007 * soft(0.3, 0.75, y) * (over([(u / wide).rem_euclid(1.0) * 7.0, y * 2.0], 77) - 0.6);
        let q = [centre[0] + (p[0] - centre[0]) * (w + dent * 6.0 * w), brow + y * high + dent * soft(0.85, 1.0, y), centre[2] + (p[2] - centre[2]) * (w + dent * 6.0 * w)];
        back(q)
    } };
    let us: Vec<f32> = (0..=28).map(|i| (i as f32 / 28.0 - 0.5) * wide).collect();
    let flat = grid(&us, &vs);
    let at: Vec<P> = flat.at.iter().map(|q| shell(*q)).collect();
    let out = outs(&flat, &at);
    let edge = gone[5];
    let tells: Tells = Box::new(move |[u, v]: Q| {
        let mut to = PLAIN;
        to.tone = 0.3 + 0.25 * (over([u / 0.03, v / 0.03], 5) - 0.5) + 0.3 * (-((v - edge) / 0.006).powi(2)).exp();
        for (at, two) in [(0.032, true), (edge, true)] {
            to.high -= 0.001 * (-((v - at) / 0.0012).powi(2)).exp();
            to.open *= 1.0 - 0.4 * (-((v - at) / 0.0014).powi(2)).exp();
            for k in [-0.0045, 0.0045] {
                let (deep, thread) = stitch(v - at - k, u);
                to.high -= if two { deep } else { 0.0 };
                to.tone += 0.3 * thread;
            }
            to.high += 0.0018 * (-(v - at).abs() / 0.012).exp() * (along(u / 0.011, (at * 1000.0) as u32) - 0.5);
        }
        to
    });
    let crown = Sheet { of: "cap", stuff: Stuff::Cotton, colours, flat, at, out, on: turned(shell), tells, stiff: Some(centre) };
    // The peak: from the band's foot out ahead, over its edge and back under.
    let (deep, half) = (0.066, 0.155);
    let peak = move |[u, v]: Q| {
        let a = u / wide;
        let k = (1.0 - (a / half).powi(2)).max(0.0).sqrt();
        let out = if v < deep { v } else { 2.0 * deep - v };
        let foot = round(a);
        let way = unit([foot[0] - centre[0], 0.0, foot[2] - centre[2]]);
        // (All of it ahead, more than out from his head.)
        let ahead = unit(add_k(scale(way, 0.35), [0.0, 0.0, 1.0], 0.65));
        let far = out * k.powf(0.6);
        let drop = 0.2 * far + 1.6 * (u * u) * (0.3 + 0.7 * out / deep);
        let thick = if v < deep { 0.0012 } else { -0.0012 };
        let q = add_k(foot, ahead, far - 0.004);
        back([q[0], brow + 0.004 - drop + thick, q[2]])
    };
    let us: Vec<f32> = (0..=16).map(|i| (i as f32 / 8.0 - 1.0) * half * wide * 0.995).collect();
    let flat = grid(&us, &[0.0, deep * 0.35, deep * 0.7, deep * 0.985, deep * 1.015, deep * 1.4, deep * 2.0]);
    let at: Vec<P> = flat.at.iter().map(|q| peak(*q)).collect();
    let out = outs(&flat, &at);
    let tells: Tells = Box::new(move |[u, v]: Q| {
        let mut to = PLAIN;
        to.tone = 0.3 + 0.25 * (over([u / 0.03, v / 0.03], 6) - 0.5) + 0.45 * soft(0.004, 0.0, (v - deep).abs());
        for k in 0..5 {
            let (deep_, thread) = stitch((v - deep).abs() - 0.006 - 0.009 * k as f32, u);
            to.high -= deep_;
            to.tone += 0.3 * thread;
        }
        to
    });
    let peak = Sheet { of: "cap", stuff: Stuff::Cotton, colours, flat, at, out, on: turned(peak), tells, stiff: Some(centre) };
    [crown, peak]
}
