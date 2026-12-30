//! One sheet of the Tel'tak's hull as triangles: a net of places over it, each with its way out, and what is laid on it (an inlay let into it, a line
//! engraved, a window) cut out of those very triangles. All that is on a sheet lies on its net, so that nothing of it stands off it, however coarse. Its own lengths are in the pictures' unit: as big as the ship is made, so is
//! all that is laid on it.
use super::line::Over;
use super::shape::SCALE;
use crate::jumper::mesh::{Corner, How, Mesh, WALL, add, cross, dot, mat, mul, sub, unit};
use crate::jumper::relief::{area2, keep_side, least, most, triangles};
use crate::jumper::{P2, V3};
use base::sums::{length, sqrt};

/// What a piece laid on a sheet is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Laid {
    /// Painted on it: its colour, its material.
    Painted(V3, f64),
    /// Let into it, so deep: its floor's colour and material.
    Sunk(V3, f64, f64),
    /// A window seen through: its pane so deep, its reveal as deep as the second.
    Pane(f64, f64),
    /// Nothing there: a hole.
    Hole,
}
/// Something laid on a sheet: the convex pieces it fills, in the sheet's own two lengths, and its outline (none for a line engraved).
pub struct Mark {
    pub what: Laid,
    pieces: Vec<Vec<P2>>,
    outline: Vec<P2>,
    /// A line's: how far along it and off its middle each corner of its pieces is; how wide it is.
    along: (Vec<[P2; 3]>, f64),
}
/// None of them: no line.
const NO_LINE: (Vec<[P2; 3]>, f64) = (Vec::new(), 0.0);
impl Mark {
    /// As much of it as lies within another, as something else: a seam across an inlay, on that one's floor.
    pub fn within(&self, of: &Mark, what: Laid) -> Mark {
        let both = |p: &Vec<P2>| of.pieces.iter().filter(|c| !apart(p, c)).filter_map(|c| split(p.clone(), c).0).collect::<Vec<_>>();
        Mark { what, pieces: self.pieces.iter().flat_map(both).collect(), outline: Vec::new(), along: NO_LINE }
    }
}
/// Which of a sheet's edges are turned in, and how far: what is seen of its thickness from beside it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Turned {
    pub top: f64,
    pub foot: f64,
    pub fore: f64,
    pub aft: f64,
}
pub struct Sheet {
    /// How many squares along it and down it; how long it is along and down.
    many: [usize; 2],
    long: P2,
    places: Vec<V3>,
    ways: Vec<V3>,
}
/// How near its edge a way out is taken: at a corner where all of it meets there is none.
const IN: f64 = 0.006;

/// A place kept on its own half of the ship: what is let in at the middle would come out through the other half.
fn held(p: V3) -> V3 {
    [p[0].max(0.0), p[1], p[2]]
}

