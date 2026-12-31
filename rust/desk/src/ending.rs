//! What ends one at the gate, as today's (`CameraTrial.tsx`): into its event horizon by its back, by the wrong end of a wormhole come from
//! elsewhere, or caught by the kawoosh as it opens; and the ripple where one touches its surface.
use rules::gate::GateEvent;
use sim::passing::{BACK, goes_through, steps_in_behind};
use world::moment::At;

use crate::flown::Flown;

impl Flown {
    /// One put there from the gate (its own frame: to its side, before it, m), turned so (0: looking at it), standing; seen as one saw oneself (one's own eyes, from behind).
    pub(crate) fn put_by_gate(&mut self, at: [f64; 2], yaw: f64) {
        self.at = At::on_chart(&Default::default(), at, self.at.y, yaw, 0.0, self.over.radius());
        let view = self.walking.view;
        self.walking.anew();
        self.walking.view = view;
    }
    /// A ripple on the event horizon where one touches it, so far aside.
    pub(crate) fn touch(&mut self, x: f64) {
        let (y, now) = (self.at.y - self.walking.eyes() + 1.1, self.when.played);
        if let Some(g) = &mut self.gated {
            let centre = g.horizon.centre();
            g.horizon.touch(x / sim::horizon::told::HORIZON_RADIUS, (y - centre) / sim::horizon::told::HORIZON_RADIUS, now);
        }
    }
    /// What ends one at the gate, as today's: into its event horizon by its back, or by the wrong end of a wormhole come from elsewhere, or
    /// caught by the kawoosh as it opens. One is put back before the gate (today's game has no more of an end). `at`, `before`: where one on
    /// foot is from the gate and how far before it one was.
    pub(crate) fn ends(&mut self, at: Option<[f64; 2]>, before: Option<f64>) -> Result<(), String> {
        // (Gone in by its front, one may come back out of it: that is no way in by its back.)
        let (Some([x, z]), Some(before), false) = (at, before, self.trip.going() || self.crossing.through) else { return Ok(()) };
        // (On his feet in a ship: it is the ship that goes through, `watered.rs`.)
        if self.walking.is_aboard() {
            return Ok(());
        }
        let (now, feet) = (self.when.played, self.at.y - self.walking.eyes());
        let Some((d, centre)) = self.gated.as_mut().and_then(|g| Some((g.dialled.as_mut()?, g.horizon.centre()))) else { return Ok(()) };
        let wormhole = d.moves.and_then(|m| m.wormhole);
        let ready = wormhole.is_some_and(|w| w.ready);
        let inbound = d.machine.gate(d.here).is_some_and(|g| g.direction == Some(rules::gate::Direction::Inbound));
        let caught = wormhole.and_then(|w| w.vortex).filter(|v| v.clear && now > v.at).is_some_and(|v| sim::vortex::own::caught([x, feet, z], centre, now - v.at, &sim::vortex::own::own_of(v.at, &sim::vortex::VORTEX_DEFAULTS)));
        let behind = ready && steps_in_behind(x, before, z, (z - before) / self.when.since.max(1e-3));
        let wrong = ready && inbound && goes_through(x, before, z);
        if !(caught || behind || wrong) {
            return Ok(());
        }
        d.machine.act(&GateEvent::EnterWormhole { planet_id: d.here, behind, vortex: caught }, now);
        println!("{}", if caught { "The kawoosh caught you. Only your boots would be left." } else if behind { "You went into the event horizon from behind. Nobody comes back from that." } else { "A wormhole only goes one way. Nobody comes back from the wrong end of it." });
        if !caught {
            self.touch(x);
        }
        self.put_by_gate(BACK, 0.0);
        self.trip.before = None;
        Ok(())
    }
}
