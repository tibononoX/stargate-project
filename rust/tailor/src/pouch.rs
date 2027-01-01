//! Pouches, flaps, straps: a box folded open on its sheet, its sides beside its face; a band along a line.
use crate::flat::Flat;
use crate::sheet::{On, PLAIN, Sheet, Stuff, Tells, Told};
use crate::stitched::{along, over, stitch};
use crate::v::{P, Q, add, add_k, cross, dot, length, lerp, scale, soft, sub, unit};

/// A box lying on something: how wide, high and deep, how round its edges are, how round its corners seen from ahead, how much its face swells.
#[derive(Clone, Copy)]
pub struct Size {
    pub wide: f32,
    pub high: f32,
    pub deep: f32,
    pub round: f32,
    pub corner: f32,
    pub full: f32,
}
/// How it is made: a line of stitches so far in from its edges; a stud; ribs of webbing across it.
#[derive(Clone, Copy)]
pub struct Make {
    pub stitched: f32,
    pub stud: Option<Q>,
    pub worn: f32,
    pub seed: u32,
}
/// A side's way from its foot, up it, round its edge and over: where it is across, how high, for so far along the sheet from the middle.
fn section(a: f32, half: f32, deep: f32, round: f32) -> (f32, f32) {
    let r = round.min(deep).min(half);
    let flat = half - r;
    let arc = r * std::f32::consts::FRAC_PI_2;
    let (s, a) = (a.signum(), a.abs());
    if a <= flat {
        (s * a, deep)
    } else if a <= flat + arc {
        let t = (a - flat) / r;
        (s * (flat + r * t.sin()), deep - r + r * t.cos())
    } else {
        (s * half, deep - r - (a - flat - arc))
    }
}
/// How far from the middle its sheet goes.
fn reach(half: f32, deep: f32, round: f32) -> f32 {
    let r = round.min(deep).min(half);
    half - r + r * std::f32::consts::FRAC_PI_2 + deep - r
}
/// A grid of a sheet: at these places across and up.
pub fn grid(us: &[f32], vs: &[f32]) -> Flat {
    let at: Vec<Q> = vs.iter().flat_map(|v| us.iter().map(move |u| [*u, *v])).collect();
    let w = us.len() as u32;
    let mut triangles = Vec::new();
    for j in 0..vs.len() as u32 - 1 {
        for i in 0..w - 1 {
            let a = j * w + i;
            let flip = (i < w / 2) == (j < vs.len() as u32 / 2);
            triangles.extend(if flip { [[a, a + 1, a + w], [a + 1, a + w + 1, a + w]] } else { [[a, a + 1, a + w + 1], [a, a + w + 1, a + w]] });
        }
    }
    Flat { at, sides: Vec::new(), triangles }
}
/// Which way out each corner of a sheet looks, those at one place taken together.
pub fn outs(flat: &Flat, at: &[P]) -> Vec<P> {
    let mut one: std::collections::HashMap<[i32; 3], P> = std::collections::HashMap::new();
    let key = |p: P| p.map(|v| (v * 2e4).round() as i32);
    for t in &flat.triangles {
        let [a, b, c] = t.map(|i| at[i as usize]);
        let n = cross(sub(b, a), sub(c, a));
        for p in [a, b, c] {
            let to = one.entry(key(p)).or_insert([0.0; 3]);
            *to = add(*to, n);
        }
    }
    at.iter().map(|p| unit(one.get(&key(*p)).copied().unwrap_or([0.0, 1.0, 0.0]))).collect()
}
/// The way out of a sheet anywhere, by the places round it.
pub fn turned<'a>(at: impl Fn(Q) -> P + Sync + Send + 'a) -> On<'a> {
    Box::new(move |q| {
        let d = 0.0006;
        let (x, y) = (sub(at([q[0] + d, q[1]]), at([q[0] - d, q[1]])), sub(at([q[0], q[1] + d]), at([q[0], q[1] - d])));
        (at(q), unit(cross(x, y)))
    })
}
/// A box on `base` (where a place across and up from its middle is, and the way out there).
pub fn boxed<'a>(of: &'static str, (stuff, colours): (Stuff, [P; 2]), s: Size, make: Make, base: impl Fn(Q) -> (P, P) + Sync + Send + Clone + 'a) -> Sheet<'a> {
    let (w, h) = (s.wide * 0.5, s.high * 0.5);
    let (rw, rh) = (reach(w, s.deep, s.round), reach(h, s.deep, s.round));
    let foot = if s.deep > 0.015 { 0.014 } else { 0.004 };
    let middle = base([0.0, 0.0]).0;
    let place = move |[u, v]: Q| {
        let ((mut x, zx), (mut y, zy)) = (section(u, w, s.deep, s.round), section(v, h, s.deep, s.round));
        // (Its corners seen from ahead, rounded.)
        let (cx, cy) = (x.abs() - (w - s.corner), y.abs() - (h - s.corner));
        if cx > 0.0 && cy > 0.0 {
            let k = s.corner / cx.hypot(cy).max(s.corner);
            (x, y) = (x.signum() * (w - s.corner + cx * k), y.signum() * (h - s.corner + cy * k));
        }
        let swell = s.full * (1.0 - (x / w).powi(2)).max(0.0) * (1.0 - (y / h).powi(2)).max(0.0);
        let z = zx.min(zy).max(-foot) + swell;
        let (p, n) = base([x, y]);
        add_k(p, n, z)
    };
    let lines = |half: f32, r: f32| {
        let edge = s.round.min(s.deep).min(half);
        let (flat, arc) = (half - edge, edge * std::f32::consts::FRAC_PI_2);
        let inner = ((flat * 2.0) / 0.035).ceil().max(1.0) as usize;
        let mut out = vec![-r - foot];
        out.extend([-(flat + arc), -(flat + arc * 0.5)]);
        out.extend((0..=inner).map(|i| lerp(-flat, flat, i as f32 / inner as f32)));
        out.extend([flat + arc * 0.5, flat + arc, r + foot]);
        out
    };
    let flat = grid(&lines(w, rw), &lines(h, rh));
    let at: Vec<P> = flat.at.iter().map(|q| place(*q)).collect();
    let out = outs(&flat, &at);
    let tells = move |[u, v]: Q| {
        let (dx, dy) = (w - u.abs(), h - v.abs());
        let mut to = PLAIN;
        let edge = dx.min(dy);
        to.tone = make.worn + 0.2 * (over([u / 0.03, v / 0.03], make.seed) - 0.5) + 0.35 * soft(0.006, 0.0, edge.abs()) * (0.4 + 0.6 * along((u + v) / 0.01, make.seed));
        // (Its edges bound: a tape round them.)
        to.high += 0.0007 * soft(0.0065, 0.0055, edge.abs());
        if make.stitched > 0.0 && edge > 0.0 {
            let (deep, thread) = stitch(edge - make.stitched, if dx < dy { v } else { u });
            to.high -= deep;
            to.tone += 0.25 * thread;
            to.high += 0.0011 * (-edge / 0.02).exp() * (along(if dx < dy { v } else { u } / 0.012, make.seed + 3) - 0.5);
        }
        if let Some(c) = make.stud {
            let d = (u - c[0]).hypot(v - c[1]);
            to.high += 0.002 * soft(0.0075, 0.0055, d) - 0.0008 * soft(0.004, 0.003, d);
            to.open *= 1.0 - 0.5 * (-((d - 0.008) / 0.0012).powi(2)).exp();
        }
        // (Shut in at its foot.)
        to.open *= 1.0 - 0.6 * soft(0.0, 1.0, (u.abs() - w).max(v.abs() - h) / s.deep.max(0.004));
        to
    };
    Sheet { of, stuff, colours, flat, at, out, on: turned(place), tells: Box::new(tells), stiff: Some(middle) }
}
/// Where a place across and up from `q` on a sheet is, turned by so much: what a box lies on.
pub fn on_sheet<'a>(at: impl Fn(Q) -> (P, P) + Sync + Send + Clone + 'a, q: Q, turn: f32) -> impl Fn(Q) -> (P, P) + Sync + Send + Clone + 'a {
    let (s, c) = turn.sin_cos();
    move |[x, y]| at([q[0] + x * c - y * s, q[1] + x * s + y * c])
}
/// The same bent round him: its sides go back as on a round so large.
pub fn bent(on: impl Fn(Q) -> (P, P) + Sync + Send + Clone, round: f32) -> impl Fn(Q) -> (P, P) + Sync + Send + Clone {
    move |[a, b]| {
        let ((p, n), (q, _)) = (on([a, b]), on([a + 0.01, b]));
        (add_k(p, n, -a * a / (2.0 * round)), unit(add_k(n, unit(sub(q, p)), a / round)))
    }
}
/// A flat face in the air: its middle, which way it looks and which way is up on it.
pub fn face(middle: P, out: P, up: P) -> impl Fn(Q) -> (P, P) + Sync + Send + Clone {
    let n = unit(out);
    let y = unit(add_k(up, n, -dot(up, n)));
    let x = cross(y, n);
    move |[a, b]| (add_k(add_k(middle, x, a), y, b), n)
}

