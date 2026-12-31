//! What is put on the card on a job's thread: a world's scene drawn beside one's own (`ahead.rs`), 40 ms and more of one frame on the card's own
//! thread; the map of one whose ground is baked for the sky, and what it is baked in (`afar.rs`).
use std::sync::Arc;

use base::jobs::{Asked, Need, Pool};
use draw::given::Given;
use draw::globed::{Elsewhere, Halver};
use draw::programs::Trust;
use draw::scene::{Lends, Scene};
use draw::opened::Of;
use world::moment::Over;
use world::worlds::Placed;

use crate::card::Card;
use crate::kinds::{Kinds, kind_of};

/// The window a scene is opened for: its size, the screen's colours.
pub(crate) type Window = ([u32; 2], wgpu::TextureFormat);

/// What a world's scene drawn beside one's own is opened with, on any thread: 40 ms and more in one of the game's frames, till 2026-12-25.
pub(crate) struct Opens {
    device: wgpu::Device,
    queue: draw::writes::Queue,
    of: Of,
    kind: &'static str,
    window: Window,
    trust: Trust,
    by: Lends,
}
impl Opens {
    pub fn of(card: &Card, over: &Over, (window, trust): (Window, &Trust), (by, kinds): (&Scene, &Kinds)) -> Opens {
        let kind = kind_of(over);
        let mut by = by.lends();
        by.more = kinds.lent(kind);
        Opens { device: card.device.clone(), queue: card.queue.clone(), of: over.into(), kind, window, trust: trust.clone(), by }
    }
    /// (Drawn beside one's own till its frame takes the jumper: its colour and its depth alone, and none of its land that cannot reach a pixel from so
    /// far, `Scene::take_over` then. Its relief's pages none till they may be wanted, `Scene::whole_land`.)
    pub fn open(self) -> Result<Scene, String> {
        let mut scene = Scene::new_beside(&self.device, &self.queue, Given::empty(self.window.0, self.kind), (self.window.1, self.trust), &self.by)?;
        scene.over(&self.device, &self.queue, &self.of)?;
        Ok(scene)
    }
    pub fn asked(self, pool: &Pool) -> Asked<Result<Scene, String>> {
        crate::laying::beside(pool, Need::UnderTheFeet, move || {
            let device = self.device.clone();
            let scene = self.open();
            // (Its making had more of them at once than ever: the frames that first draw it would make their lists.)
            draw::recorders::ready(&device);
            scene
        })
    }
}

/// What a world's ground is baked for the sky with: its map on the card, each part by its name (`draw::ground::map_cubes`); what it is baked in and kept
/// from, `side` points a face; what halves it, one for all of them (`by`, made here the first time).
pub(crate) struct Baking {
    pub maps: [(&'static str, wgpu::TextureView); 3],
    pub into: Elsewhere,
    pub by: Halver,
}
pub(crate) fn baking((device, queue): (&wgpu::Device, &draw::writes::Queue), pool: &Pool, (place, side): (&Arc<Placed>, u32), by: Option<&Halver>) -> Asked<Baking> {
    let (device, queue, place, by) = (device.clone(), queue.clone(), place.clone(), by.cloned());
    crate::laying::beside(pool, Need::Ahead, move || {
        let [a, b, c] = draw::ground::map_cubes(&device, &queue, &place);
        let [x, y, z] = draw::ground::MAPS;
        let by = by.unwrap_or_else(|| Halver::new(&device));
        Baking { maps: [(x, a), (y, b), (z, c)], into: Elsewhere::new(&device, &by, side), by }
    })
}
