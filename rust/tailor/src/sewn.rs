//! A garment's pieces filled and sewn: where two sides are sewn they have the same places.
use std::collections::HashMap;

use crate::flat::{Flat, Side, evenly, long};
use crate::v::{P, Q, add, add_k, scale};

/// How a cloth behaves: kg a square metre; how hard it is to bend, N m; how much it gives, m a newton (a rib gives).
#[derive(Clone, Copy)]
pub struct Cloth {
    pub weight: f32,
    pub bend: f32,
    pub give: f32,
}
pub type Lay<'a> = Box<dyn Fn(Q) -> P + Sync + Send + 'a>;
/// A piece as it is cut: seen from outside, its sides going round to the left.
pub struct Piece<'a> {
    pub name: &'static str,
    pub sides: Vec<Side>,
    pub cloth: Cloth,
    /// Where each place of it is laid round him before it is sewn.
    pub lay: Lay<'a>,
    /// Its sides gathered into a shorter one.
    pub gathered: &'static [&'static str],
    /// Whether it stays where it is laid (a waist under its belt).
    pub pinned: bool,
}
pub struct Pattern<'a> {
    pub pieces: Vec<Piece<'a>>,
    /// Which side of which piece is sewn to which.
    pub seams: Vec<[(&'static str, &'static str); 2]>,
}
impl Pattern<'_> {
    pub fn piece(&self, name: &str) -> usize {
        self.pieces.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no piece {name}"))
    }
    fn side(&self, (piece, side): (&str, &str)) -> (usize, usize) {
        let p = self.piece(piece);
        (p, self.pieces[p].sides.iter().position(|s| s.name == side).unwrap_or_else(|| panic!("{piece} has no side {side}")))
    }
}
/// A piece in its garment: filled, the garment's number of each of its places.
pub struct Panel {
    pub name: &'static str,
    pub flat: Flat,
    pub of: Vec<u32>,
    pub cloth: Cloth,
    /// Of each of its sides, whether it is gathered.
    pub gathered: Vec<bool>,
    pub pinned: bool,
}
impl Panel {
    pub fn again(&self) -> Panel {
        let flat = Flat { at: self.flat.at.clone(), sides: self.flat.sides.clone(), triangles: self.flat.triangles.clone() };
        Panel { flat, of: self.of.clone(), gathered: self.gathered.clone(), ..*self }
    }
}
pub struct Sewn {
    pub at: Vec<P>,
    pub panels: Vec<Panel>,
}
impl Sewn {
    /// Filled with places so far apart, where `was` has them (the same garment, coarser), or as they are laid; `held`: what places a piece must have.
    pub fn of(pattern: &Pattern, each: f32, was: Option<&Sewn>, held: &dyn Fn(&str) -> Vec<Q>) -> Sewn {
        let mut many: Vec<Vec<usize>> = pattern.pieces.iter().map(|p| p.sides.iter().map(|s| ((long(&s.line) / each).round() as usize).max(2) + 1).collect()).collect();
        let seams: Vec<[(usize, usize); 2]> = pattern.seams.iter().map(|s| s.map(|e| pattern.side(e))).collect();
        for [a, b] in &seams {
            let n = many[a.0][a.1].max(many[b.0][b.1]);
            (many[a.0][a.1], many[b.0][b.1]) = (n, n);
        }
        let flats: Vec<Flat> = std::thread::scope(|s| {
            let all: Vec<_> = pattern.pieces.iter().zip(&many).map(|(p, many)| s.spawn(move || p.sides.iter().zip(many).map(|(s, n)| evenly(&s.line, *n)).collect::<Vec<_>>())).collect();
            let sides: Vec<_> = all.into_iter().map(|h| h.join().expect("a side")).collect();
            let held: Vec<Vec<Q>> = pattern.pieces.iter().map(|p| held(p.name)).collect();
            let all: Vec<_> = sides.into_iter().zip(held).map(|(sides, held)| s.spawn(move || Flat::of(&sides, each, &held))).collect();
            all.into_iter().map(|h| h.join().expect("a piece")).collect()
        });
        let first: Vec<usize> = flats.iter().scan(0, |n, f| Some(std::mem::replace(n, *n + f.at.len()))).collect();
        let all: usize = flats.iter().map(|f| f.at.len()).sum();
        let mut one: Vec<usize> = (0..all).collect();
        fn root(one: &mut [usize], mut i: usize) -> usize {
            while one[i] != i {
                one[i] = one[one[i]];
                i = one[i];
            }
            i
        }
        for [a, b] in &seams {
            let (la, lb) = (&flats[a.0].sides[a.1], &flats[b.0].sides[b.1]);
            for (i, j) in la.iter().zip(lb.iter().rev()) {
                let (i, j) = (root(&mut one, first[a.0] + *i as usize), root(&mut one, first[b.0] + *j as usize));
                one[i.max(j)] = i.min(j);
            }
        }
        let mut number = HashMap::new();
        let mut sums: Vec<(P, f32)> = Vec::new();
        let mut panels = Vec::new();
        for ((k, f), p) in flats.into_iter().enumerate().zip(&pattern.pieces) {
            let from = was.map(|w| Sampled::of(&w.panels[k].flat));
            let of: Vec<u32> = (0..f.at.len())
                .map(|i| {
                    let r = root(&mut one, first[k] + i);
                    let to = *number.entry(r).or_insert_with(|| {
                        sums.push(([0.0; 3], 0.0));
                        sums.len() - 1
                    });
                    let at = match (&from, was) {
                        (Some(from), Some(w)) if !p.pinned => from.at(f.at[i], &|j| w.at[w.panels[k].of[j as usize] as usize]),
                        _ => (p.lay)(f.at[i]),
                    };
                    sums[to] = (add(sums[to].0, at), sums[to].1 + 1.0);
                    to as u32
                })
                .collect();
            let gathered = p.sides.iter().map(|s| p.gathered.contains(&s.name)).collect();
            panels.push(Panel { name: p.name, flat: f, of, cloth: p.cloth, gathered, pinned: p.pinned });
        }
        Sewn { at: sums.into_iter().map(|(p, n)| scale(p, 1.0 / n)).collect(), panels }
    }
    pub fn panel(&self, name: &str) -> &Panel {
        self.panels.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no piece {name}"))
    }
}

