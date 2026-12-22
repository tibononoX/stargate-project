//! The jumper where it stands in what is flown over, each frame: how it is parked and shown (`sim::ship`'s body), the sun's way and the light
//! there, the sun's near map, the eye; drawn by `shipped.rs`.
use draw::scene::Scene;
use forms::jumper::told::{Look, Parked, WorldLight};
use sim::ship::{STANDS, matrix_of};
use sim::aboard::lamps::{InCabin, cabin_for, lamps_dimmed, outside_lux};
use sim::ship::Body;

use crate::card::Card;
use crate::shipped::Seen;

/// How far from its foot any of it reaches, m, ramp, pods and weapons out: some 11 m long, 4.6 m high.
const REACH: f64 = 12.0;

impl crate::flown::Flown {
    /// The light outside where the eye is, lux on level ground, as the frame before was told it.
    fn outside(&self) -> f64 {
        let f = &self.moment.frame;
        let three = |v: base::num::V3<f32>| [f64::from(v.x), f64::from(v.y), f64::from(v.z)];
        let cd = if f.u_adapted.y > 0.0 { 1.0 / f64::from(f.u_adapted.y) } else { 0.0 };
        outside_lux(three(f.u_direct), three(f.u_ambient), f64::from(f.u_sunTo.y), cd)
    }
    /// The jumper's cabin as a room the eye is in, its lamps as they are about to be, and whether they are on their way up: the eye metered by
    /// their light as much as it sees of it (today's glTrial.ts `sky.room`, from jumperHere.ts `cabinFor`). None: no jumper here.
    pub(crate) fn cabin_seen(&self) -> Option<(InCabin, bool)> {
        let (b, g) = (&self.ship.as_ref()?.flying.ship, self.boarding.as_ref()?);
        let (outside, flown, look) = (self.outside(), flown_of(b), g.look(b));
        let now = lamps_dimmed(look.power, look.panels, look.dials, outside, flown);
        let (power, panels) = g.soon();
        let soon = lamps_dimmed(power, Some(panels), look.dials, outside, flown);
        let [x, z] = self.over.under.chart.flat(self.at.up, self.over.radius());
        let c = cabin_for(&crate::boarding::parked_of(b), soon.0, [x, self.at.y, z], Some(soon.1[0].max(soon.1[1])), flown);
        // (Its lamps on their way up: the eye closes with them, not after, as today's.)
        Some((c, soon.0[1] > now.0[1] || soon.0[0] > now.0[0]))
    }
    /// The jumper this frame, where there is one on this world's chart.
    pub(crate) fn jumper_beat(&self, shipped: &mut crate::shipped::Shipped, (card, pool): (&Card, &base::jobs::Pool), scene: &mut Scene, _: &world::pieces::Seen, focal: f64) -> Result<(), String> {
        let Some(p) = &self.ship else { return Ok(()) };
        let b = &p.flying.ship;
        let parked = Parked { at: sim::views::foot_of(b), turn: matrix_of(b.q) };
        // (Parked, its ramp down and its door open, as today's has it; flown, its ramp up.)
        let mut look = self.boarding.as_ref().map_or(Look { lift: STANDS, power: [0.0; 2], panels: None, dials: None, drive: b.drive, turn: 0.0, pods: b.pods.at, door: 1.0, head: 0.0, weapons: 0.0 }, |g| g.look(b));
        // (Its lamps dimmed by the light outside, as today's: at night a few hundredths of what they give by day. Drawn full, its cabin was
        // white at night: the owner, 2026-12-22, "jumper light is overly bright".)
        let (power, panels) = lamps_dimmed(look.power, look.panels, look.dials, self.outside(), flown_of(b));
        (look.power, look.panels, look.head) = (power, Some(panels), if self.head_lit() { 1.0 } else { 0.0 });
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
/// How far it is flown, for its lamps: today's when it is not eased (`flies`), 1 in flight mode.
fn flown_of(b: &Body) -> f64 {
    if b.flies { 1.0 } else { 0.0 }
}
