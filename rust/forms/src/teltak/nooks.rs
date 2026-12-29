//! The Tel'tak's shade where little light gets in (the owner, 2026-12-29: "Can you bake some ambient occlusion in the ship's textures, inside and out?"; docs/TELTAK_PLAN.md, T4i): the grids it is worked
//! out on (`crate::nooks`), and what of it stands in each. Its hull with its bays shut, as it flies, and landed, its panels aft and the ground under it; its rooms, with the housing of its hatch out. What
//! moves otherwise (its wings, its hatch's leaves, its hold's door, its hood) shades nothing, and is itself shaded wherever it is.
use super::make_teltak;
use super::moves::{Moves, place_of};
use crate::jumper::mesh::STRIDE;
use crate::jumper::pods::{Place, put};
use crate::nooks::{Field, Nooks, Tri, open_by, together};

/// How large and where each is: held to the ship by `forms/tests/nooks.rs`, and told the shaders by `draw/shaders/teltak_nooks.wgsl`. How far from it a thing is felt: a hull's big shapes from further
/// off than a room's corners, whose middle stays as light as it was (the owner, 2026-12-28: "it's looking good when you're in the back").
const HULL: Field = Field { at: [0.0, 0.6, -11.3], cell: 0.09, size: [78, 120, 262], over: 0, fades: 2.0, mirrored: true, grounded: false, laid: [0, 0] };
/// Landed, it is another one low down alone: from the ground up to over its bays.
pub const FIELDS: [Field; 3] = [
    HULL,
    Field { at: [0.0, STANDS_ON, -11.3], size: [78, 56, 262], over: 51, grounded: true, laid: [156, 64], ..HULL },
    Field { at: [-3.58, 1.72, -4.5], cell: 0.06, size: [108, 64, 251], fades: 0.45, mirrored: false, laid: [156, 0], ..HULL },
];
/// Where the ground is, landed, its skids a hand's breadth in it, m (`sim::craft::teltak::SINKS`).
const STANDS_ON: f64 = 1.85;
/// At its second level of detail: nothing smaller is felt so far apart.
const LEVEL: usize = 1;

const STILL: Place = Place { x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], z: [0.0, 0.0, 1.0], at: [0.0; 3] };
fn put_there(data: &[f32], at: Place) -> impl Iterator<Item = Tri> + '_ {
    data.chunks_exact(3 * STRIDE).map(move |t| [0, 1, 2].map(|k| put(&at, [0, 1, 2].map(|i| f64::from(t[k * STRIDE + i])))))
}
/// What stands in each of its fields.
pub fn stands() -> [Vec<Tri>; 3] {
    let ship = make_teltak(LEVEL);
    let hull = |gear: f64| -> Vec<Tri> {
        let still = [&ship.outside, &ship.glass].into_iter().flat_map(|data| put_there(data, STILL));
        let moved = ship.moved.iter().filter(|m| matches!(m.what, Moves::Panel(_) | Moves::Tongue(_) | Moves::Skid(_) | Moves::Keel));
        still.chain(moved.flat_map(|m| put_there(&m.data, place_of(m.what, [1.0 - gear, gear, 0.0, 0.0, 0.0])))).collect()
    };
    let out = ship.moved.iter().filter(|m| matches!(m.what, Moves::Frame | Moves::Sleeve));
    let rooms = put_there(&ship.fore, STILL).chain(out.flat_map(|m| put_there(&m.data, place_of(m.what, [0.0, 1.0, 1.0, 0.0, 0.0])))).collect();
    [hull(0.0), hull(1.0), rooms]
}
/// All of it, as its surfaces read it.
pub fn nooks() -> Nooks {
    let all: Vec<_> = FIELDS.iter().zip(stands()).map(|(f, stands)| (*f, open_by(f, stands.into_iter()))).collect();
    together(&all)
}