/// A filled piece, any place of it found by where it is on the cloth.
pub struct Sampled<'a> {
    flat: &'a Flat,
    lo: Q,
    each: f32,
    wide: usize,
    cells: Vec<Vec<u32>>,
}
impl<'a> Sampled<'a> {
    pub fn of(flat: &'a Flat) -> Sampled<'a> {
        let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
        for p in &flat.at {
            for k in 0..2 {
                (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k]));
            }
        }
        let each = ((hi[0] - lo[0]) * (hi[1] - lo[1]) / flat.triangles.len().max(1) as f32).sqrt().max(1e-4) * 1.5;
        let wide = ((hi[0] - lo[0]) / each) as usize + 1;
        let mut cells = vec![Vec::new(); wide * (((hi[1] - lo[1]) / each) as usize + 1)];
        for (i, t) in flat.triangles.iter().enumerate() {
            let p = t.map(|i| flat.at[i as usize]);
            let c = |k: usize, f: fn(f32, f32) -> f32| ((f(f(p[0][k], p[1][k]), p[2][k]) - lo[k]) / each) as usize;
            for y in c(1, f32::min)..=c(1, f32::max) {
                for x in c(0, f32::min)..=c(0, f32::max) {
                    cells[y * wide + x].push(i as u32);
                }
            }
        }
        Sampled { flat, lo, each, wide, cells }
    }
    /// The triangle a place is in, or the nearest one round it, and how much of each of its corners.
    pub fn find(&self, p: Q) -> Option<([u32; 3], [f32; 3])> {
        let cell = |k: usize| ((p[k] - self.lo[k]) / self.each).max(0.0) as usize;
        let rows = self.cells.len() / self.wide;
        let (x, y) = (cell(0).min(self.wide - 1), cell(1).min(rows - 1));
        let mut best: Option<(f32, [u32; 3], [f32; 3])> = None;
        for round in 0..6usize {
            for cy in y.saturating_sub(round)..(y + round + 1).min(rows) {
                for cx in x.saturating_sub(round)..(x + round + 1).min(self.wide) {
                    if cy.abs_diff(y).max(cx.abs_diff(x)) != round {
                        continue;
                    }
                    for i in &self.cells[cy * self.wide + cx] {
                        let t = self.flat.triangles[*i as usize];
                        let by = shares(t.map(|i| self.flat.at[i as usize]), p);
                        let out = -by[0].min(by[1]).min(by[2]);
                        if best.as_ref().is_none_or(|b| out < b.0) {
                            best = Some((out, t, by));
                        }
                    }
                }
            }
            if best.as_ref().is_some_and(|b| b.0 <= 1e-4 || round > 0) {
                break;
            }
        }
        best.map(|(_, t, by)| {
            let by = by.map(|v| v.max(0.0));
            let all: f32 = by.iter().sum();
            (t, by.map(|v| v / all))
        })
    }
    pub fn at(&self, p: Q, of: &dyn Fn(u32) -> P) -> P {
        self.find(p).map_or([0.0; 3], |(t, by)| (0..3).fold([0.0; 3], |s, k| add_k(s, of(t[k]), by[k])))
    }
}
/// How much of each corner of a flat triangle a place has.
pub fn shares([a, b, c]: [Q; 3], p: Q) -> [f32; 3] {
    let twice = |a: Q, b: Q, c: Q| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let all = twice(a, b, c);
    if all.abs() < 1e-14 {
        return [1.0, 0.0, 0.0];
    }
    let (u, v) = (twice(b, c, p) / all, twice(c, a, p) / all);
    [u, v, 1.0 - u - v]
}
