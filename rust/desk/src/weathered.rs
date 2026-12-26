//! What its place lays on the gate and its DHD (`world::moment::gate_worn`), told to their programs each frame they are seen: with it, where its plant's leaves are.
use draw::scene::Scene;
use draw::worn::Worn;
use forms::gate::told::Foot;
use world::moment::gate_foot::Stands;
use world::moment::gate_worn::lain;
use world::sky::seasons::Year;

use crate::card::Card;
use crate::creepers::Creepers;

impl crate::flown::Flown {
    /// `stands`, `foot`: its ground, still and as it is coloured now; `seed`: its world's, whose patches begin elsewhere than another's.
    pub(crate) fn weathered(&self, (card, scene): (&Card, &Scene), (stands, foot, seed): (&Stands, &Foot, u32), creepers: &Creepers) {
        let light = &self.over.light;
        let year = Year::at(light.hour.season, Year::of(self.over.place(), 0.0).snows);
        let l = lain(stands, foot, year, light.sky.airless(), creepers.leaves.map(|(_, green)| green));
        let on = creepers.leaves.map(|(on, _)| on).unwrap_or_default();
        let four = |c: [f64; 3], w: f64| [c[0] as f32, c[1] as f32, c[2] as f32, w as f32];
        let round = std::array::from_fn(|k| std::array::from_fn(|i| on.round[4 * k + i]));
        let cold = four([l.snow, l.rime, f64::from(on.dhd)], f64::from(seed % 97) * 0.37);
        scene.worn_told(&card.queue, &Worn { film: four(l.film, l.filmed), moss: four(l.moss, l.mossy), dust: four(l.dust, l.dusty), cold, round });
    }
}
