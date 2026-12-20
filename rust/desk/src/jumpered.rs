//! The jumper where it stands in what is flown over, each frame: how it is parked and shown (`sim::ship`'s body), the sun's way and the light
//! there, the sun's near map, the eye; drawn by `shipped.rs`.
use draw::scene::Scene;
use forms::jumper::ramp::ramp_down;
use forms::jumper::told::{Look, Parked, WorldLight};
use sim::ship::{STANDS, matrix_of};

use crate::card::Card;
use crate::shipped::Seen;

impl crate::flown::Flown {
    /// The jumper this frame, where there is one on this world's chart.
    pub(crate) fn jumper_beat(&self, shipped: &mut crate::shipped::Shipped, card: &Card, scene: &mut Scene, seen: &world::pieces::Seen, focal: f64) -> Result<(), String> {
        let Some(p) = &self.ship else { return Ok(()) };
        let b = &p.flying.ship;
        let parked = Parked { at: sim::views::foot_of(b), turn: matrix_of(b.q) };
        // (Parked, its ramp down and its door open, as today's has it; flown, its ramp up.)
        let look = Look { lift: STANDS, power: [f64::from(u8::from(b.on)); 2], panels: None, dials: None, drive: b.drive, turn: if b.on { 0.0 } else { ramp_down(STANDS) }, pods: b.pods.at, door: 1.0, head: 0.0, weapons: 0.0 };
        let f = &self.moment.frame;
        let three = |v: base::num::V3<f32>| [f64::from(v.x), f64::from(v.y), f64::from(v.z)];
        let lit = WorldLight { direct: three(f.u_direct), ambient: three(f.u_ambient), ground: Some(three(f.u_groundLight)), adapt: f64::from(f.u_adapted.x), cd: if f.u_adapted.y > 0.0 { 1.0 / f64::from(f.u_adapted.y) } else { 0.0 } };
        let (chart, at) = (&self.over.under.chart, &self.at);
        let [ex, ez] = chart.flat(at.up, self.over.radius());
        let frame = chart.frame(at.up);
        let size = scene.size();
        let eye = Seen { eye: [ex, at.y, ez], axes: seen.axes.map(|a| core::array::from_fn(|k| frame[k][0] * a[0] + frame[k][1] * a[1] + frame[k][2] * a[2])), px: focal, size: (f64::from(size[0]), f64::from(size[1])) };
        let map = self.over.suns.draws[0].as_ref().filter(|d| d.shines).map(|d| d.see);
        shipped.beat(card, scene, (&parked, &look), three(f.u_sunTo), &lit, map.as_ref(), Some(&eye))
    }
}
