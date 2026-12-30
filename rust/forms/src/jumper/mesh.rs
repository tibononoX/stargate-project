//! What the puddle jumper's parts are built up with (today's `ships/mesh.ts`): a mesh, polygon by polygon, each corner 16 numbers: its place, its way
//! out, its colour, then where it is in its own frame and how big that is (m, for the shading of walls), its material, its edges, a number of its
//! own. Its materials and their colours. A mesh may be made into another (`inside`: today's room.ts `Inside`, cut to a room and lit by its lamps;
//! `elsewhere`: today's pods.ts `Elsewhere`, moved): several may write into one, so what is written is shared. The level of detail being made is the
//! mesh's own (`level`; today's detail.ts keeps it apart). Its shapes on surfaces are in `laid.rs`. Sums in today's order, to the bit.
use super::{P2, V3};
use base::sums::{length, sqrt};
use std::cell::RefCell;
use std::rc::Rc;

pub mod holes;
pub mod indexed;
pub mod mat;
pub mod rounded;
pub use holes::{with_hole, with_holes};
pub use indexed::indexed;
pub use mat::colour;

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn unit(a: V3) -> V3 {
    let l = length(a);
    mul(a, 1.0 / if l == 0.0 { 1.0 } else { l })
}

/// Floats a corner.
pub const STRIDE: usize = 16;

/// A corner's edges for the program: none here but walls (`WALL`, darker to their foot); its cell marks are kept for its shader.
pub const SPLIT: f64 = 1024.0;
pub const CORNERS: f64 = 4096.0;
pub const WALL: f64 = -1.0;
/// How far in from a plate's edge its paint is rubbed, at most (m).
pub const WORN: f64 = 0.014;
/// How many times further apart the day's light is worked out at each level of detail; what is no bigger than this across is left out, m.
pub(crate) const CELLS: [f64; 4] = [1.0, 2.0, 3.0, 4.0];
const SMALLEST: [f64; 4] = [0.0, 0.02, 0.05, 0.2];
const FAR: P2 = [500.0, 500.0];
/// A level of detail: 0 all of it, for close up; 1, 2, 3 each coarser.
pub type Level = usize;

/// A corner: its place, its normal, where it is in its own frame, how much of the day's light reaches it (all of it if not said).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corner {
    pub p: V3,
    pub n: V3,
    pub l: Option<P2>,
    pub lit: Option<f64>,
}
impl Corner {
    pub fn at(p: V3, n: V3) -> Corner {
        Corner { p, n, l: None, lit: None }
    }
}
/// How a polygon is put: seen from where `facing` points (or its corners' normals); its frame's size; its edges.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct How {
    pub facing: Option<V3>,
    pub size: Option<P2>,
    pub edges: Option<f64>,
}
impl How {
    pub fn facing(n: V3) -> How {
        How { facing: Some(n), ..How::default() }
    }
}
/// The near side of a plane: where `n` . p is at most `d`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Half {
    pub n: V3,
    pub d: f64,
}
/// A lamp near the walls, from one end to the other: how strong, how near it is brightest (m²); one hidden at a groove's foot, or a lit desk, lights
/// only what is over it (`up`); the desks' light is a pale blue (`pale`); `roof`: kept with the lamps overhead.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tube {
    pub a: V3,
    pub b: V3,
    pub power: f64,
    pub soft: f64,
    pub up: bool,
    pub pale: bool,
    pub roof: bool,
}
/// How much of some lamps' light reaches a place facing `n`: the warm, the pale (or kept with the lamps overhead).
pub fn near(tubes: &[Tube], p: V3, n: V3) -> P2 {
    let mut light = [0.0, 0.0];
    for t in tubes {
        if t.up && p[1] < t.a[1] - 0.004 {
            continue;
        }
        let along = sub(t.b, t.a);
        let s = (dot(sub(p, t.a), along) / dot(along, along)).max(0.0).min(1.0);
        let way = sub(add(t.a, mul(along, s)), p);
        let far = dot(way, way);
        let root = sqrt(far);
        let faces = (dot(n, way) / if root == 0.0 { 1.0 } else { root }).max(0.0);
        light[usize::from(t.pale || t.roof)] += (t.power * if t.up { faces } else { 0.3 + 0.7 * faces }) / (far + t.soft);
    }
    [light[0].min(2.4), light[1].min(2.4)]
}

