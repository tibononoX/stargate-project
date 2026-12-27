//! The lamps by the gate given to the card (`sim::lamps`, docs/rust-plan/15-the-new-light, L3c): the gate's own light, its chevrons and whatever else burns there.
use draw::scene::Scene;

use crate::card::Card;

/// A fire of a camp (`Flown::fires`): what it gives by colour, cd, some 2,000 lm of flame; how far from it the eye is used to its light, m.
const FIRE_CD: [f64; 3] = [160.0, 72.0, 18.0];
const BY_IT: f64 = 3.0;

impl crate::flown::Flown {
    /// The gate's light and the small lamps' given to the card: as far as each shows and as many as there are.
    /// (`at_gate`: whether the chart is the gate's, on which the fires are.)
    pub(crate) fn lamps_told(&self, card: &Card, scene: &mut Scene, mut gate: sim::gate_light::Block, at_gate: bool) {
        // (The gate's chevrons first: past as many as there is room for, the last are left out.)
        let (told, mut lamps) = gate.as_far_as_it_shows();
        gate = told;
        if at_gate && !self.fires.is_empty() {
            // (Told as the gate's are, for an eye used to it, `Light::used_to`: by day, as all light is.)
            let told = |open: f64| FIRE_CD.map(|c| c * open / (core::f64::consts::PI * sim::gate_light::SUN_LUX));
            let used = self.over.light.used_to(told(core::f64::consts::PI).map(|c| c / (BY_IT * BY_IT)));
            lamps.extend(self.fires.iter().map(|at| sim::lamps::Lamp { at: *at, light: told(used.open), far: f64::INFINITY, soft: 0.0 }));
            gate = gate.brighter(f64::from(gate.gate_plume[2]).max(used.cd));
        }
        if !self.lava.told.is_empty() {
            // (An eye used to it, as to the gate's: by night, wide open, all it lights went one white.)
            let used = self.over.light.used_to(sim::gate_light::lava_falls(&self.lava.told));
            gate = gate.with_molten(&self.lava.told).molten_told(used.open, used.cd);
        }
        let others = lamps.len();
        self.shine.lamps(self.over.light.open()[1], others, &mut lamps);
        let b = sim::lamps::block(&lamps);
        scene.gate_light(&card.queue, &gate.flat());
        scene.small_lamps(&card.queue, (b.grid, base::bytemuck::cast_slice(b.lamps.as_flattened().as_flattened()), &b.boxes));
    }
    /// So many fires laid on the ground before the gate, in two rings (`fires=30` in a list of views: small lamps, as many as wanted; nothing of theirs is drawn).
    pub(crate) fn camp(&mut self, many: usize) {
        self.fires.clear();
        let place = self.over.place().clone();
        let Some(squares) = self.made.squares() else { return };
        let mut ground = world::moment::gate_foot::GateFoot::new(&place);
        for k in 0..many {
            let (ring, a) = (if k < 12 { 9.0 } else { 9.0 + 8.0 * (1.0 + (k / 30) as f64) }, k as f64 * 2.39996);
            let [x, z] = [ring * a.cos(), 16.0 + ring * a.sin()];
            self.fires.extend(ground.high_at(&place, squares, [x, z]).map(|y| [x, y + 0.6, z]));
        }
    }
}
