//! The puddle jumper's weapon bays (today's `ships/weapons.ts`): in each a panel cut out of the fore plate, the part of the face on it that lies aft
//! of its front edge going with it; behind it seven drones, each held to its inner face by a bracket; an arm of three broad stages along the bay's
//! floor that carries it straight out. The bay and the arm are in `weapons/bay.rs`. Made shut, in the hull's own frame, its port side; the
//! starboard one the same the other way round. How they go on their way is `sim::ship::way_on` in `SECONDS` and `EASE` (today's `weaponsOn`).
//! Sums in today's order, to the bit.
pub mod bay;

use super::laid::{Worn, every};
use super::mesh::{Corner, How, Level, Mesh, add, colour, mat, mul, sub, unit};
use super::pods::mirrored;
use super::relief::{Surface, least, most};
use super::shape::{Round, SHAPE, Shape, section};
use super::side::{STAND, flank_of, side_surface, standing, tilted};
use super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::length;
pub use bay::{Open, weapon_bay};
use std::f64::consts::PI;

/// How thick the panel is (as a pod's): shut, it stands just off the base.
pub(crate) const THICK: f64 = 0.13;

/// The fore plate's aft edge (along the hull from the roof's rear end, round it from the floor's middle: m), which the panel's aft edge runs down.
pub fn plate_aft(r: f64) -> f64 {
    5.2 + ((2.46 - r) * 0.02) / 1.16
}
/// The panel's front edge, straight: how far along it is so far round.
pub fn seam_at(r: f64) -> f64 {
    6.34 - ((r - 1.65) * (6.34 - 5.947)) / (2.43 - 1.65)
}
/// Its top, level with the pod's panel's fore corner, and its foot, just over the hull's own; its outline (along, round: today's `WEAPON_PANEL`).
pub const PANEL_TOP: f64 = 2.42;
pub const PANEL_FOOT: f64 = 1.65;
pub fn weapon_panel() -> [P2; 4] {
    [[plate_aft(PANEL_TOP), PANEL_TOP], [seam_at(PANEL_TOP), PANEL_TOP], [seam_at(PANEL_FOOT), PANEL_FOOT], [plate_aft(PANEL_FOOT), PANEL_FOOT]]
}

/// The bay: from so far round to so far, where the hull's section has corners already, a ledge in from the panel's aft and front edges; its back,
/// how far out from the hull's middle (today's `OPENING`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opening {
    pub low: f64,
    pub high: f64,
    pub back: f64,
    pub aft: f64,
    pub fore: f64,
}
/// The corners round the hull's own section every 4 cm (today's `HALF`).
fn half() -> Vec<Round> {
    section(&SHAPE, 0.04, &[], &[])
}
fn opening_on(half: &[Round]) -> Opening {
    let nearest = |r: f64| half.iter().map(|c| c.s).reduce(|m, s| if (s - r).abs() < (m - r).abs() { s } else { m }).unwrap_or(r);
    Opening { low: nearest(1.75), high: nearest(2.39), back: 1.12, aft: 0.04, fore: 0.045 }
}
/// The bay's opening, worked out from the hull's section: ask it once, where it is used often.
pub fn opening() -> Opening {
    opening_on(&half())
}
impl Opening {
    /// Between two corners round the base: where the bay is open there, along the hull at each of them, from its aft edge to its fore one.
    pub fn open_at(&self, lo: f64, hi: f64) -> Option<Open> {
        if lo < self.low - 1e-3 || hi > self.high + 1e-3 {
            return None;
        }
        let (aft, fore) = (|r: f64| plate_aft(r) + self.aft, |r: f64| seam_at(r) - self.fore);
        Some(Open { aft: [aft(lo), aft(hi)], fore: [fore(lo), fore(hi)] })
    }
}
/// The same, the opening worked out for this once (today's `weaponOpenAt`).
pub fn weapon_open_at(lo: f64, hi: f64) -> Option<Open> {
    opening().open_at(lo, hi)
}

