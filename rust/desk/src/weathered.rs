//! What its place lays on the gate and its DHD (`world::moment::gate_worn`), told to their programs each frame they are seen: with it, where its plant's leaves are.
use draw::scene::Scene;
use draw::worn::Worn;
use forms::gate::told::Foot;
use world::moment::gate_foot::Stands;
use world::moment::gate_worn::{Lain, kept, lain};
use world::sky::seasons::Year;

use crate::card::Card;
use crate::creepers::Creepers;

/// What lies on a thing as its program is told it (`draw/shaders/wear.wgsl`): its film, its moss, its dust, its cold; `plant`: how much of its climber the DHD has; `from`: where its patches
/// begin.
pub(crate) fn told(l: &Lain, plant: f64, from: f64) -> [[f32; 4]; 4] {
    let four = |c: [f64; 3], w: f64| [c[0] as f32, c[1] as f32, c[2] as f32, w as f32];
    [four(l.film, l.filmed), four(l.moss, l.mossy), four(l.dust, l.dusty), four([l.snow, l.rime, plant], from)]
}

impl crate::flown::Flown {
    /// `stands`, `foot`: its ground, still and as it is coloured now; `seed`: its world's, whose patches begin elsewhere than another's.
    pub(crate) fn weathered(&self, (card, scene): (&Card, &Scene), (stands, foot, seed): (&Stands, &Foot, u32), creepers: &Creepers) {
        let light = &self.over.light;
        let year = Year::at(light.hour.season, Year::of(self.over.place(), 0.0).snows);
        let off = self.berths.wearing.off;
        let l = if off { Lain::default() } else { lain(stands, foot, year, light.sky.airless(), creepers.leaves.map(|(_, green)| green)) };
        let on = creepers.leaves.map(|(on, _)| on).unwrap_or_default();
        let round = std::array::from_fn(|k| std::array::from_fn(|i| if off { 0.0 } else { on.round[4 * k + i] }));
        let [film, moss, dust, cold] = told(&l, if off { 0.0 } else { f64::from(on.dhd) }, f64::from(seed % 97) * 0.37);
        let [rubbed, stained, scuffed] = kept(seed, stands, foot, light.sky.airless()).map(|v| if off { 0.0 } else { v as f32 });
        scene.worn_told(&card.queue, &Worn { film, moss, dust, cold, round, kept: [rubbed, stained, scuffed, cold[3]] });
    }
}
