//! The jumper where it stands in what is flown over, each frame: how it is parked and shown (`sim::ship`'s body), the sun's way and the light
//! there, the sun's near map, the eye; drawn by `shipped.rs`.
use draw::scene::Scene;
use forms::jumper::told::{Look, Parked, WorldLight};
use sim::ship::{STANDS, matrix_of};

use crate::card::Card;
use crate::shipped::Seen;

/// How far from its foot any of it reaches, m, ramp, pods and weapons out: some 11 m long, 4.6 m high.
const REACH: f64 = 12.0;

impl crate::flown::Flown {
    /// The jumper this frame, where there is one on this world's chart.
    pub(crate) fn jumper_beat(&self, shipped: &mut crate::shipped::Shipped, (card, pool): (&Card, &base::jobs::Pool), scene: &mut Scene, _: &world::pieces::Seen, focal: f64) -> Result<(), String> {
        let Some(p) = &self.ship else { return Ok(()) };
        let b = &p.flying.ship;
        let parked = Parked { at: sim::views::foot_of(b), turn: matrix_of(b.q) };
        // (Parked, its ramp down and its door open, as today's has it; flown, its ramp up.)
        let look = self.boarding.as_ref().map_or(Look { lift: STANDS, power: [0.0; 2], panels: None, dials: None, drive: b.drive, turn: 0.0, pods: b.pods.at, door: 1.0, head: 0.0, weapons: 0.0 }, |g| g.look(b));
        let f = &self.moment.frame;
        let three = |v: base::num::V3<f32>| [f64::from(v.x), f64::from(v.y), f64::from(v.z)];
        let lit = WorldLight { direct: three(f.u_direct), ambient: three(f.u_ambient), ground: Some(three(f.u_groundLight)), adapt: f64::from(f.u_adapted.x), cd: if f.u_adapted.y > 0.0 { 1.0 / f64::from(f.u_adapted.y) } else { 0.0 } };
        let (chart, at) = (&self.over.under.chart, &self.at);
        let [ex, ez] = chart.flat(at.up, self.over.radius());
        let size = scene.size();
        let eye = Seen { eye: [ex, at.y, ez], axes: crate::dhd_hand::view_axes(at), px: focal, size: (f64::from(size[0]), f64::from(size[1])) };
        let map = self.over.suns.draws[0].as_ref().filter(|d| d.shines).map(|d| d.see);
        // (Drawn into the view only where the eye sees it: its ball, whichever way it is turned, out of the view or behind hills and thick woods, and it
        // only casts. From inside it, always.)
        let seen = self.sight.shows(parked.at, REACH).then_some(&eye);
        shipped.beat((card, pool, self.whole), scene, (&parked, &look), three(f.u_sunTo), &lit, map.as_ref(), seen)
    }
}
