//! The jumper's shade where little light gets in (the owner, 2026-12-29, of the Tel'tak's: "Yes, the jumper too"; docs/TELTAK_PLAN.md, T4k): the grids it is worked out on (`crate::nooks`), and what of it
//! stands in each. Its hull, all of it shut, and the ground under it; its sides again, its pods and its weapon bays out; its two rooms. Its ramp and the door between its rooms shade nothing, and are
//! themselves shaded wherever they are.
use super::V3;
use super::hull::{Jumper, make_jumper, pod_at};
use super::mesh::{STRIDE, add};
use super::pods::places::{Ways, put};
use super::shape::{SHAPE, TRAY};
use super::weapons::weapon_moved;
use crate::nooks::{Field, Nooks, Tri, open_by, together};

/// How large and where each is: held to the ship by `forms/tests/nooks.rs`, and told the shaders by `draw/shaders/jumper_nooks.wgsl`.
const HULL: Field = Field { at: [0.0, -TRAY.deep, -4.95], cell: 0.045, size: [44, 72, 214], over: 0, fades: 1.2, mirrored: true, grounded: true, laid: [0, 0] };
pub const FIELDS: [Field; 3] = [
    HULL,
    Field { at: [0.855, -0.46, -4.95], size: [62, 74, 160], grounded: false, laid: [88, 0], ..HULL },
    Field { at: [-1.72, 0.04, -3.95], cell: 0.04, size: [86, 66, 203], fades: 0.35, mirrored: false, grounded: false, laid: [0, 74], over: 0 },
];
/// Of its sides, what is aft of here is by a pod, what is before it by a weapon bay, m.
pub const PARTS_AT: f64 = 0.75;
/// How far up a place of its hull is asked how much of the sky it sees (and down, of the ground), its own way out being 1.
pub const UPWARD: f64 = 0.7;
/// How much further out of its hull, shut, that is asked, m: over its slots and its seams, that are no deeper than a place or two of the grid and would show it, in smudges.
pub const OVER_SLOTS: f64 = 0.0675;
/// At its second level of detail: nothing smaller is felt so far apart.
const LEVEL: usize = 1;

fn laid<'a>(data: &'a [f32], at: impl Fn(V3) -> V3 + 'a) -> impl Iterator<Item = Tri> + 'a {
    data.chunks_exact(3 * STRIDE).map(move |t| [0, 1, 2].map(|k| at([0, 1, 2].map(|i| f64::from(t[k * STRIDE + i])))))
}
/// Its hull, its pods and its weapon bays so much of the way out.
fn hull(j: &Jumper, out: f64) -> Vec<Tri> {
    let places = Ways::new().places(out);
    let mut all: Vec<Tri> = [&j.outside, &j.glass].into_iter().flat_map(|data| laid(data, |p| p)).collect();
    for pod in &j.pods {
        let place = pod_at(pod, &places);
        all.extend(laid(&pod.data, |p| put(&place, p)));
    }
    for w in &j.weapons {
        let by = weapon_moved(w.part, w.side, out);
        all.extend(laid(&w.data, |p| add(p, by)));
    }
    all
}
/// What stands in each of its fields.
pub fn stands() -> [Vec<Tri>; 3] {
    let j = make_jumper(&SHAPE, LEVEL);
    let rooms = [&j.fore, &j.aft].into_iter().flat_map(|data| laid(data, |p| p)).collect();
    [hull(&j, 0.0), hull(&j, 1.0), rooms]
}
/// All of it, as its surfaces read it.
pub fn nooks() -> Nooks {
    let all: Vec<_> = FIELDS.iter().zip(stands()).map(|(f, stands)| (*f, open_by(f, stands.into_iter()))).collect();
    together(&all)
}
