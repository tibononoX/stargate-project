//! The puddle jumper's inside, what its cockpit and its aft cabin share (today's `ships/room.ts`): one bay after another, each a post, every other
//! one with a strut; aft of it a lamp behind a sheet full of holes under a shell of the vault, then a groove up the vault, lit from its foot, over a
//! dark recess; overhead a tray at each shell. Heights over its floor, m. What is in a room is made by `Mesh::inside` (today's `Inside`: mesh.rs).
//! Its bays and its ceiling are in `room/bays.rs`. Sums in today's order, to the bit.
mod bays;

use super::laid::every;
use super::mesh::{Corner, How, Mesh, add, colour, mat, mul, unit, with_hole};
pub use super::mesh::{Half, Tube, near};
use super::relief::{Surface, area2, inset, most};
use super::sheet::sheet;
use super::{P2, V3};
use base::sums::length;
pub use bays::{bay, ceiling};
use std::rc::Rc;

/// Its wall (out from its middle, up); its vault, a shell's inner side, up to where the trays hang.
pub const WALL: [P2; 2] = [[1.075, 0.0], [1.075, 1.55]];
pub const VAULT: [P2; 9] = [[1.0, 1.56], [0.996, 1.632], [0.974, 1.703], [0.939, 1.78], [0.89, 1.861], [0.833, 1.931], [0.776, 1.977], [0.707, 2.022], [0.65, 2.041]];
/// How far behind its shells its grooves are; the same line so far out (today's `GROOVE`).
const DEEP: f64 = 0.062;
pub fn groove() -> [P2; 9] {
    std::array::from_fn(|i| {
        let (p, a, b) = (VAULT[i], VAULT[i.saturating_sub(1)], VAULT[(i + 1).min(VAULT.len() - 1)]);
        let l = length([b[0] - a[0], b[1] - a[1]]);
        [p[0] + (DEEP * (b[1] - a[1])) / l, p[1] - (DEEP * (b[0] - a[0])) / l]
    })
}
/// How wide along it a post is.
pub(crate) const WIDE: f64 = 0.048;
/// The recess's foot and head, how deep it is.
pub struct Recess {
    pub low: f64,
    pub high: f64,
    pub deep: f64,
}
pub const RECESS: Recess = Recess { low: 1.55, high: 1.625, deep: 0.04 };
/// Its trays: how high, half as wide, and the black over them (today's `TRAY`).
pub struct Tray {
    pub high: f64,
    pub half: f64,
    pub over: f64,
}
pub fn tray() -> Tray {
    Tray { high: 1.99, half: 0.575, over: groove()[8][1] }
}
/// Where a bay's wall is open at its foot: from where to where along the ship, up to how high in the hull.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Open {
    pub z: [f64; 2],
    pub up: f64,
}
/// A bay along it: its post's fore face (with a strut, if so, its two steps' feet so high), how far aft of that its shell (and its lamp) goes, how
/// far aft its groove; or, where the window or the bulkhead cuts it short, its groove alone and its wall, that so far fore; where its wall is open.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bay {
    pub post: f64,
    pub shell: f64,
    pub to: f64,
    pub strut: Option<P2>,
    pub wall: Option<f64>,
    pub open: Option<Open>,
}

pub(crate) fn inner() -> V3 {
    colour(mat::CABIN)
}
pub(crate) const STEEL: V3 = [0.36, 0.365, 0.345];
pub(crate) const BLACK: V3 = [0.03, 0.03, 0.03];
/// The lamps behind their sheets.
pub const WARM: V3 = [1.0, 0.84, 0.62];