/// Where its drones are held, behind the panel (across, up, along the hull: m, its port side).
pub struct Rack {
    pub back: f64,
    pub low: f64,
    pub high: f64,
    pub aft: f64,
    pub fore: f64,
}
pub const RACK: Rack = Rack { back: 1.135, low: 0.303, high: 0.768, aft: 0.712, fore: 1.355 };
/// Its drones, along the panel's curve: how far round the side each one's middle is and how far in from the panel's inner face; how long each
/// is, how thick at its thickest, its outline from its tail to its nose (how far along, how thick, of those); how many faces round.
pub const DRONES_AT: [P2; 7] = [[1.9, 0.085], [2.04, 0.085], [2.18, 0.085], [2.32, 0.085], [1.97, 0.2], [2.11, 0.2], [2.25, 0.2]];
pub const DRONE_LONG: f64 = 0.6;
pub const DRONE_R: f64 = 0.045;
pub const DRONE_SHAPE: [P2; 7] = [[0.0, 0.0], [0.18, 0.62], [0.42, 0.95], [0.62, 1.0], [0.8, 0.9], [0.93, 0.6], [1.0, 0.0]];
pub const DRONE_SIDES: usize = 8;
/// Their brackets: a flat bar from each drone's middle to the panel's inner face, so wide along the ship, so thick.
pub const BRACKET: [f64; 2] = [0.05, 0.012];
pub(crate) fn steel() -> V3 {
    mul(colour(mat::HULL), 0.72)
}
const GOLD: V3 = [0.74, 0.58, 0.22];
/// How far out the panel and what it carries come, m, with so much to spare (`weapons_out`); how long they take, eased as the pods (today's
/// `WEAPONS`).
const SPARE: f64 = 0.05;
pub const SECONDS: f64 = 1.0;
pub const EASE: f64 = 0.5;
pub fn weapons_out() -> f64 {
    let half = half();
    let flank = flank_of(&SHAPE, &half);
    clear_of(&side_surface(&SHAPE, &flank, 1.0), &flank) + SPARE
}

/// Where a drone's middle is, across and up, and the way out of the panel there (across, up).
pub fn drone_at(surf: &Surface, [round, inward]: P2) -> (P2, P2) {
    let (p, n) = (surf.at(0.0, round, -THICK - inward), surf.out(0.0, round));
    ([p[0], p[1]], [n[0], n[1]])
}
/// How far out its drones must come for the whole of each, round it, to be out of the hull's side at its height.
fn clear_of(surf: &Surface, flank: &[Round]) -> f64 {
    let hull_at = |y: f64| {
        for w in flank.windows(2) {
            let (a, b) = (w[0].p, w[1].p);
            if (a[1] - y) * (b[1] - y) <= 0.0 && a[1] != b[1] {
                return a[0] + ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]);
            }
        }
        0.0
    };
    most(
        DRONES_AT
            .iter()
            .flat_map(|&place| {
                let ([x, y], _) = drone_at(surf, place);
                (0..16).map(move |k| (k, x, y))
            })
            .map(|(k, x, y)| hull_at(y + DRONE_R * sin((f64::from(k) * PI) / 8.0)) - x - DRONE_R * cos((f64::from(k) * PI) / 8.0)),
    )
}

/// Its moving parts: the panel, its drones and the arm's last stage, which go all the way; the arm's middle stage, which goes half as far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponKind {
    Outer,
    Middle,
}
pub const WEAPON_PARTS: [WeaponKind; 2] = [WeaponKind::Outer, WeaponKind::Middle];
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponPart {
    pub part: WeaponKind,
    pub side: f64,
    pub data: Vec<f32>,
}
/// How far one of those parts has come, so much of the way out (0 in, 1 out), straight out of its side, where all the way is `reach`
/// (`weapons_out()`).
pub fn weapon_moved(reach: f64, part: WeaponKind, side: f64, out: f64) -> V3 {
    [side * reach * most([0.0, least([1.0, out])]) * if part == WeaponKind::Outer { 1.0 } else { 0.5 }, 0.0, 0.0]
}
/// The same, the way worked out for this once (today's `weaponAt`).
pub fn weapon_at(part: WeaponKind, side: f64, out: f64) -> V3 {
    weapon_moved(weapons_out(), part, side, out)
}

/// The panel, shut: its skin, its edge rubbed, its walls, its inner side; on it the part of the face that lies aft of its front edge.
fn panel(mesh: &Mesh, surf: &Surface, face: &[P2]) {
    let (hull, outline) = (colour(mat::HULL), weapon_panel());
    mesh.laid(surf, &outline, 0.0, hull, mat::HULL, false, None);
    mesh.worn(surf, &outline, 0.0, hull, Worn::default());
    mesh.wall(surf, &outline, [-THICK, 0.0], mul(hull, 0.92), mat::HULL, false, &every);
    mesh.laid(surf, &outline, -THICK, mul(hull, 0.45), mat::HULL, true, None);
    if face.len() > 2 {
        standing(mesh, surf, &tilted(surf, |_, _| STAND), face, hull, &[]);
    }
}

