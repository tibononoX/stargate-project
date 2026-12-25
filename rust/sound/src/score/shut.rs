//! What keeps the world out of the ear: a cabin's walls, a gate's water between it and one who stands behind it.
use super::{Hearing, Slot};
use crate::beyond::THROUGH_WATER;
use crate::echoes::{OPEN, Room};
use crate::table::Family;

/// Shut in a cabin, what is outside is so much quieter, dB, and keeps its highs to so many Hz.
const SHUT_OUT: f32 = 20.0;
const THROUGH: f32 = 700.0;
/// The same through a gate's water: the world gone but for what is loud. The gate's own hum is the water's: heard from behind it, by so much of that.
const WATER_OUT: f32 = 34.0;
const ITS_OWN: f32 = 0.4;
/// The ear goes from one side of the water to the other in about so long, s.
const CROSSES: f32 = 0.05;
/// Behind the water nothing stands that would send a sound back: a soft dull breath of one, on every side.
const PALE: Room = Room { tail: 1.1, tail_gain: 0.16, bright: 1500.0, pre: 0.02, ..OPEN };

/// How shut in one is, 0 (in the open) to 1; how much of what is round the ear is the place behind a gate's water, as told and now; whether one's body is there.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Shut {
    hull: f32,
    told: f32,
    water: f32,
    body: bool,
}
impl Shut {
    pub(super) fn on(&mut self, dt: f32) {
        self.water += (self.told - self.water) * (dt / CROSSES).min(1.0);
        if (self.told - self.water).abs() < 1e-3 {
            self.water = self.told;
        }
    }
    fn by(hull: f32, water: f32) -> (f32, f32) {
        let keeps = |to: f32, by: f32| if by > 0.0 { 20_000.0 * (to / 20_000.0f32).powf(by) } else { 20_000.0 };
        (SHUT_OUT * hull + WATER_OUT * water, keeps(THROUGH, hull).min(keeps(THROUGH_WATER, water)))
    }
    /// How much quieter what is outside is by it, dB; the highs it lets in, Hz.
    pub(super) fn out(&self) -> (f32, f32) {
        Shut::by(self.hull, self.water)
    }
    /// The place the ear is in that is not the world's own, if it is.
    pub(super) fn room(&self) -> Option<Room> {
        (self.told > 0.5).then_some(PALE)
    }
}
impl Hearing {
    /// Shut in a cabin, 0 (in the open) to 1: what is outside is kept out, but what is one's own or with one (`with_one`).
    pub fn shut_in(&mut self, by: f32) {
        self.shut.hull = by.clamp(0.0, 1.0);
    }
    /// The ear is so far in the place behind a gate's water, 0 to 1; one's body is or not: what is on the other side of the water is all but gone.
    pub fn beyond(&mut self, ear: f32, body: bool) {
        // (Its echoes are another place's: asked again at once.)
        if (ear > 0.5) != (self.shut.told > 0.5) {
            self.room_at = f64::NEG_INFINITY;
        }
        (self.shut.told, self.shut.body) = (ear.clamp(0.0, 1.0), body);
    }
    /// What keeps a sound of the place from the ear: what one's own body does is where the body is, in the cabin with the ear, or on its own side of the water.
    pub(super) fn kept_from(&self, s: &Slot) -> (f32, f32) {
        let c = &self.shut;
        match s.row.family {
            Family::Steps => Shut::by(0.0, if c.body { 1.0 - c.water } else { c.water }),
            Family::Gate => Shut::by(c.hull, ITS_OWN * c.water),
            _ => c.out(),
        }
    }
}