impl Sheet {
    /// A sheet so many squares along and down, facing the side `out` is on; `middle`: its edge at u = 0 lies on the ship's middle, over which it goes on.
    pub fn new(over: &Over, many: [usize; 2], out: V3, middle: bool) -> Sheet {
        let way = |u: f64, v: f64| {
            let (u, v) = (u.clamp(IN, 1.0 - IN), v.clamp(IN, 1.0 - IN));
            let e = IN / 2.0;
            unit(cross(sub(over(u + e, v), over(u - e, v)), sub(over(u, v + e), over(u, v - e))))
        };
        let side = if dot(way(0.5, 0.5), out) < 0.0 { -1.0 } else { 1.0 };
        let (mut places, mut ways) = (Vec::new(), Vec::new());
        for j in 0..=many[1] {
            for i in 0..=many[0] {
                let (u, v) = (i as f64 / many[0] as f64, j as f64 / many[1] as f64);
                let mut n = mul(way(u, v), side);
                if middle && i == 0 {
                    n = unit([0.0, n[1], n[2]]);
                }
                places.push(over(u, v));
                ways.push(n);
            }
        }
        let run = |of: &dyn Fn(f64) -> V3| (0..32).fold(0.0, |s, k| s + length(sub(of(f64::from(k + 1) / 32.0), of(f64::from(k) / 32.0))));
        let long = [[0.2, 0.5, 0.8].iter().fold(0.0, |s, v| s + run(&|t| over(t, *v)) / 3.0), [0.2, 0.5, 0.8].iter().fold(0.0, |s, u| s + run(&|t| over(*u, t)) / 3.0)];
        Sheet { many, long: long.map(|v| v / SCALE), places, ways }
    }
    /// The same from its other side, so far in from it: as thick as `thick` says.
    pub fn under(&self, thick: impl Fn(f64, f64) -> f64) -> Sheet {
        let across = self.many[0] + 1;
        let places = self.places.iter().zip(&self.ways).enumerate().map(|(k, (p, n))| {
            let (u, v) = ((k % across) as f64 / self.many[0] as f64, (k / across) as f64 / self.many[1] as f64);
            held(sub(*p, mul(*n, thick(u, v) * SCALE)))
        });
        Sheet { many: self.many, long: self.long, places: places.collect(), ways: self.ways.iter().map(|n| mul(*n, -1.0)).collect() }
    }
    /// A square's side, along and down.
    fn step(&self) -> P2 {
        [self.long[0] / self.many[0] as f64, self.long[1] / self.many[1] as f64]
    }
    /// A place and its way out by the triangle it is told to be of: that of square (i, j) on the side of its corner along (`along`), or down.
    fn on(&self, (i, j, along): (usize, usize, bool), q: P2, h: f64) -> Corner {
        let step = self.step();
        let (s, t) = (q[0] / step[0] - i as f64, q[1] / step[1] - j as f64);
        let k = |a: usize, b: usize| (j + b) * (self.many[0] + 1) + i + a;
        let put = |of: &[V3]| {
            let (o, far) = (of[k(0, 0)], of[k(1, 1)]);
            if along {
                let side = of[k(1, 0)];
                add(o, add(mul(sub(side, o), s), mul(sub(far, side), t)))
            } else {
                let side = of[k(0, 1)];
                add(o, add(mul(sub(side, o), t), mul(sub(far, side), s)))
            }
        };
        let n = unit(put(&self.ways));
        Corner { p: held(add(put(&self.places), mul(n, h * SCALE))), n, l: Some(q), lit: None }
    }
    /// The triangle a place is in.
    fn which(&self, q: P2) -> (usize, usize, bool) {
        let step = self.step();
        let (s, t) = (q[0] / step[0], q[1] / step[1]);
        let hold = |v: f64, k: usize| (v.max(0.0) as usize).min(self.many[k] - 1);
        let (i, j) = (hold(s, 0), hold(t, 1));
        (i, j, s - i as f64 >= t - j as f64)
    }
    /// A place of it told by its two shares, in its own two lengths.
    pub fn spot(&self, [u, v]: P2) -> P2 {
        [u * self.long[0], v * self.long[1]]
    }
    /// What fills an outline (in shares).
    pub fn filled(&self, outline: &[P2], what: Laid) -> Mark {
        let outline: Vec<P2> = outline.iter().map(|q| self.spot(*q)).collect();
        Mark { what, pieces: triangles(&outline).iter().map(|t| turned(t.map(|k| outline[k]).to_vec())).collect(), outline, along: NO_LINE }
    }
    /// A line on it (in shares), so wide, wherever it goes: measured on the sheet itself, not by its two lengths.
    pub fn ruled(&self, line: &[P2], wide: f64, what: Laid) -> Mark {
        let line: Vec<P2> = line.iter().map(|q| self.spot(*q)).collect();
        let n = line.len();
        let e = 0.02;
        let sides: Vec<P2> = (0..n)
            .map(|i| {
                let (a, b, q) = (line[i.saturating_sub(1)], line[(i + 1).min(n - 1)], line[i]);
                let held = [q[0].clamp(e, self.long[0] - e), q[1].clamp(e, self.long[1] - e)];
                let at = self.which(held);
                let slope = |d: P2| mul(sub(self.on(at, [held[0] + d[0], held[1] + d[1]], 0.0).p, self.on(at, held, 0.0).p), 1.0 / (e * SCALE));
                let (pa, pb) = (slope([e, 0.0]), slope([0.0, e]));
                let (ee, f, g) = (dot(pa, pa), dot(pa, pb), dot(pb, pb));
                let (ta, tb) = (b[0] - a[0], b[1] - a[1]);
                let s = [-(f * ta + g * tb), ee * ta + f * tb];
                let l = sqrt((ee * s[0] * s[0] + 2.0 * f * s[0] * s[1] + g * s[1] * s[1]).max(1e-12));
                let side = [s[0] / l * wide / 2.0, s[1] / l * wide / 2.0];
                // (Where its squares there are far shorter than beside, as by the nose's rim: no wider than told, all the same.)
                let there = |k: f64| {
                    let r = [(q[0] + k * side[0]).clamp(0.0, self.long[0]), (q[1] + k * side[1]).clamp(0.0, self.long[1])];
                    self.on(self.which(r), r, 0.0).p
                };
                let less = (0.6 * wide * SCALE / length(sub(there(1.0), there(-1.0))).max(1e-9)).min(1.0);
                let less = if less < 0.5 { less / 0.6 } else { 1.0 };
                side.map(|v| v * less)
            })
            .collect();
        let off = |i: usize, k: f64| [line[i][0] + k * sides[i][0], line[i][1] + k * sides[i][1]];
        let mut far = vec![0.0; n];
        (1..n).for_each(|i| far[i] = far[i - 1] + length([line[i][0] - line[i - 1][0], line[i][1] - line[i - 1][1]]));
        let (mut pieces, mut along) = (Vec::new(), Vec::new());
        for i in 0..n - 1 {
            for corners in [[(i, -1.0), (i + 1, -1.0), (i + 1, 1.0)], [(i, -1.0), (i + 1, 1.0), (i, 1.0)]] {
                let mut all = corners.map(|(i, k)| (off(i, k), [far[i], k * wide / 2.0]));
                if area2(&all.map(|c| c.0)) < 0.0 {
                    all.reverse();
                }
                pieces.push(all.map(|c| c.0).to_vec());
                along.push(all.map(|c| c.1));
            }
        }
        Mark { what, pieces, outline: Vec::new(), along: (along, wide) }
    }
    /// A line cut where the net's own lines cross it, each piece with the triangle it lies on.
    fn along_net(&self, a: P2, b: P2) -> Vec<(P2, P2)> {
        let step = self.step();
        let (p, q) = ([a[0] / step[0], a[1] / step[1]], [b[0] / step[0], b[1] / step[1]]);
        let mut cuts = vec![0.0, 1.0];
        for (from, to) in [(p[0], q[0]), (p[1], q[1]), (p[0] - p[1], q[0] - q[1])] {
            let (lo, hi) = (least([from, to]), most([from, to]));
            let mut k = lo.ceil();
            while k <= hi && hi - lo > 1e-9 {
                cuts.push((k - from) / (to - from));
                k += 1.0;
            }
        }
        cuts.retain(|t| (0.0..=1.0).contains(t));
        cuts.sort_by(f64::total_cmp);
        let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        cuts.windows(2).filter(|w| w[1] - w[0] > 1e-7).map(|w| (at(w[0]), at(w[1]))).collect()
    }
    /// A wall under a line of it, from one height off it to another, facing away from `away` (a place of the sheet's).
    fn wall(&self, to: &Mesh, a: P2, b: P2, (lo, hi): (f64, f64), away: P2, col: V3) {
        for (p, q) in self.along_net(a, b) {
            let mid = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
            // (Of the triangle on the side it faces away from, a hair within it.)
            let l = length([away[0] - mid[0], away[1] - mid[1]]).max(1e-9);
            let at = self.which([mid[0] + (away[0] - mid[0]) / l * 1e-4, mid[1] + (away[1] - mid[1]) / l * 1e-4]);
            let on = |r: P2, h: f64| self.on(at, r, h).p;
            let quad = [on(p, lo), on(q, lo), on(q, hi), on(p, hi)];
            let square = unit(cross(sub(quad[1], quad[0]), sub(quad[3], quad[0])));
            let out = sub(on(mid, 0.0), on([mid[0] + (away[0] - mid[0]) / l * 0.01, mid[1] + (away[1] - mid[1]) / l * 0.01], 0.0));
            let n = if dot(square, out) < 0.0 { mul(square, -1.0) } else { square };
            let tall = hi - lo;
            let corners: Vec<Corner> = quad.iter().enumerate().map(|(k, p)| Corner { p: *p, n, l: Some([0.0, if k < 2 { 0.0 } else { tall }]), lit: None }).collect();
            to.poly(&corners, col, mat::STONE, How { facing: Some(n), size: Some([1.0, tall]), edges: Some(WALL) });
        }
    }
    /// All of it: its own colour and material where nothing is laid, the first of the marks that covers a place where one is; its panes into `glass`.
    pub fn put(&self, (to, glass): (&Mesh, &Mesh), (col, stuff): (V3, f64), marks: &[Mark], turned_in: Turned) {
        let step = self.step();
        for j in 0..self.many[1] {
            for i in 0..self.many[0] {
                let at = |a: usize, b: usize| [(i + a) as f64 * step[0], (j + b) as f64 * step[1]];
                for along in [true, false] {
                    let whole = if along { vec![at(0, 0), at(1, 0), at(1, 1)] } else { vec![at(0, 0), at(1, 1), at(0, 1)] };
                    self.put_one((to, glass), (i, j, along), whole, (col, stuff), marks);
                }
            }
        }
        for m in marks {
            let deep = match m.what {
                Laid::Painted(..) | Laid::Hole => continue,
                Laid::Sunk(_, _, deep) => deep,
                Laid::Pane(_, deep) => deep,
            };
            if deep > 0.0 {
                self.walls(to, m, deep);
            }
        }
        let [a, b] = self.long;
        let mid = [a / 2.0, b / 2.0];
        for (deep, p, q) in [(turned_in.top, [0.0, 0.0], [a, 0.0]), (turned_in.foot, [0.0, b], [a, b]), (turned_in.fore, [0.0, 0.0], [0.0, b]), (turned_in.aft, [a, 0.0], [a, b])] {
            if deep > 0.0 {
                self.wall(to, p, q, (-deep, 0.0), mid, mul(col, 0.55));
            }
        }
    }
    /// The walls round what is let into it, facing its middle side; none along the sheet's own edges.
    fn walls(&self, to: &Mesh, m: &Mark, deep: f64) {
        let (o, [a, b]) = (&m.outline, self.long);
        let left = if area2(o) > 0.0 { 1.0 } else { -1.0 };
        for (k, p) in o.iter().enumerate() {
            let q = o[(k + 1) % o.len()];
            let l = length([q[0] - p[0], q[1] - p[1]]);
            let edge = |x: f64, far: f64| x < 1e-6 || x > far - 1e-6;
            if l < 1e-6 || (0..2).any(|n| edge(p[n], [a, b][n]) && edge(q[n], [a, b][n]) && (p[n] - q[n]).abs() < 1e-6) {
                continue;
            }
            let out = [(q[1] - p[1]) / l * left, -(q[0] - p[0]) / l * left];
            let away = [(p[0] + q[0]) / 2.0 + out[0] * 0.1, (p[1] + q[1]) / 2.0 + out[1] * 0.1];
            self.wall(to, *p, q, (-deep, 0.0), away, super::paint::LET_IN);
        }
    }
    fn put_one(&self, (to, glass): (&Mesh, &Mesh), tri: (usize, usize, bool), whole: Vec<P2>, (col, stuff): (V3, f64), marks: &[Mark]) {
        let lay = |mesh: &Mesh, piece: &[P2], h: f64, col: V3, stuff: f64| {
            let corners: Vec<Corner> = piece.iter().map(|q| self.on(tri, *q, h)).collect();
            mesh.poly(&corners, col, stuff, How::default());
        };
        // (One that stands out round over is told how far along it and off its middle a place of it is.)
        let ridge = |m: &Mark, k: usize, piece: &[P2], col: V3| {
            let (of, l) = (&m.pieces[k], m.along.0[k]);
            let corners: Vec<Corner> = piece.iter().map(|q| Corner { l: Some(between(of, l, *q)), ..self.on(tri, *q, 0.0) }).collect();
            to.poly(&corners, col, mat::RIDGE, How { size: Some([FLOWS, m.along.1]), ..How::default() });
        };
        let mut left = vec![turned(whole)];
        for m in marks {
            for (k, c) in m.pieces.iter().enumerate() {
                if left.is_empty() {
                    return;
                }
                let mut rest = Vec::new();
                for piece in left {
                    if apart(&piece, c) {
                        rest.push(piece);
                        continue;
                    }
                    let (inside, outside) = split(piece, c);
                    rest.extend(outside);
                    let Some(inside) = inside else { continue };
                    match m.what {
                        Laid::Painted(col, stuff) if stuff == mat::RIDGE => ridge(m, k, &inside, col),
                        Laid::Painted(col, stuff) => lay(to, &inside, 0.0, col, stuff),
                        Laid::Sunk(col, stuff, deep) => lay(to, &inside, -deep, col, stuff),
                        Laid::Pane(pane, _) => lay(glass, &inside, -pane, super::paint::PANE, mat::GLASS),
                        Laid::Hole => {}
                    }
                }
                left = rest;
            }
        }
        for piece in &left {
            lay(to, piece, 0.0, col, stuff);
        }
    }
}