/// A band along a line: its places and the way out at each, so wide, so thick.
pub fn strap<'a>(of: &'static str, (stuff, colours): (Stuff, [P; 2]), path: Vec<(P, P)>, [wide, thick]: Q, rows: usize, seed: u32, stiff: Option<P>) -> Sheet<'a> {
    let gone: Vec<f32> = path.iter().scan((0.0, path[0].0), |(g, was), (p, _)| {
        *g += length(sub(*p, *was));
        *was = *p;
        Some(*g)
    }).collect();
    let all = gone[gone.len() - 1];
    let w = wide * 0.5;
    let place = move |[u, v]: Q| {
        let g = u.clamp(0.0, all);
        let k = gone.partition_point(|x| *x < g).clamp(1, gone.len() - 1);
        let t = ((g - gone[k - 1]) / (gone[k] - gone[k - 1]).max(1e-6)).clamp(0.0, 1.0);
        let (p, n) = (crate::v::mix(path[k - 1].0, path[k].0, t), unit(crate::v::mix(path[k - 1].1, path[k].1, t)));
        // (Which way it runs, evened: no corner where two parts meet.)
        let run = |k: usize| sub(path[(k + 1).min(path.len() - 1)].0, path[k.saturating_sub(1)].0);
        let along = unit(crate::v::mix(unit(run(k - 1)), unit(run(k)), t));
        let across = unit(cross(n, along));
        let (y, z) = section(v, w, thick + 0.003, thick * 0.7);
        add_k(add_k(p, across, y), n, z - 0.003)
    };
    let r = reach(w, thick + 0.003, thick * 0.7);
    let many = (all / 0.022).ceil() as usize;
    let us: Vec<f32> = (0..=many).map(|i| all * i as f32 / many as f32).collect();
    let flat = grid(&us, &[-r, -(w - thick * 0.2), w - thick * 0.2, r]);
    let at: Vec<P> = flat.at.iter().map(|q| place(*q)).collect();
    let out = outs(&flat, &at);
    let tells: Tells = Box::new(move |[u, v]: Q| {
        let mut to = Told { tone: 0.25 + 0.2 * (over([u / 0.02, v / 0.02], seed) - 0.5) + 0.3 * soft(w - 0.004, w, v.abs()), ..PLAIN };
        for k in 0..rows {
            let at = if rows == 1 { 0.0 } else { lerp(-(w - 0.004), w - 0.004, k as f32 / (rows - 1) as f32) };
            let (deep, thread) = stitch(v - at, u);
            to.high -= deep;
            to.tone += 0.2 * thread;
        }
        to
    });
    Sheet { of, stuff, colours, flat, at, out, on: turned(place), tells, stiff }
}
/// A closed line round something, evened: its hull's, so that a belt bridges what is hollow; each place with the way out.
pub fn belted(at: impl Fn(f32) -> P, axis: P, many: usize, off: f32) -> Vec<(P, P)> {
    let p: Vec<P> = (0..many).map(|i| at(i as f32 / many as f32)).collect();
    let middle = scale(p.iter().fold([0.0; 3], |s, q| add(s, *q)), 1.0 / many as f32);
    let axis = unit(axis);
    let x = unit(sub(p[0], add_k(middle, axis, dot(sub(p[0], middle), axis))));
    let y = cross(axis, x);
    let polar: Vec<Q> = p.iter().map(|q| { let d = sub(*q, middle); [dot(d, x), dot(d, y)] }).collect();
    // Of each way round, how far its hull goes: the least that holds every place.
    let far = |a: f32| {
        let (s, c) = a.sin_cos();
        let mut best = f32::INFINITY;
        for i in 0..72 {
            let b = a + (i as f32 - 35.5) / 72.0 * std::f32::consts::PI;
            let (bs, bc) = b.sin_cos();
            let hold = polar.iter().map(|q| q[0] * bc + q[1] * bs).fold(0.0, f32::max);
            best = best.min(hold / (bc * c + bs * s).max(1e-3));
        }
        best + off
    };
    let round: Vec<P> = (0..many).map(|i| { let a = i as f32 / many as f32 * std::f32::consts::TAU; let r = far(a); add_k(add_k(middle, x, r * a.cos()), y, r * a.sin()) }).collect();
    let n = |i: usize| unit(cross(sub(round[(i + 1) % many], round[(i + many - 1) % many]), axis));
    (0..=many).map(|i| (round[i % many], n(i % many))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A box's sheet is as long as what it folds into, and its face is as deep as asked.
    #[test]
    fn a_box_folds() {
        let s = Size { wide: 0.1, high: 0.14, deep: 0.03, round: 0.006, corner: 0.01, full: 0.0 };
        let b = boxed("vest", (Stuff::Nylon, [[0.1; 3]; 2]), s, Make { stitched: 0.004, stud: None, worn: 0.2, seed: 1 }, face([0.0; 3], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]));
        let (p, n) = (b.on)([0.0, 0.0]);
        assert!((p[2] - 0.03).abs() < 1e-5 && n[2] > 0.99, "{p:?} {n:?}");
        assert!((0..b.flat.triangles.len()).all(|i| { let t = b.flat.triangles[i].map(|i| b.at[i as usize]); let n = cross(sub(t[1], t[0]), sub(t[2], t[0])); length(n) < 1e-9 || n[2] > -1e-6 }));
        let far = b.at.iter().fold(0.0f32, |m, p| m.max(p[0]));
        assert!((far - 0.05).abs() < 1e-4, "{far}");
    }
}
