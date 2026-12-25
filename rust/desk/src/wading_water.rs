//! The gate's water while a viewer has one taken through it (`wading.rs`): open and calm whatever its machine says; what the eye sees of it, told to the card as the
//! viewer asks the place behind it to look.
use draw::scene::Scene;
use sim::gating::Wormhole;
use sim::vortex::{Kind, Passage};

use crate::crossing::{Crossing, Seen};
use crate::dialled::Dialled;
use crate::flown::Flown;
use crate::gated::{BALL, Doing};
use crate::walking::EYES;

/// The gate has been open so long, ms: its water calm.
const OPEN: f64 = 60_000.0;

/// The gate's water open and calm, all its chevrons lit.
pub(crate) fn open(doing: &mut Doing, dialled: &mut Dialled, now: f64) {
    (doing.lit, doing.lock_lit) = (6, true);
    if let Some(m) = &mut dialled.moves {
        m.wormhole = Some(Wormhole { passage: Passage { kind: Kind::Opening, at: now - OPEN }, disc: true, ready: true, vortex: None });
    }
}

impl Flown {
    pub(crate) fn water_seen(&self, eye: [f64; 3]) -> Option<Seen> {
        let water = Some(self.gated.as_ref()?.horizon.centre());
        let own = self.walking.feet().map(|[x, y, z]| [x, y + EYES, z]);
        Some(Seen { water, own, eye, in_view: self.sight.shows(BALL.0, BALL.1), map: false, hidden: false })
    }
    /// Told to the card as it stands, the place as it is asked to look: the eye is where the frame is drawn from.
    pub(crate) fn wade_told(&self, c: &mut Crossing, scene: &mut Scene, queue: &wgpu::Queue) {
        let [x, z] = self.over.under.chart.flat(self.at.up, self.over.radius());
        let (Some(look), Some(seen)) = (self.wading.as_ref().map(|w| w.look()), self.water_seen([x, self.at.y, z])) else { return };
        let (mut told, shown) = c.told(&seen, 0.0);
        (told.look, told.ground) = (look, self.ground_along());
        scene.through_told(queue, &told, shown);
    }
}
