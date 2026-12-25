//! The gate's water heard by who goes through it (docs/systems/the-ride-heard.md): the place behind it, the water touched on the way in and out, the wormhole
//! about to take one; told each frame by which side of it one's body and the eye are on (`crossing.rs`). And the ride, as the trip tells it (`tripping.rs`).
use sound::beyond::{Behind, Water};
use sound::ride::Told;

use crate::flown::Flown;

/// s: the ride's bands of light are told so far ahead, longer than a frame ever takes.
const TOLD_AHEAD: f64 = 10.0;

/// What of it is heard: the place behind the water; of the ride, how many of its bands of light were told.
#[derive(Default)]
pub(super) struct Way {
    behind: Behind,
    ride: Option<usize>,
}
impl super::Heard {
    pub(super) fn water_heard(&mut self, f: &Flown) {
        let (ear, near) = f.crossing.heard();
        // (On the way out of the tunnel one stands in there already, unseen: it is heard as the tunnel's white thins.)
        let taken = f.trip.ridden().filter(|_| f.trip.going()).map(|t| t.riding().t);
        let water = Water { ear: ear as f32, body: f.crossing.within, near: near as f32, taken };
        self.way.behind.set(&mut self.aloud.hearing, &water, self.beats.wrapping_mul(2_654_435_761));
    }
    /// The ride through the wormhole: its moments told as they stand, its bands of light some seconds ahead.
    pub(super) fn ride_heard(&mut self, f: &Flown) {
        let h = &mut self.aloud.hearing;
        let Some(t) = f.trip.ridden() else {
            if self.way.ride.take().is_some() {
                h.ride(Told::Over);
            }
            return;
        };
        let mut told = self.way.ride.unwrap_or_else(|| {
            h.ride(Told::Begins(t.seed()));
            0
        });
        let now = t.riding();
        h.ride(Told::Goes(now));
        for b in t.passes(told, f64::from(now.t) + TOLD_AHEAD) {
            // (Taken up on its way, by another device: those gone by are left.)
            if b.at > now.t {
                h.ride(Told::Passes(b));
            }
            told += 1;
        }
        self.way.ride = Some(told);
    }
}