#[derive(Clone)]
enum Stage {
    Inside { within: Vec<Half>, tubes: Rc<Vec<Tube>> },
    Elsewhere { at: Rc<dyn Fn(V3) -> V3>, way: Rc<dyn Fn(V3) -> V3> },
}
/// A mesh being made, at a level of detail: what is written of it, and what each polygon goes through on its way there (the last first).
#[derive(Clone)]
pub struct Mesh {
    out: Rc<RefCell<Vec<f64>>>,
    pub level: Level,
    stages: Vec<Stage>,
    /// Behind what it is folded away: `mat::IN_POD`, `mat::IN_BAY`; 0: nothing.
    folded: f64,
}
impl Mesh {
    pub fn new(level: Level) -> Mesh {
        Mesh { out: Rc::default(), level, stages: Vec::new(), folded: 0.0 }
    }
    /// What is folded away, made on into this (`mat::IN_POD`, `mat::IN_BAY`).
    pub fn folded(&self, behind: f64) -> Mesh {
        Mesh { folded: behind, ..self.clone() }
    }
    /// What is in a room, made on into this: only as much of each polygon as is inside, each corner with how much of the light of the lamps near by
    /// reaches it (today's room.ts `Inside`).
    pub fn inside(&self, within: Vec<Half>, tubes: Vec<Tube>) -> Mesh {
        let mut to = self.clone();
        to.stages.push(Stage::Inside { within, tubes: Rc::new(tubes) });
        to
    }
    /// A mesh made somewhere else in this: each place and each way of it as `at` and `way` put them (today's pods.ts `Elsewhere`).
    pub fn elsewhere(&self, at: impl Fn(V3) -> V3 + 'static, way: impl Fn(V3) -> V3 + 'static) -> Mesh {
        let mut to = self.clone();
        to.stages.push(Stage::Elsewhere { at: Rc::new(at), way: Rc::new(way) });
        to
    }
    /// Whether its corners pick up light of their own where they are (a room's): then `shaded` keeps every cell.
    pub fn own_light(&self) -> bool {
        matches!(self.stages.last(), Some(Stage::Inside { .. }))
    }
    /// A room's lamps (none: not one).
    pub fn tubes(&self) -> Vec<Tube> {
        match self.stages.last() {
            Some(Stage::Inside { tubes, .. }) => tubes.to_vec(),
            _ => Vec::new(),
        }
    }
    /// How much of its room's lamps' light reaches a place.
    pub fn near(&self, p: V3, n: V3) -> P2 {
        near(&self.tubes(), p, n)
    }
    /// What is written so far: how many numbers, the numbers, the same as the card takes them.
    pub fn len(&self) -> usize {
        self.out.borrow().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn out(&self) -> Vec<f64> {
        self.out.borrow().clone()
    }
    pub fn data(&self) -> Vec<f32> {
        self.out.borrow().iter().map(|v| *v as f32).collect()
    }
    pub(crate) fn tiny(&self, size: f64) -> bool {
        size < SMALLEST[self.level]
    }

    /// A convex polygon, wound to be seen from where `how.facing` points (or its corners' normals).
    pub fn poly(&self, c: &[Corner], col: V3, mat: f64, how: How) {
        self.through(self.stages.len(), c, col, mat, how);
    }
    fn through(&self, depth: usize, c: &[Corner], col: V3, mat: f64, how: How) {
        let Some(stage) = depth.checked_sub(1).map(|d| &self.stages[d]) else { return self.put(c, col, mat, how) };
        let facing = how.facing.unwrap_or_else(|| c.iter().fold([0.0; 3], |s, q| add(s, q.n)));
        let how = How { facing: Some(facing), ..how };
        match stage {
            Stage::Elsewhere { at, way } => {
                let moved: Vec<Corner> = c.iter().map(|q| Corner { p: at(q.p), n: way(q.n), ..*q }).collect();
                self.through(depth - 1, &moved, col, mat, How { facing: Some(way(facing)), ..how });
            }
            Stage::Inside { within, tubes } => {
                let Some(mut piece) = cut_to(c, within) else { return };
                if mat == mat::CABIN || mat == mat::SEAT || mat == mat::FLOOR {
                    for q in &mut piece {
                        q.l = Some(near(tubes, q.p, q.n));
                    }
                }
                self.through(depth - 1, &piece, col, mat, how);
            }
        }
    }
    fn put(&self, c: &[Corner], col: V3, mat: f64, how: How) {
        if c.len() < 3 {
            return;
        }
        let mut g = [0.0; 3];
        for i in 0..c.len() {
            let (a, b) = (c[i].p, c[(i + 1) % c.len()].p);
            g[0] += (a[1] - b[1]) * (a[2] + b[2]);
            g[1] += (a[2] - b[2]) * (a[0] + b[0]);
            g[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        if length(g) < 1e-12 {
            return;
        }
        let want = how.facing.unwrap_or_else(|| c.iter().fold([0.0; 3], |s, q| add(s, q.n)));
        let mut cc = c.to_vec();
        if dot(g, want) < 0.0 {
            cc.reverse();
        }
        let mat = if mat::WEATHERED.contains(&mat) { mat + self.folded } else { mat };
        let [su, sv] = how.size.unwrap_or([1000.0, 1000.0]);
        let mut out = self.out.borrow_mut();
        for k in 1..cc.len() - 1 {
            for q in [cc[0], cc[k], cc[k + 1]] {
                let l = q.l.unwrap_or(FAR);
                let col = q.lit.map_or(col, |lit| mul(col, lit));
                out.extend(q.p);
                out.extend(q.n);
                out.extend(col);
                out.extend([l[0], l[1], su, sv, mat, how.edges.unwrap_or(0.0), 0.0]);
            }
        }
    }
    /// A flat one, facing `n`.
    pub fn flat(&self, points: &[V3], n: V3, col: V3, mat: f64) {
        let corners: Vec<Corner> = points.iter().map(|p| Corner::at(*p, n)).collect();
        self.poly(&corners, col, mat, How::facing(n));
    }
}

/// As much of a polygon as is on the near side of each plane; none: nothing left of it.
fn cut_to(c: &[Corner], within: &[Half]) -> Option<Vec<Corner>> {
    let mut piece = c.to_vec();
    for Half { n, d } in within {
        let off: Vec<f64> = piece.iter().map(|q| d - dot(*n, q.p)).collect();
        if off.iter().all(|v| *v >= 0.0) {
            continue;
        }
        let mut next = Vec::new();
        for (i, q) in piece.iter().enumerate() {
            let j = (i + 1) % piece.len();
            let (e, f, r) = (off[i], off[j], piece[j]);
            if e >= 0.0 {
                next.push(*q);
            }
            if (e < 0.0) == (f < 0.0) {
                continue;
            }
            let t = e / (e - f);
            let mix = |x: V3, y: V3| add(mul(x, 1.0 - t), mul(y, t));
            let l = match (q.l, r.l) {
                (Some(a), Some(b)) => Some([a[0] * (1.0 - t) + b[0] * t, a[1] * (1.0 - t) + b[1] * t]),
                _ => q.l,
            };
            let lit = match (q.lit, r.lit) {
                (Some(a), Some(b)) => Some(a * (1.0 - t) + b * t),
                _ => q.lit,
            };
            next.push(Corner { p: mix(q.p, r.p), n: unit(mix(q.n, r.n)), l, lit });
        }
        piece = next;
        if piece.len() < 3 {
            return None;
        }
    }
    Some(piece)
}