/// A drone, turned out of its outline round a line along the ship, its nose forward.
fn drone(mesh: &Mesh, [x, y]: P2, middle: f64) {
    let (long, r, shape, sides) = (DRONE_LONG, DRONE_R, DRONE_SHAPE, DRONE_SIDES);
    let ring = |j: usize| [cos((2.0 * PI * j as f64) / sides as f64), sin((2.0 * PI * j as f64) / sides as f64)];
    let at = |[t, k]: P2, j: usize| {
        let [c, s] = ring(j);
        let found = shape.iter().position(|q| q[0] >= t).filter(|&i| i != 0).unwrap_or(1);
        let i = found.min(shape.len() - 1).max(1);
        let slope = ((shape[i][1] - shape[i - 1][1]) * r) / ((shape[i][0] - shape[i - 1][0]) * long);
        Corner::at([x + c * k * r, y + s * k * r, middle - long / 2.0 + t * long], unit([c, s, -slope]))
    };
    for i in 1..shape.len() {
        for j in 0..sides {
            let (a, b) = (shape[i - 1], shape[i]);
            let all = [at(a, j), at(a, j + 1), at(b, j + 1), at(b, j)];
            let mut quad: Vec<Corner> = (0..4).filter(|&n| n == 0 || length(sub(all[n].p, all[n - 1].p)) > 1e-9).map(|n| all[n]).collect();
            let out = quad.iter().fold([0.0; 3], |m, q| add(m, q.n));
            let (first, last) = (quad[0].p, quad[quad.len() - 1].p);
            if (0..3).all(|n| (first[n] - last[n]).abs() < 1e-9) {
                quad.pop();
            }
            mesh.poly(&quad, GOLD, mat::BELLY, How::facing(out));
        }
    }
}
/// Its drones, shut; the bracket that holds each to the panel's inner face.
fn drones(mesh: &Mesh, surf: &Surface) {
    // (Nine centimetres thick: nothing from as far as the coarsest level of detail serves.)
    if mesh.level == 3 {
        return;
    }
    let middle = (RACK.aft + RACK.fore) / 2.0;
    let r = DRONE_R;
    for place in DRONES_AT {
        let ([x, y], out) = drone_at(surf, place);
        drone(mesh, [x, y], middle);
        // (Its bracket, square to the panel, from inside the drone to just inside the panel.)
        let (a, b) = ([x + out[0] * r * 0.6, y + out[1] * r * 0.6], [x + out[0] * (place[1] + 0.004), y + out[1] * (place[1] + 0.004)]);
        let t = [(-out[1] * BRACKET[1]) / 2.0, (out[0] * BRACKET[1]) / 2.0];
        let (z0, z1) = (middle - BRACKET[0] / 2.0, middle + BRACKET[0] / 2.0);
        let c = |p: P2, k: f64, z: f64| [p[0] + k * t[0], p[1] + k * t[1], z];
        let q = |corners: [V3; 4], n: V3| mesh.flat(&corners, n, steel(), mat::BELLY);
        q([c(a, 1.0, z0), c(b, 1.0, z0), c(b, 1.0, z1), c(a, 1.0, z1)], [-out[1], out[0], 0.0]);
        q([c(a, -1.0, z0), c(b, -1.0, z0), c(b, -1.0, z1), c(a, -1.0, z1)], [out[1], -out[0], 0.0]);
        q([c(a, 1.0, z0), c(b, 1.0, z0), c(b, -1.0, z0), c(a, -1.0, z0)], [0.0, 0.0, -1.0]);
        q([c(a, 1.0, z1), c(b, 1.0, z1), c(b, -1.0, z1), c(a, -1.0, z1)], [0.0, 0.0, 1.0]);
        q([c(a, 1.0, z0), c(a, -1.0, z0), c(a, -1.0, z1), c(a, 1.0, z1)], [-out[0], -out[1], 0.0]);
        q([c(b, 1.0, z0), c(b, -1.0, z0), c(b, -1.0, z1), c(b, 1.0, z1)], [out[0], out[1], 0.0]);
    }
}

/// Its weapon bays' moving parts, shut, at a level of detail (the port one's, then the starboard one's); `face`: the part of the face by the nose
/// that lies aft of the panel's front edge, which goes out with it.
pub fn weapons(s: &Shape, flank: &[Round], face: &[P2], level: Level) -> Vec<WeaponPart> {
    let surf = side_surface(s, flank, 1.0);
    let opening = opening();
    let edges = bay::edges_of(&surf, &opening);
    let inner = bay::inner_of(&surf, flank);
    let mut all = Vec::new();
    for side in [1.0, -1.0] {
        for part in WEAPON_PARTS {
            let whole = Mesh::new(level);
            let to = if side > 0.0 { whole.clone() } else { mirrored(&whole) };
            if part == WeaponKind::Outer {
                panel(&to, &surf, face);
                drones(&to, &surf);
                bay::stage(&to, &opening, &edges, 2, Some(&inner));
            } else {
                bay::stage(&to, &opening, &edges, 1, None);
            }
            all.push(WeaponPart { part, side, data: whole.data() });
        }
    }
    all
}
