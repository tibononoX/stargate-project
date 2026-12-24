//! What stands between (the sound's plan, S9): a brook heard from behind a gate, a jumper, a boulder; a bird deep in a wood.
use base::glam::Vec3;
use sound::beds::{BARE, Of, Patch};
use sound::calls::{Phrase, SongKind};
use sound::covers::COVERS;
use sound::flowing::{Flowing, Voice, nature};
use sound::hides::Thing;
use sound::made::Gen;
use sound::place::{Around, Met};
use sound::score::Hearing;

use crate::{EAR, RATE, Scene};

/// Things that stand on level ground, seen from where the ear is.
struct Stands(Vec<Thing>, [f32; 2]);
impl Around for Stands {
    fn ray(&self, _: Vec3, _: Vec3, _: f32) -> Option<Met> {
        None
    }
    fn things(&self, each: &mut dyn FnMut(Thing)) {
        self.0.iter().for_each(|t| each(t.moved(-Vec3::new(self.1[0], EAR, self.1[1]))));
    }
}
/// A steady water at a place, east and north, begun once.
fn water(h: &mut Hearing, at: [f64; 2]) {
    if h.told().iter().all(|t| t.row.name != "bank") {
        let g = Flowing::new((Voice::Brook, nature(Voice::Brook)), 5, 0.3, 0.0, RATE);
        h.play("bank", Some([at[0], 0.6, -at[1]]), 6.0, Gen::Flowing(g), true);
    }
}
/// A bird's phrase each three seconds or so, always the same one.
fn bird(h: &mut Hearing, t: f64, at: [f64; 2]) {
    if t % 3.2 < 0.05 && h.told().iter().all(|t| t.row.name != "song") {
        h.play("song", Some([at[0], 7.0, -at[1]]), 6.0, Gen::Phrase(Phrase::new(SongKind::Whistle, 2700.0, 7)), false);
    }
}
fn meadow(_: f32, _: f32) -> Patch {
    BARE
}
fn wood(_: f32, _: f32) -> Patch {
    let k = COVERS.iter().position(|c| c.name == "woods").unwrap_or(0);
    Patch { trees: COVERS[k].trees, grass: COVERS[k].grass, of: Of::Cover(k as u8), ..BARE }
}
pub fn scenes() -> Vec<Scene> {
    // (Past it at a walk, some steps behind it, the water ten metres on the other side.)
    let past = |name, thing: Thing| Scene {
        lasts: 20.0,
        walks: |t| [1.0 * (t - 10.0), -5.0],
        around: Box::new(move |at| Box::new(Stands(vec![thing], at))),
        breeze: 2.0,
        also: |h, _| water(h, [0.0, 10.0]),
        ..Scene::new("hides", name, Box::new(meadow))
    };
    let gate = |hole| Thing::Hoop(Vec3::new(0.0, 2.6, 0.0), Vec3::Z, 3.4, hole);
    let deep = |name, land: crate::Ground| Scene { lasts: 14.0, breeze: 2.0, also: |h, t| bird(h, t, [30.0, 85.0]), ..Scene::new("hides", name, land) };
    vec![
        past("a walk behind an open gate", gate(0.0)),
        past("a walk behind a gate at rest", gate(2.6)),
        past("a walk behind a jumper", Thing::Box(Vec3::new(0.0, 1.5, 0.0), [Vec3::X, Vec3::Y, Vec3::Z], Vec3::new(4.55, 1.38, 1.8))),
        past("a walk behind a boulder", Thing::Ball(Vec3::new(0.0, 1.0, 0.0), 1.8)),
        deep("a bird deep in a wood", Box::new(wood)),
    ]
}
