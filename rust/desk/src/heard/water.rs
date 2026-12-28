//! The gate's water heard by who goes through it (docs/systems/the-ride-heard.md): the place behind it, the water touched on the way in and out, the wormhole
//! about to take one; told each frame by which side of it one's body and the eye are on (`crossing.rs`). And the ride, as the trip tells it (`tripping.rs`).
use sound::beyond::{Behind, Water};
use sound::ride::Told;

use crate::flown::Flown;
use crate::tunnelled::Tunnelled;

/// A ride through the wormhole, and whether one is still in it.
pub type Ride<'a> = Option<(&'a Tunnelled, bool)>;

/// s: the ride's bands of light are told so far ahead, longer than a frame ever takes.
const TOLD_AHEAD: f64 = 10.0;

/// What of it is heard: the place behind the water; of the ride, how many of its bands of light were told.
#[derive(Default)]
pub(super) struct Way {
    behind: Behind,
    ride: Option<usize>,
}
impl super::Heard {
    /// `taken`: how long the wormhole has had one, s, while it still has.
    /// (On the way out of the tunnel one stands in there already, unseen: it is heard as the tunnel's white thins.)
    pub(super) fn water_heard(&mut self, f: &Flown, taken: Option<f32>) {
        let (ear, near) = f.crossing.heard();
        let water = Water { ear: ear as f32, body: f.crossing.within || f.crossing.aboard, near: near as f32, taken, out_in: f.out_in().map(|s| s as f32) };
        self.way.behind.set(&mut self.aloud.hearing, &water, self.beats.wrapping_mul(2_654_435_761));
    }
    /// The ride through the wormhole: its moments told as they stand, its bands of light some seconds ahead.
    pub(super) fn ride_heard(&mut self, ride: Option<&Tunnelled>) {
        let h = &mut self.aloud.hearing;
        let Some(t) = ride else {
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
    /// The Ascended Editor's bar was taken to another moment: what goes on there is let go of, to be begun again as it is there; what was done on the way is not heard,
    /// neither the steps nor the water gone through.
    pub fn taken_elsewhere(&mut self) {
        let h = &mut self.aloud.hearing;
        // (By no ear in there, its sounds that go round are stopped; `taken`: with no sound of going through. Let go of as they are, they would never end.)
        self.way.behind.set(h, &Water { ear: 0.0, body: false, near: 0.0, taken: Some(0.0), out_in: None }, 0);
        if self.way.ride.take().is_some() {
            h.ride(Told::Over);
        }
        (self.way, self.did, self.cued) = (Way::default(), u64::MAX, super::cued::Cued::default());
    }
}