/// How long a line is told to be: it has no ends.
const FLOWS: f64 = 1000.0;
/// What is told at the three corners of a triangle, at a place of it.
fn between(of: &[P2], told: [P2; 3], q: P2) -> P2 {
    let area = |a: P2, b: P2| (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
    let parts = [area(of[1], of[2]), area(of[2], of[0]), area(of[0], of[1])];
    let all: f64 = parts.iter().sum();
    [0, 1].map(|n| (0..3).map(|k| told[k][n] * parts[k]).sum::<f64>() / all)
}
/// A convex polygon turned anticlockwise.
fn turned(mut p: Vec<P2>) -> Vec<P2> {
    if area2(&p) < 0.0 {
        p.reverse();
    }
    p
}
fn apart(a: &[P2], b: &[P2]) -> bool {
    (0..2).any(|k| {
        let span = |of: &[P2]| (least(of.iter().map(|p| p[k])), most(of.iter().map(|p| p[k])));
        let ((a0, a1), (b0, b1)) = (span(a), span(b));
        a1 <= b0 || b1 <= a0
    })
}
/// A convex polygon cut by another, both anticlockwise: what of it is within, and the convex pieces without.
fn split(piece: Vec<P2>, by: &[P2]) -> (Option<Vec<P2>>, Vec<Vec<P2>>) {
    let real = |p: &[P2]| p.len() >= 3 && area2(p) > 1e-9;
    let (mut inside, mut outside) = (piece.clone(), Vec::new());
    for (k, a) in by.iter().enumerate() {
        let b = by[(k + 1) % by.len()];
        let side = |q: P2| (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
        let out = keep_side(&inside, |q| -side(q));
        inside = keep_side(&inside, side);
        if real(&out) {
            outside.push(out);
        }
        if !real(&inside) {
            // (Nothing of it within: whole, as it was.)
            return (None, vec![piece]);
        }
    }
    (Some(inside), outside)
}