/// One side of it (1 port, -1 starboard): `floor`: how high its floor is; `wider`: how much wider it gets along the way.
#[derive(Clone)]
pub struct Side {
    pub side: f64,
    pub floor: f64,
    pub wider: Rc<dyn Fn(f64) -> f64>,
}
impl Side {
    pub fn new(side: f64, floor: f64, wider: impl Fn(f64) -> f64 + 'static) -> Side {
        Side { side, floor, wider: Rc::new(wider) }
    }
    /// Where what is so far out and so high is, so far along.
    pub(crate) fn at(&self, [x, h]: P2, z: f64) -> V3 {
        [self.side * (x + (self.wider)(z)), self.floor + h, z]
    }
}
/// How far out a line is so high up.
pub fn out_at(line: &[P2], h: f64) -> f64 {
    for l in line.windows(2) {
        let (a, b) = (l[0], l[1]);
        if h <= b[1] {
            let tall = b[1] - a[1];
            return a[0] + ((b[0] - a[0]) * most([0.0, h - a[1]])) / if tall == 0.0 { 1.0 } else { tall };
        }
    }
    line[line.len() - 1][0]
}
/// How a line is drawn out: smooth if it is a curve; in pieces no longer than `every` for its lamps' light; its left as one goes up it towards the
/// middle, or the other way (`back`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    pub smooth: bool,
    pub every: f64,
    pub back: bool,
}
impl Default for Run {
    fn default() -> Run {
        Run { smooth: false, every: 0.14, back: false }
    }
}
/// A line drawn out along it, from one place to another.
#[allow(clippy::too_many_arguments)]
pub fn run(mesh: &Mesh, s: &Side, line: &[P2], z0: f64, z1: f64, col: V3, mat: f64, how: Run) {
    let ways: Vec<V3> = line.windows(2).map(|l| mul(unit([-s.side * (l[1][1] - l[0][1]), l[1][0] - l[0][0], 0.0]), if how.back { -1.0 } else { 1.0 })).collect();
    let corner = |i: usize| how.smooth.then(|| unit(add(ways[i.saturating_sub(1)], ways[i.min(ways.len() - 1)])));
    let nz = most([1.0, ((z1 - z0) / how.every - 1e-6).ceil()]);
    for i in 0..line.len().saturating_sub(1) {
        let (a, b) = (line[i], line[i + 1]);
        let nh = most([1.0, (length([b[0] - a[0], b[1] - a[1]]) / how.every - 1e-6).ceil()]);
        let (na, nb) = (corner(i).unwrap_or(ways[i]), corner(i + 1).unwrap_or(ways[i]));
        let on = |h: usize, z: usize| {
            let t = h as f64 / nh;
            Corner::at(s.at([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], z0 + ((z1 - z0) * z as f64) / nz), unit(add(mul(na, 1.0 - t), mul(nb, t))))
        };
        for h in 0..nh as usize {
            for z in 0..nz as usize {
                mesh.poly(&[on(h, z), on(h + 1, z), on(h + 1, z + 1), on(h, z + 1)], col, mat, How::facing(ways[i]));
            }
        }
    }
}
/// A flat shape across it (out, up), facing fore (`way` 1) or aft (-1).
pub fn slice(mesh: &Mesh, s: &Side, shape: &[P2], z: f64, way: f64, col: V3, mat: f64) {
    mesh.laid(&Surface::new(|x, h, _| s.at([x, h], z), |_, _| [0.0, 0.0, 1.0], Vec::new()), shape, 0.0, col, mat, way < 0.0, None);
}
/// Its wall as a surface: along it (z), up from its floor (m), into it.
pub fn wall_of(s: &Side) -> Surface<'static> {
    let (side, floor, wider) = (s.side, s.floor, s.wider.clone());
    Surface::new(
        move |z, h, o| [side * (out_at(&WALL, h) + wider(z) - o), floor + h, z],
        move |_, h| unit([-side, (out_at(&WALL, h + 0.01) - out_at(&WALL, h - 0.01)) / 0.02, 0.0]),
        WALL.iter().map(|p| p[1]).collect(),
    )
}

/// The tubes one bay lights itself with: its lamp, the light hidden at its groove's foot.
pub fn tubes_of(s: &Side, b: &Bay) -> Vec<Tube> {
    let Bay { post, shell, to, .. } = *b;
    let mut out = Vec::new();
    if b.wall.is_none() {
        out.push(Tube { a: s.at([0.985, 1.528], post - WIDE), b: s.at([0.985, 1.528], post - shell), power: 0.062, soft: 0.04, ..Tube::default() });
    }
    let (a, b) = (s.at([0.985, 1.64], post - shell - 0.03), s.at([0.985, 1.64], post - shell - 0.36 * (post - shell - to)));
    out.push(Tube { a, b, power: 0.034, soft: 0.022, up: true, ..Tube::default() });
    out
}

