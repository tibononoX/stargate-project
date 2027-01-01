//! What is drawn, sheet by sheet: a flat piece of something (a sleeve, a flap, a pouch folded open), where each place of it is on him, what is on it that a light mesh cannot hold, and the light mesh.
use crate::flat::{Flat, evenly, long, within};
use crate::sewn::{Sampled, Sewn};
use crate::v::{P, Q, add_k, cross, dot, length, off_line, scale, soft, sub, unit};

/// What a thing is made of, as the game draws it (`draw/shaders/worn_cloth.wgsl` has them in this order).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stuff {
    Cotton,
    Rib,
    Nylon,
    Webbing,
    Leather,
    Rubber,
    Hard,
    Velcro,
    Sewn,
    Knit,
}
/// What is at a place of a sheet: how far it stands over it, m; how worn (0: its own colour, 1: its second one); how shut in by what lies on it (1: open).
#[derive(Clone, Copy)]
pub struct Told {
    pub high: f32,
    pub tone: f32,
    pub open: f32,
}
pub const PLAIN: Told = Told { high: 0.0, tone: 0.3, open: 1.0 };
pub type On<'a> = Box<dyn Fn(Q) -> (P, P) + Sync + Send + 'a>;
pub type Tells<'a> = Box<dyn Fn(Q) -> Told + Sync + Send + 'a>;
pub struct Sheet<'a> {
    /// The garment it is of (`forms::person::worn::GARMENTS`).
    pub of: &'static str,
    pub stuff: Stuff,
    /// Its own colour and its worn one, as the eye sees them.
    pub colours: [P; 2],
    /// The light mesh, flat, where its corners are and which way out they look.
    pub flat: Flat,
    pub at: Vec<P>,
    pub out: Vec<P>,
    /// Where a place truly is, and the way out there.
    pub on: On<'a>,
    pub tells: Tells<'a>,
    /// Moved whole with what is under this place of him; or bending as he does.
    pub stiff: Option<P>,
}
impl Sheet<'_> {
    /// The ends of it, flat.
    pub fn ends(&self) -> [Q; 2] {
        self.flat.at.iter().fold([[f32::INFINITY; 2], [f32::NEG_INFINITY; 2]], |[l, h], p| [[l[0].min(p[0]), l[1].min(p[1])], [h[0].max(p[0]), h[1].max(p[1])]])
    }
}

/// A sewn garment, any place of any piece found: where it is and the way out.
pub struct Fine<'a> {
    pub sewn: &'a Sewn,
    pub out: &'a [P],
    pub found: Vec<Sampled<'a>>,
}
impl<'a> Fine<'a> {
    pub fn of(sewn: &'a Sewn, out: &'a [P]) -> Fine<'a> {
        Fine { sewn, out, found: sewn.panels.iter().map(|p| Sampled::of(&p.flat)).collect() }
    }
    pub fn at(&self, panel: usize, q: Q) -> (P, P) {
        let p = &self.sewn.panels[panel];
        let Some((t, by)) = self.found[panel].find(q) else { return ([0.0; 3], [0.0, 1.0, 0.0]) };
        let mix = |l: &[P]| (0..3).fold([0.0; 3], |s, k| add_k(s, l[p.of[t[k] as usize] as usize], by[k]));
        (mix(&self.sewn.at), unit(mix(self.out)))
    }
    /// The same, evened over so far round it: what a light mesh has of it.
    pub fn even(&self, panel: usize, q: Q, over: f32) -> (P, P) {
        let (mut at, mut out, mut all) = ([0.0; 3], [0.0; 3], 0.0);
        let p = &self.sewn.panels[panel].flat;
        let held = &p.at;
        for (dx, dy, w) in [(0.0, 0.0, 2.0), (0.7, 0.0, 1.0), (-0.7, 0.0, 1.0), (0.0, 0.7, 1.0), (0.0, -0.7, 1.0), (0.5, 0.5, 0.7), (-0.5, 0.5, 0.7), (0.5, -0.5, 0.7), (-0.5, -0.5, 0.7)] {
            let r = [q[0] + dx * over, q[1] + dy * over];
            // (Off the piece there is nothing to even with.)
            if w < 2.0 && self.found[panel].find(r).is_none_or(|(t, by)| { let f: Q = std::array::from_fn(|k| (0..3).map(|j| held[t[j] as usize][k] * by[j]).sum()); (f[0] - r[0]).hypot(f[1] - r[1]) > 0.002 }) {
                continue;
            }
            let (a, o) = self.at(panel, r);
            (at, out, all) = (add_k(at, a, w), add_k(out, o, w), all + w);
        }
        (scale(at, 1.0 / all), unit(out))
    }
}

