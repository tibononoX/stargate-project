//! The air round one as it is heard (docs/systems/what-is-heard.md): the wind, and what one's own way through it adds; how what comes from afar wavers, for the air between is
//! never still; and the woods round one, whose trunks and leaves give back a little of all that sounds in them, from everywhere.
use base::glam::Vec3;

use super::{Hearing, STREAMS, Slot, WIND, WIND_FAR, WindGen};
use crate::beds::{self, Ring, Spread};
use crate::dsp::{gain, smooth};
use crate::life::Moment;
use crate::made::{Drive, Gen};
use crate::mixer::Placing;
use crate::table::Family;
use crate::wind::{gust_at, wander};

/// m/s: so fast, one's own way through the air counts, from the first to the second of these, no more past it; faster than the last nobody goes on foot.
const OWN: (f32, f32) = (9.0, 15.0);
/// s one's own speed is followed over.
const FOLLOWS: f32 = 0.25;
/// dB what is heard from very far wavers by as a rule; at so many m in a wind of so much (m/s) it is two thirds of the way there.
const WAVERS: f32 = 3.6;
const WAVERED: (f32, f32) = (420.0, 4.0);
/// Its highs waver more: octaves of what they keep, for each dB.
const HIGHS: f32 = 0.13;
/// The paces it wavers at, s from one to the next, and how much of each.
const PACES: [(f64, f32); 4] = [(3.1, 0.62), (1.3, 0.5), (0.53, 0.4), (0.23, 0.3)];
/// In the thick of a wood what comes back from its trees is as loud as what comes straight, from so many m off; at the most so many times as loud.
const WOODS: f32 = 75.0;
const WOODS_MOST: f32 = 1.1;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Airs {
    /// Where the ear was and when, by the planet; how fast it goes, the frame's way, m/s.
    was: Option<([f64; 3], f64)>,
    goes: Vec3,
    /// How thick the woods round the ear are, 0 to 1.
    woods: f32,
}
impl Airs {
    /// The woods round it, by the land just asked.
    pub(super) fn round(&mut self, r: &Ring) {
        let (mut sum, mut all) = (0.0, 0.0);
        for (p, far) in r.all() {
            let near = (-far / 45.0).exp();
            (sum, all) = (sum + near * p.trees, all + near);
        }
        self.woods = smooth(0.1, 0.7, sum / f32::max(all, 1e-6));
    }
}
impl Hearing {
    /// How fast the ear goes, told where it is now: a jump, a ship followed, is no walk.
    pub(super) fn ear_goes(&mut self, at: [f64; 3], now: f64) {
        let was = self.airs.was.replace((at, now));
        let (Some((from, then)), Some(f)) = (was, self.frame) else { return };
        let dt = (now - then) as f32;
        if dt <= 0.0 {
            return;
        }
        let v = f.turn(std::array::from_fn(|k| at[k] - from[k])) / dt;
        let v = if v.length() > OWN.1 { Vec3::ZERO } else { v };
        self.airs.goes += (v - self.airs.goes) * (dt / FOLLOWS).min(1.0);
    }
    /// The wind at one's ears: that of the place, and one's own way through the air, unless one is shut in.
    fn at_ones_ears(&self) -> (f32, Vec3) {
        let place = self.wind.from * self.wind.speed;
        let blows = place + self.airs.goes.clamp_length_max(OWN.0) * (1.0 - self.shut.out().0 / 20.0).clamp(0.0, 1.0);
        // (Stood still it is the place's to the last digit, from no side too: the ear is used to it, and all else is let out by that.)
        ((self.wind.speed + blows.length() - place.length()).max(self.wind.speed * 0.6), blows.normalize_or(self.wind.from))
    }
    /// The wide sounds from the land round the ear, their levels and sides.
    pub(super) fn wide(&mut self, m: &Moment, high: f32, dt: f32) {
        let Some(r) = self.ring else { return };
        let aloft = 1.0 / (1.0 + (high.max(0.0) / 30.0).powf(1.3));
        let ground = 20.0 * aloft.max(1e-6).log10();
        let air = self.air.impedance_db();
        let (v, from) = self.at_ones_ears();
        let mut wind_h = beds::heard(&r, Spread::Area(beds::anywhere, 1e9, 0.0));
        for s in &mut wind_h.sides {
            s.1 *= (1.0 + 0.6 * s.0.dot(from)).powi(2) / 1.18;
        }
        // (It blows at one's ears: none of the way's dulling, which what comes from all over the land has.)
        wind_h.far = 1.0;
        wind_h.db = 18.0 + self.spl("wind") + 40.0 * v.max(0.5).log10();
        let drives = std::array::from_fn(|s| Drive { a: v, b: gust_at(self.now, &self.wind, self.fronts, wind_h.sides[s].0 * WIND_FAR), ..Drive::default() });
        self.bed(WIND, wind_h, air, |_, seed| Gen::Wind(WindGen::new(seed, v)), drives);
        let v = self.wind.speed;
        self.leaves(&r, air + ground, m.season);
        self.waters(&r, (air, ground, high), v);
        self.choruses(&r, m, air + ground, dt);
        debug_assert!(wind_h.sides.len() == STREAMS);
    }
    /// What the air and the woods between do to a sound of the land or of what lives there: never the gate's, the DHD's or a ship's, which are as they were made.
    pub(super) fn aired(&self, s: &Slot, p: Placing) -> Placing {
        let Some(at) = s.at.filter(|_| s.how.with.is_none() && !s.how.screen) else { return p };
        if !matches!(s.row.family, Family::Life | Family::Wind | Family::Water | Family::Steps) || self.air.under_water {
            return p;
        }
        let far = (at - self.here).length();
        let woods = self.airs.woods * (far / WOODS).sqrt().min(WOODS_MOST);
        let blows = 1.0 - (-(far / WAVERED.0) * (0.25 + self.wind.speed / WAVERED.1) * 0.8).exp();
        // (Eddies as they drift by: each sound its own.)
        let strays: f32 = PACES.iter().enumerate().map(|(k, (long, much))| much * wander(self.now / long, s.ticket.wrapping_mul(8) + k as u32)).sum();
        let db = WAVERS * blows * 1.9 * strays;
        let by = gain(db);
        Placing { gain: p.gain * by, send: p.send * by, bloom: p.bloom + p.gain * woods, cut: (p.cut * (HIGHS * db).exp2()).clamp(200.0, 20_000.0), ..p }
    }
}