/// A small lamp hung overhead, its glass at a place, its box up to so high over that (m): it throws a beam straight down.
pub fn hung(mesh: &Mesh, [x, y, z]: V3, tall: f64) {
    let r = 0.03;
    mesh.block([x - 0.045, y, z - 0.045], [x + 0.045, y + tall, z + 0.045], mul(inner(), 0.5), mat::CABIN);
    let under = Surface::new(|a, b, o| [a, y - o, b], |_, _| [0.0, -1.0, 0.0], Vec::new());
    mesh.laid(&under, &[[x - r, z - r], [x + r, z - r], [x + r, z + r], [x - r, z + r]], 0.001, [1.0, 0.96, 0.88], mat::LAMP, false, None);
}

/// What outlines a plate on a surface: a line of shade on what it lies on, all round it, and its own edge catching the light; only along the edges
/// `keep` says.
pub fn outlined(mesh: &Mesh, surf: &Surface, shape: &[P2], lo: f64, hi: f64, keep: &dyn Fn(usize) -> bool) {
    let (out, edge) = (inset(shape, -0.007), inset(shape, 0.0035));
    for (i, &a) in shape.iter().enumerate().filter(|(i, _)| keep(*i)) {
        let j = (i + 1) % shape.len();
        mesh.laid(surf, &[a, shape[j], out[j], out[i]], lo + 0.0008, mul(inner(), 0.22), mat::CABIN, false, None);
        mesh.laid(surf, &[a, shape[j], edge[j], edge[i]], hi + 0.0006, mul(inner(), 1.55), mat::CABIN, false, None);
    }
}
/// A shape sunk in a surface so deep: its floor, the shade along its sides dying out on that, its sides, the surface's own edge round it catching
/// the light. (The surface cut out round it is the caller's.)
pub fn sunken(mesh: &Mesh, surf: &Surface, shape: &[P2], deep: f64, col: V3) {
    mesh.shaded(surf, shape, -deep, col, mat::CABIN, &|_, _| 1.0, 0.14);
    mesh.wall(surf, shape, [-deep, 0.0], mul(col, 0.7), mat::CABIN, true, &every);
    let (within, rim) = (inset(shape, 0.024), inset(shape, -0.0035));
    let on = |[x, y]: P2, lit: f64| Corner { p: surf.at(x, y, 0.0008 - deep), n: surf.out(x, y), l: None, lit: Some(lit) };
    for (i, &a) in shape.iter().enumerate() {
        let j = (i + 1) % shape.len();
        let b = shape[j];
        mesh.poly(&[on(a, 0.3), on(b, 0.3), on(within[j], 1.0), on(within[i], 1.0)], col, mat::CABIN, How::facing(surf.out(a[0], a[1])));
        mesh.laid(surf, &[a, b, rim[j], rim[i]], 0.0006, mul(inner(), 1.55), mat::CABIN, false, None);
    }
}
/// Sides sloping up from an outline on a surface to another off it, facing away from what they hold.
pub fn sloped(mesh: &Mesh, surf: &Surface, foot: &[P2], head: &[P2], lo: f64, hi: f64, col: V3) {
    for (i, &a) in foot.iter().enumerate() {
        let j = (i + 1) % foot.len();
        mesh.rise(surf, [a, foot[j]], [head[i], head[j]], (lo, hi), area2(foot) > 0.0, col, mat::CABIN);
    }
}
/// A lit panel on a surface: its frame's front, `o` off it, flat, thin about its opening; its sides down to the surface, sloping out from it by so
/// much; its opening a little deep, in it the cut sheet, that's tile about `at`, its light behind it.
#[allow(clippy::too_many_arguments)]
pub fn panel(mesh: &Mesh, surf: &Surface, frame: &[P2], opening: &[P2], o: f64, skirt: f64, light: V3, at: P2) {
    sloped(mesh, surf, &inset(frame, -skirt), frame, 0.0, o, mul(inner(), 1.15));
    mesh.laid(surf, &with_hole(frame, opening), o, mul(inner(), 0.95), mat::CABIN, false, None);
    mesh.wall(surf, opening, [o - 0.012, o], mul(inner(), 0.45), mat::CABIN, true, &every);
    sheet(mesh, surf, opening, at, o - 0.012, light);
}