/// A shape laid flat on something: its line, how thick, how far in from its edge it is at its full height.
#[derive(Clone)]
pub struct Shape {
    pub line: Vec<Q>,
    pub thick: f32,
    pub rim: f32,
    /// How much more it stands out in its middle.
    pub full: f32,
    /// A flap: sewn flat at its upper side, so high, and standing off more and more down to its lower one: how far down, how much.
    pub hangs: Option<[f32; 3]>,
}
pub fn closed(line: &[Q]) -> Vec<Q> {
    line.iter().copied().chain([line[0]]).collect()
}
/// How far a place is from a closed line; under 0 within it.
pub fn from_edge(line: &[Q], p: Q) -> f32 {
    let d = (0..line.len()).map(|i| off_line(p, line[i], line[(i + 1) % line.len()]).0).fold(f32::INFINITY, f32::min);
    if within(line, p) { -d } else { d }
}
impl Shape {
    pub fn high(&self, p: Q) -> f32 {
        let d = -from_edge(&self.line, p);
        let up = (1.0 - (1.0 - (d / self.rim).clamp(0.0, 1.0)).powi(2)).sqrt();
        // (Its foot a little over what it lies on: both are light, and neither follows the other's bends.)
        0.0005 + (self.thick + self.hangs.map_or(0.0, |[top, down, more]| more * ((top - p[1]) / down).clamp(0.0, 1.0)) - 0.0005) * up + self.full * soft(0.0, 0.035, d)
    }
    /// It filled: a ring at its edge, another where it is at its height, then places so far apart.
    pub fn filled(&self, each: f32) -> Flat {
        let line = closed(&self.line);
        let many = (long(&line) / each).ceil() as usize + 1;
        // (Its corners kept: side by side.)
        let mut sides: Vec<Vec<Q>> = Vec::new();
        for i in 0..self.line.len() {
            let (a, b) = (self.line[i], self.line[(i + 1) % self.line.len()]);
            let n = ((a[0] - b[0]).hypot(a[1] - b[1]) / each).ceil() as usize + 1;
            sides.push(evenly(&[a, b], n.max(2).min(many)));
        }
        let mut held = Vec::new();
        for s in &sides {
            for w in s.windows(2) {
                let m = [0.5 * (w[0][0] + w[1][0]), 0.5 * (w[0][1] + w[1][1])];
                let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
                let l = d[0].hypot(d[1]).max(1e-6);
                held.push([m[0] - d[1] / l * self.rim, m[1] + d[0] / l * self.rim]);
            }
        }
        filled_with(&sides, each, &held)
    }
}
/// As `Flat::of`, what is held kept however near the edge it is.
fn filled_with(sides: &[Vec<Q>], each: f32, held: &[Q]) -> Flat {
    let line: Vec<Q> = sides.iter().flat_map(|s| s[..s.len() - 1].to_vec()).collect();
    let mut f = Flat::of(sides, each, &[]);
    let near = |a: Q, b: Q| (a[0] - b[0]).hypot(a[1] - b[1]);
    let first = line.len();
    let kept: Vec<Q> = held.iter().copied().filter(|h| within(&line, *h)).collect();
    let mut at = f.at[..first].to_vec();
    for h in kept {
        if at[first..].iter().all(|a| near(*a, h) > each * 0.3) {
            at.push(h);
        }
    }
    let ring = at.len();
    let inner: Vec<Q> = f.at[first..].iter().copied().filter(|p| at[first..ring].iter().all(|a| near(*a, *p) > each * 0.55)).collect();
    at.extend(inner);
    f.triangles = crate::flat::delaunay(&at).into_iter().filter(|t| within(&line, std::array::from_fn(|k| t.iter().map(|i| at[*i as usize][k]).sum::<f32>() / 3.0))).collect();
    f.at = at;
    f
}

/// The two ways along a triangle's sheet, as the card has them from how its places and its flat ones change (`worn_cloth.wgsl` does the same sum).
pub fn ways(at: [P; 3], flat: [Q; 3]) -> [P; 2] {
    let (e, f) = (sub(at[1], at[0]), sub(at[2], at[0]));
    let (a, b) = ([flat[1][0] - flat[0][0], flat[1][1] - flat[0][1]], [flat[2][0] - flat[0][0], flat[2][1] - flat[0][1]]);
    let all = a[0] * b[1] - a[1] * b[0];
    let k = if all.abs() < 1e-12 { 0.0 } else { 1.0 / all };
    [scale(add_k(scale(e, b[1]), f, -a[1]), k), scale(add_k(scale(f, a[0]), e, -b[0]), k)]
}
/// A way told by a face's own: across its two ways and out of it.
pub fn frame(n: P, [x, _]: [P; 2]) -> [P; 3] {
    let t = unit(add_k(x, n, -dot(x, n)));
    [t, cross(n, t), n]
}
pub fn told_in([t, b, n]: [P; 3], w: P) -> P {
    [dot(w, t), dot(w, b), dot(w, n)]
}
/// The way out of a sheet where something stands on it: by how its height changes.
pub fn leaning(out: P, [x, y]: [P; 2], [dx, dy]: Q) -> P {
    let (lx, ly) = (length(x).max(0.2), length(y).max(0.2));
    unit(add_k(add_k(out, x, -dx / (lx * lx)), y, -dy / (ly * ly)))
}
