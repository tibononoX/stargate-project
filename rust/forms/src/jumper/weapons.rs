//! The puddle jumper's weapon bays: in each a panel, all the aft end of the fore plate up to the channel over it, the part of the face on it that lies
//! aft of its front edge going with it; behind it, three drones one over another along the panel's curve (`weapons/drone.rs`), in a rack that
//! reaches back into the hull (`weapons/rack.rs`); an arm of three broad stages along the bay's floor that carries it all straight out. The bay and
//! the arm are in `weapons/bay.rs`. Made shut, in the hull's own frame, its port side; the starboard one the same the other way round. How they go
//! on their way is `sim::ship::way_on` in `SECONDS` and `EASE`.
pub mod bay;
pub mod drone;
pub mod rack;

use super::laid::{Worn, every};
use super::mesh::{Level, Mesh, colour, mat, mul};
use super::pods::mirrored;
use super::relief::{Surface, least, most};
use super::shape::{Round, SHAPE, Shape, section};
use super::side::{STAND, side_surface, standing, tilted};
use super::{P2, V3};
pub use bay::{Open, weapon_bay};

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
/// Its top, at the channel over the plate, and its foot, just over the hull's own; its outline (along, round): from the plate's own aft corner
/// round by the channel, down its front edge, back along its foot and up its aft edge.
pub const PANEL_TOP: f64 = 2.73;
pub const PANEL_FOOT: f64 = 1.65;
pub fn weapon_panel() -> [P2; 5] {
    [[5.2, 2.46], [4.75, PANEL_TOP], [seam_at(PANEL_TOP), PANEL_TOP], [seam_at(PANEL_FOOT), PANEL_FOOT], [plate_aft(PANEL_FOOT), PANEL_FOOT]]
}

/// The bay: from so far round to so far, where the hull's section has corners already, a ledge in from the panel's aft and front edges; its back,
/// how far out from the hull's middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opening {
    pub low: f64,
    pub high: f64,
    pub back: f64,
    pub aft: f64,
    pub fore: f64,
}
/// The corners round the hull's own section every 4 cm.
fn half() -> Vec<Round> {
    section(&SHAPE, 0.04, &[], &[])
}
fn opening_on(half: &[Round]) -> Opening {
    let nearest = |r: f64| half.iter().map(|c| c.s).reduce(|m, s| if (s - r).abs() < (m - r).abs() { s } else { m }).unwrap_or(r);
    Opening { low: nearest(1.75), high: nearest(2.68), back: 1.12, aft: 0.04, fore: 0.045 }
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
        Some(Open { aft: Some([aft(lo), aft(hi)]), fore: [fore(lo), fore(hi)] })
    }
}
/// How far out the panel and what it carries come, m: its drones well clear of the hull's side, its rack still in the bay. How long they take, s, and
/// how much of that to get under way and to come to rest.
pub const OUT: f64 = 0.5;
pub const SECONDS: f64 = 1.0;
pub const EASE: f64 = 0.5;
pub(crate) fn steel() -> V3 {
    mul(colour(mat::HULL), 0.72)
}

/// Its moving parts: the panel, its rack and drones and the arm's last stage, which go all the way; the arm's middle stage, which goes half as far.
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
/// How far aft they slip first, m, the panel's slanting front edge clear of the plate's; how much of the way that takes, before it goes out.
pub const ASIDE: f64 = 0.035;
const FIRST: f64 = 0.08;
/// How far one of those parts has come, so much of the way out (0 in, 1 out): a little aft, then straight out of its side.
pub fn weapon_moved(part: WeaponKind, side: f64, out: f64) -> V3 {
    let share = |t: f64| most([0.0, least([1.0, t])]);
    let far = if part == WeaponKind::Outer { OUT } else { OUT / 2.0 };
    [side * far * share((out - FIRST) / (1.0 - FIRST)), 0.0, -ASIDE * share(out / FIRST)]
}

/// The panel, shut: its skin, its edge rubbed, its walls, its inner side; on it the part of the face that lies aft of its front edge.
fn panel(mesh: &Mesh, surf: &Surface, face: &[P2]) {
    let (hull, outline) = (colour(mat::HULL), weapon_panel());
    mesh.laid(surf, &outline, 0.0, hull, mat::HULL, false, None);
    mesh.worn(surf, &outline, 0.0, hull, Worn::default());
    let within = mesh.folded(mat::IN_BAY);
    within.wall(surf, &outline, [-THICK, 0.0], mul(hull, 0.92), mat::HULL, false, &every);
    within.laid(surf, &outline, -THICK, mul(hull, 0.45), mat::HULL, true, None);
    if face.len() > 2 {
        standing(mesh, surf, &tilted(surf, |_, _| STAND), face, hull, &[]);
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
            let within = to.folded(mat::IN_BAY);
            if part == WeaponKind::Outer {
                panel(&to, &surf, face);
                rack::rack(&within, &surf, flank, bay::arm_top(&edges));
                bay::stage(&within, &opening, &edges, 2, Some(&inner));
            } else {
                bay::stage(&within, &opening, &edges, 1, None);
            }
            all.push(WeaponPart { part, side, data: whole.data() });
        }
    }
    all
}
