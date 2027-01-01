//! The boots: black leather over his foot and up his shin, laced ahead, on a thick rubber sole.
use std::f32::consts::{PI, TAU};

use crate::body::Body;
use crate::measured::{Measured, mirrored};
use crate::pouch::{grid, outs, turned};
use crate::sheet::{PLAIN, Sheet, Stuff, Tells};
use crate::stitched::{along, over, stitch};
use crate::v::{P, Q, add_k, length, scale, lerp, mix, soft, sub};

pub const LEATHER: [P; 2] = [[0.085, 0.078, 0.072], [0.24, 0.215, 0.19]];
pub const RUBBER: [P; 2] = [[0.055, 0.053, 0.05], [0.17, 0.155, 0.13]];
/// How thick the leather is over his foot.
const THICK: f32 = 0.0075;
/// And round his shin, over a sock.
const SHAFT: f32 = 0.013;
const AROUND: usize = 28;

/// The left boot's rings, from its top down his shin, round his instep and to his toes: each a middle, the way that is ahead or up in it, how far it goes each way round.
struct Rings {
    middle: Vec<P>,
    up: Vec<P>,
    far: Vec<Vec<f32>>,
    /// How far down it each is, along its middle and along its front.
    gone: Vec<f32>,
    front: Vec<f32>,
}
/// His left foot's ends: heel, toe, and how high his instep is.
fn foot(b: &Body) -> (f32, f32) {
    b.stood.part("shoes").iter().map(|i| b.at[usize::from(*i)]).filter(|p| p[0] > 0.0).fold((f32::INFINITY, f32::NEG_INFINITY), |(l, h), p| (l.min(p[2]), h.max(p[2])))
}
impl Rings {
    fn of(b: &Body, m: &Measured) -> Rings {
        let s = m.size;
        let (_, toe) = foot(b);
        let [_, knee, ankle] = m.leg;
        let shin = |y: f32| mix(knee, ankle, (knee[1] - y) / (knee[1] - ankle[1]));
        let (top, bend) = (m.boot - 0.006 * s, 0.128 * s);
        let turn = add_k(shin(bend), [0.0, 0.0, 1.0], 0.052 * s);
        let (mut middle, mut up) = (Vec::new(), Vec::new());
        for i in 0..9 {
            middle.push(shin(lerp(top, bend, i as f32 / 9.0)));
            up.push([0.0, 0.0, 1.0]);
        }
        for i in 0..=9 {
            let a = i as f32 / 9.0 * PI * 0.5;
            let e = [0.0, a.sin(), a.cos()];
            middle.push(add_k(turn, e, -lerp(0.052, 0.058, i as f32 / 9.0) * s));
            up.push(e);
        }
        let last = middle[middle.len() - 1];
        // (His toes turned out a little: the foot's own line.)
        let ball = b.joint("leftToes");
        for i in 1..=14 {
            let t = 1.0 - (1.0 - i as f32 / 14.0).powf(1.6);
            let z = lerp(last[2], toe + THICK - 0.001, t);
            let k = ((z - last[2]) / (ball[2] - last[2]).max(0.01)).max(0.0);
            middle.push([lerp(last[0], ball[0], k.min(1.6)), lerp(last[1], 0.036 * s, soft(0.0, 1.0, k)), z]);
            up.push([0.0, 1.0, 0.0]);
        }
        let ring = |c: P, e: P, thick: f32| -> Vec<f32> {
            (0..AROUND)
                .map(|i| {
                    let a = i as f32 / AROUND as f32 * TAU;
                    let way = [a.sin(), e[1] * a.cos(), e[2] * a.cos()];
                    let mut r = 0.0;
                    while r < 0.16 && b.far.at(add_k(c, way, r)).0 < thick {
                        r += 0.0008;
                    }
                    r
                })
                .collect()
        };
        let mut far: Vec<Vec<f32>> = middle.iter().zip(&up).enumerate().map(|(k, (c, e))| ring(*c, *e, lerp(SHAFT, THICK, soft(5.0, 14.0, k as f32)))).collect();
        // (Room for his toes: the leather stands over them, and comes down round at the end.)
        let mut wide = [0.0f32; 2];
        for k in 19..far.len() {
            let on = ((middle[k][2] - (toe - 0.034)) / 0.041).clamp(0.0, 1.0);
            let high = (0.074 * s * (1.0 - on * on).sqrt() - middle[k][1]).max(0.001);
            let was = far[k][0];
            let w = [far[k][AROUND / 4], far[k][AROUND * 3 / 4]];
            if on <= 0.0 {
                wide = w;
            }
            // (As broad there as at his toes' foot, and round: a boot has no point.)
            let round = (1.0 - on * on).sqrt();
            let w = [w[0].max(wide[0] * round), w[1].max(wide[1] * round)];
            for i in 0..AROUND {
                let (sin, cos) = (i as f32 / AROUND as f32 * TAU).sin_cos();
                let side = w[usize::from(sin < 0.0)].max(0.004);
                let tall = if cos > 0.0 { high.max(was) } else { (middle[k][1] - 0.008).max(0.004) };
                far[k][i] = far[k][i].max(1.0 / (sin / side).hypot(cos / tall));
            }
        }
        // (Leather over it, not skin: evened.)
        for _ in 0..3 {
            let was = far.clone();
            for k in 1..far.len() - 2 {
                for i in 0..AROUND {
                    let n = was[k - 1][i] + was[k + 1][i] + was[k][(i + 1) % AROUND] + was[k][(i + AROUND - 1) % AROUND];
                    far[k][i] = (0.5 * was[k][i] + 0.125 * n).max(was[k][i] - 0.0015);
                }
            }
        }
        let last = far.len() - 1;
        far[last].iter_mut().for_each(|r| *r = 0.0005);
        let sums = |of: &dyn Fn(usize) -> P| (0..=last).scan((0.0, of(0)), |(g, was), k| { let p = of(k); *g += length(sub(p, *was)); *was = p; Some(*g) }).collect::<Vec<f32>>();
        let gone = sums(&|k| middle[k]);
        let front = sums(&|k| add_k(middle[k], up[k], far[k][0]));
        Rings { middle, up, far, gone, front }
    }
    /// So far round (0: ahead or on top, on to his outer side), so far down.
    fn at(&self, turn: f32, down: f32) -> P {
        let k = self.gone.partition_point(|g| *g < down).clamp(1, self.gone.len() - 1);
        let t = ((down - self.gone[k - 1]) / (self.gone[k] - self.gone[k - 1]).max(1e-6)).clamp(0.0, 1.0);
        let one = |k: usize| {
            let a = turn.rem_euclid(1.0) * AROUND as f32;
            let r = rounded(a, |i| [self.far[k][i.rem_euclid(AROUND as i32) as usize], 0.0, 0.0])[0];
            let (s, c) = (turn * TAU).sin_cos();
            let e = self.up[k];
            add_k(self.middle[k], [s, e[1] * c, e[2] * c], r)
        };
        let last = self.far.len() as i32 - 1;
        let mut p = rounded((k - 1) as f32 + t, |i| one(i.clamp(0, last) as usize));
        p[1] = p[1].max(0.004);
        p
    }
    fn front_at(&self, down: f32) -> f32 {
        let k = self.gone.partition_point(|g| *g < down).clamp(1, self.gone.len() - 1);
        lerp(self.front[k - 1], self.front[k], ((down - self.gone[k - 1]) / (self.gone[k] - self.gone[k - 1]).max(1e-6)).clamp(0.0, 1.0))
    }
}
/// Between places one step apart, with no corner at any of them.
fn rounded(x: f32, at: impl Fn(i32) -> P) -> P {
    let (i, f) = ((x + 0.5).floor(), (x + 0.5).fract());
    let i = i as i32;
    add_k(add_k(scale(at(i - 1), 0.5 * (1.0 - f) * (1.0 - f)), at(i), 0.5 + f * (1.0 - f)), at(i + 1), 0.5 * f * f)
}
/// How wide the sheet is, all round.
const WIDE: f32 = 0.31;
fn sided(left: bool, p: P) -> P {
    if left { p } else { mirrored(p) }
}
pub fn boot<'a>(b: &Body, m: &Measured, left: bool) -> [Sheet<'a>; 2] {
    let rings = Rings::of(b, m);
    let all = rings.gone[rings.gone.len() - 1];
    let us: Vec<f32> = (0..=20).map(|i| (i as f32 / 20.0 - 0.5) * WIDE).collect();
    let vs: Vec<f32> = rings.gone.iter().rev().map(|g| all - g).collect();
    let side = if left { 1.0 } else { -1.0 };
    let laces = rings.front_at(0.02)..rings.front_at(all - 0.105 * m.size);
    let fronts: Vec<Q> = rings.gone.iter().zip(&rings.front).map(|(a, b)| [*a, *b]).collect();
    let place = move |[u, v]: Q| sided(left, rings.at(u / WIDE * side, all - v));
    let flat = grid(&us, &vs);
    let at: Vec<P> = flat.at.iter().map(|q| place(*q)).collect();
    let out = outs(&flat, &at);
    let tells: Tells = Box::new(move |[u, v]: Q| {
        let down = all - v;
        let k = fronts.partition_point(|f| f[0] < down).clamp(1, fronts.len() - 1);
        let g = lerp(fronts[k - 1][1], fronts[k][1], ((down - fronts[k - 1][0]) / (fronts[k][0] - fronts[k - 1][0]).max(1e-6)).clamp(0.0, 1.0));
        laced(u, v, g, &laces, if left { 11 } else { 12 })
    });
    let upper = Sheet { of: "boots", stuff: Stuff::Leather, colours: LEATHER, flat, at, out, on: turned(place), tells, stiff: None };
    [upper, sole(b, left)]
}
/// The upper's face: `u` round from ahead, `v` up from its toe; `g` how far down its front.
fn laced(u: f32, v: f32, g: f32, laces: &std::ops::Range<f32>, seed: u32) -> crate::sheet::Told {
    let mut to = PLAIN;
    to.tone = 0.16 + 0.35 * (over([u / 0.02, v / 0.02], seed) - 0.35).max(0.0) + 0.25 * soft(0.06, 0.0, v);
    // (Creased where the foot bends.)
    let bends = (-((v - 0.095) / 0.022).powi(2)).exp() * soft(0.075, 0.03, u.abs());
    to.high += 0.0016 * bends * (along(v / 0.0065 + 0.35 * along(u / 0.02, seed), seed + 2) - 0.5) + 0.0006 * (over([u / 0.012, v / 0.012], seed + 5) - 0.5);
    let row = |to: &mut crate::sheet::Told, off: f32, gone: f32| {
        let (deep, thread) = stitch(off, gone);
        to.high -= deep;
        to.tone += 0.25 * thread;
    };
    // The toe's cap.
    let cap = v - 0.062 - 0.012 * (u / 0.06).powi(2);
    if cap.abs() < 0.03 {
        to.high += 0.0012 * soft(0.0006, -0.0006, cap);
        row(&mut to, cap + 0.003, u);
        row(&mut to, cap + 0.0065, u);
    }
    if laces.contains(&g) {
        // The facings either side of the tongue, their holes, and the laces over it.
        let (x, edge) = (u.abs(), 0.0165);
        to.high += if x > edge { 0.0018 * soft(0.034, 0.032, x) } else { -0.0012 };
        to.open *= 1.0 - 0.5 * (-((x - edge) / 0.0015).powi(2)).exp();
        row(&mut to, x - 0.031, g);
        let each = 0.019;
        let f = (g / each).fract() - 0.5;
        let hole = (x - 0.0235).hypot(f * each);
        to.high += 0.0012 * soft(0.0045, 0.0035, hole) - 0.0014 * soft(0.0022, 0.0015, hole);
        if x < 0.0245 {
            let cross = |lean: f32| (-(((f * each) - lean * u * 0.28) / 0.0021).powi(2)).exp();
            let lace = cross(1.0).max(cross(-1.0));
            to.high += 0.0026 * lace;
            to.open *= 1.0 - 0.35 * (1.0 - lace) * soft(0.0245, 0.02, x);
        }
    } else if g < laces.start + 0.004 {
        // The padded top.
        row(&mut to, g - 0.014, u);
        to.high += 0.002 * (g / 0.014 * PI).sin().max(0.0);
    }
    // The heel's piece.
    let back = WIDE * 0.5 - u.abs();
    if back < 0.05 {
        row(&mut to, back - 0.03, v);
        to.high += 0.0009 * soft(0.0325, 0.0315, back);
    }
    to
}
/// The sole: a band round the foot, from under it, up its side and in over its edge.
fn sole<'a>(b: &Body, left: bool) -> Sheet<'a> {
    let low: Vec<Q> = b.stood.part("shoes").iter().map(|i| b.at[usize::from(*i)]).filter(|p| p[0] > 0.0 && p[1] < 0.035).map(|p| [p[0], p[2]]).collect();
    let middle: Q = std::array::from_fn(|k| low.iter().map(|p| p[k]).sum::<f32>() / low.len().max(1) as f32);
    // (Its line: of each way out, the farthest; hollow at the arch as a foot is, half way.)
    let many = 72;
    let far = |a: f32| {
        let (s, c) = a.sin_cos();
        low.iter().map(|p| [p[0] - middle[0], p[1] - middle[1]]).filter(|d| (d[0] * -s + d[1] * c).abs() < 0.012 + 0.03 * s.abs()).map(|d| d[0] * c + d[1] * s).fold(0.0, f32::max)
    };
    let mut line: Vec<f32> = (0..many).map(|i| far(i as f32 / many as f32 * TAU)).collect();
    for _ in 0..4 {
        let was = line.clone();
        (0..many).for_each(|i| line[i] = 0.5 * was[i] + 0.25 * (was[(i + 1) % many] + was[(i + many - 1) % many]));
    }
    let edge = move |t: f32, out: f32| -> P {
        let a = t.rem_euclid(1.0) * many as f32;
        let r = lerp(line[a as usize % many], line[(a as usize + 1) % many], a.fract()) + out;
        let (s, c) = (t * TAU).sin_cos();
        [middle[0] + r * c, 0.0, middle[1] + r * s]
    };
    // Its section: out and up, how far along the sheet.
    const CUT: [[f32; 3]; 6] = [[0.0, -0.012, 0.0005], [0.016, 0.0035, 0.001], [0.019, 0.0055, 0.004], [0.035, 0.0065, 0.02], [0.038, 0.0045, 0.0235], [0.048, -0.007, 0.0255]];
    let long = 0.72;
    let place = move |[u, v]: Q| {
        let k = CUT.partition_point(|c| c[0] < v).clamp(1, CUT.len() - 1);
        let t = ((v - CUT[k - 1][0]) / (CUT[k][0] - CUT[k - 1][0])).clamp(0.0, 1.0);
        let (out, y) = (lerp(CUT[k - 1][1], CUT[k][1], t), lerp(CUT[k - 1][2], CUT[k][2], t));
        let p = edge(if left { -u } else { u } / long, out);
        // (Its toe a little off the ground.)
        sided(left, [p[0], y + 0.012 * soft(0.06, 0.16, p[2] - middle[1]), p[2]])
    };
    let us: Vec<f32> = (0..=40).map(|i| long * i as f32 / 40.0).collect();
    let flat = grid(&us, &CUT.map(|c| c[0]));
    let at: Vec<P> = flat.at.iter().map(|q| place(*q)).collect();
    let out = outs(&flat, &at);
    let tells: Tells = Box::new(move |[u, v]: Q| {
        let mut to = PLAIN;
        to.tone = 0.15 + 0.5 * soft(0.03, 0.018, v) * over([u / 0.03, v / 0.008], 31);
        let tread = soft(0.026, 0.024, v);
        let gap = ((u / 0.0125).fract() - 0.5).abs();
        to.high -= 0.003 * tread * soft(0.36, 0.44, gap);
        to.open *= 1.0 - 0.6 * tread * soft(0.34, 0.44, gap);
        to.high -= 0.0009 * (-((v - 0.029) / 0.0009).powi(2)).exp();
        let (deep, thread) = stitch(v - 0.0415, u);
        to.high -= deep;
        to.tone += 0.5 * thread;
        to
    });
    let on = turned(place);
    Sheet { of: "boots", stuff: Stuff::Rubber, colours: RUBBER, flat, at, out, on, tells, stiff: None }
}
