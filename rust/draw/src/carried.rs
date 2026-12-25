//! What goes with the one who plays from one world's scene to another's: the jumper, the person, the HUD and what it lays on the land, the grains its
//! speed is seen by. All of it is the same in every world, so what is on the card of it is handed over and nothing of it is made again: the frame another
//! world's frame takes the jumper in is no longer than the one before it (the owner, 2026-12-25: "user shouldn't be able to tell when it happens").
use crate::data::Data;
use crate::scene::Scene;
use crate::{holo, hud, onland, person, ship, solids, sped};

/// Its blocks and its lists, its pictures, as the shaders name them.
const BUFFERS: [&str; 12] = [ship::BLOCK, person::BLOCK, hud::BLOCK, hud::MARKS, hud::GLASS, holo::BLOCK, solids::SOLIDS, solids::PARTS, solids::HIGHS, onland::BLOCK, sped::BLOCK, sped::MARKS];
const PICTURES: [&str; 5] = [ship::SUN, ship::GLYPHS, hud::LETTERS, holo::PICTURE, solids::PICTURE];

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
        self.person.hands(&from.person);
        self.holo.hands(&from.holo);
        self.solids.hands(&from.solids);
        handed(&mut self.data, &from.data)
    }
    /// The same, its groups made again if any of it is new here.
    pub fn handed(&mut self, device: &wgpu::Device, from: &Scene) -> Result<(), String> {
        if self.hands(from) { self.regroup(device) } else { Ok(()) }
    }
}
