//! What goes with the one who plays from one world's scene to another's: the jumper, the person, the HUD and what it lays on the land, the grains its
//! speed is seen by. All of it is the same in every world, so what is on the card of it is handed over and nothing of it is made again: the frame another
//! world's frame takes the jumper in is no longer than the one before it (the owner, 2026-12-25: "user shouldn't be able to tell when it happens").
use crate::data::Data;
use crate::scene::Scene;
use crate::{cutaway, holo, hud, onland, person, ship, solids, sped, suns};

/// Its blocks and its lists, its pictures, as the shaders name them.
pub(crate) const BUFFERS: [&str; 16] = [cutaway::BLOCK, cutaway::PARTS, ship::BLOCK, person::BLOCK, hud::BLOCK, hud::MARKS, hud::GLASS, holo::BLOCK, holo::LAND, solids::SOLIDS, solids::PARTS, solids::HIGHS, onland::BLOCK, hud::OUTLINED, sped::BLOCK, sped::MARKS];
/// (The sun's maps too, though not read till they are its own, `takes`: what the jumper is drawn by binds them, and was made again as they came.)
pub(crate) const PICTURES: [&str; 13] = [crate::strewn::SOFT, person::WORN, cutaway::PICTURE, cutaway::ROOMS, cutaway::HULL, ship::SUN, ship::GLYPHS, ship::NOOKS, hud::LETTERS, holo::PICTURE, solids::PICTURE, suns::NAMES[0], suns::NAMES[1]];

/// Those of `from` in `to`, the same on the card: whether any was not there yet.
fn handed(to: &mut Data, from: &Data) -> bool {
    let mut new = false;
    for name in BUFFERS {
        if let Some(b) = from.buffers.get(name).filter(|b| to.buffers.get(name) != Some(b)) {
            to.buffers.insert(name.into(), b.clone());
            new = true;
        }
    }
    for name in PICTURES {
        if let Some(p) = from.pictures.get(name).filter(|p| to.pictures.get(name) != Some(p)) {
            to.pictures.insert(name.into(), p.clone());
            new = true;
        }
    }
    new
}

impl Scene {
    /// All that goes with the one who plays, as another scene has it on the card (`from`, the one that draws it now): whether any of it is new here, and
    /// this one's groups are to be made again (`regroup`). Told as its world is got ready to be gone over to, and again as it is.
    pub fn hands(&mut self, from: &Scene) -> bool {
        self.ship.hands(&from.ship);
        for (k, other) in from.moored.iter().enumerate() {
            self.ship_in_turn(k + 1);
            self.ship.hands(other);
        }
        self.ship_in_turn(0);
        let soles = self.soles_from(from);
        self.person.hands(&from.person);
        self.holo.hands(&from.holo);
        self.solids.hands(&from.solids);
        self.cutaway.hands(&from.cutaway);
        handed(&mut self.data, &from.data) || soles
    }
    /// What the scene it takes the place of has no more use for, as its frames begin: a ride's tunnel, the sun's maps.
    pub fn takes(&mut self, left: &mut Scene) {
        self.trip_from(left);
        self.suns_from(left);
    }
    /// The same, its groups made again if any of it is new here.
    pub fn handed(&mut self, device: &wgpu::Device, from: &Scene) -> Result<(), String> {
        if self.hands(from) { self.regroup(device) } else { Ok(()) }
    }
}
