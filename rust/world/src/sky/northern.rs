//! What the northern lights cast on the land under them, as strong as they are shown (the owner, 2026-12-25: "they should light up their ground").
//! Worked out once under the middle of their ring at midnight, then for each place by how far under the ring it is: `share` here for what stands by the
//! eye, `northernOn_` (rules/northernOn.wgsl) for each pixel of the land, near or from orbit.
use base::num::V4;
use base::sums::{asin, cos, exp, sin, smooth};
use rules::light::aurora::{AuroraNow, LAST_RIBBON, aurora_on_land};
use rules::light::{SUN_CD, V3, each, lum};
use rules::vec3::{dot3, scale3, sub3, unit3};
use std::f64::consts::PI;

use super::{Eye, Hour};
use super::hour::Aurora;
use crate::given::Frame;

/// How many times stronger than they are they are shown, as a camera left open has them; how many times stronger again they light their land, so that it is
/// seen: curtains so thin fill a small part of the sky, and a land under them gives back little.
pub const STRONGER: f64 = 13.0;
const CAST: f64 = 91.5;
/// The most of it, in the eye's units: by a strong one the land is plainly green, never as bright as by day.
const RICHEST: f64 = 0.9;
/// Their light on the land goes from none to all over so far each way of their ring's edge, km: they stand some 100 km up.
const EDGE: f64 = 400.0;
/// Worked out again so often, s, and gone to over so long.
const EVERY: f64 = 2.0;
const TAU: f64 = 1.5;
/// Of their light, what thick cloud keeps from the land.
const CLOUDED: f64 = 0.7;
/// An eye under them sees colours as by so many times the light they cast there: their land would be the night's blue-grey (`rodded`). From so high to so
/// high over the land, m, it is the whole ring it sees, wherever it is itself.
const COLOURS: f64 = 12.0;
const HIGH: [f64; 2] = [5_000.0, 60_000.0];

/// Their light on level ground under the middle of their ring at midnight, a share of the Sun's by colour.
#[derive(Clone, Copy, Debug, Default)]
pub struct Northern {
    /// (Seconds since it was worked out; what it goes to; what it is: none yet.)
    since: f64,
    goal: V3,
    light: Option<V3>,
}

fn under_the_ring(a: &Aurora, km: f64) -> V3 {
    let flat = sub3(a.night, scale3(a.pole, dot3(a.night, a.pole)));
    let flat = if dot3(flat, flat) > 1e-9 { unit3(flat) } else { return a.pole };
    let lat = a.now.oval.equatorward * PI / 180.0 + 0.5 * LAST_RIBBON / km;
    each(|k| a.pole[k] * sin(lat) + flat[k] * cos(lat))
}
/// How much of it falls on a place, 0 to 1 (`northernOn_`, the card's).
pub fn share(now: &AuroraNow, d: V3, pole: V3, night: V3, km: f64) -> f64 {
    let flat = sub3(d, scale3(pole, dot3(d, pole)));
    let nightward = 0.5 + 0.5 * dot3(flat, night) / dot3(flat, flat).sqrt().max(1e-6);
    let lat = asin(dot3(d, pole).abs().min(1.0)) - (1.0 - nightward) * now.oval.shift * PI / 180.0;
    let (from, wide, edge) = (now.oval.equatorward * PI / 180.0, (225.0 + 187.5 * now.activity) / km, EDGE / km);
    let to = from + LAST_RIBBON / km;
    smooth(from - wide - edge, from - wide + edge, lat) * (1.0 - smooth(to + wide - edge, to + wide + edge, lat)) * (0.25 + 0.75 * nightward)
}

impl Northern {
    /// A beat of it, `s` seconds on; `km`: its world's radius.
    pub fn beat(&mut self, h: &Hour, km: f64, s: f64) {
        self.since += s;
        if self.light.is_none() || self.since >= EVERY {
            self.since = 0.0;
            self.goal = h.aurora.as_ref().map_or([0.0; 3], |a| aurora_on_land(&a.now, under_the_ring(a, km), a.pole, a.night, km).light.map(|c| STRONGER * CAST * c));
        }
        let (was, by) = (self.light.unwrap_or(self.goal), 1.0 - exp(-s / TAU));
        self.light = Some(each(|k| was[k] + (self.goal[k] - was[k]) * by));
    }
    /// Given to the card, and answered for the place under the eye, as `land_light` has its own for an eye so open: none while they are not drawn.
    pub fn give(&self, h: &Hour, eye: &Eye, km: f64, open: f64, f: &mut Frame) -> V3 {
        f.u_auroraLand = V4::new(0.0, 0.0, 0.0, 0.0);
        let Some((a, light)) = h.aurora.as_ref().zip(self.light).filter(|_| f.u_auroraOn.x > 0.0) else { return [0.0; 3] };
        let clear = 1.0 - CLOUDED * h.overcast;
        let held = 1.0 + lum(light) * clear * open / PI / RICHEST;
        let light = light.map(|c| c * clear / held);
        let part = share(&a.now, eye.up, a.pole, a.night, km);
        let here = light.map(|c| c * part);
        let cd = COLOURS * SUN_CD * lum(light) * part.max(smooth(HIGH[0], HIGH[1], eye.high)) / PI;
        f.u_auroraLand = V4::new(light[0] as f32, light[1] as f32, light[2] as f32, cd as f32);
        here.map(|c| c * open / PI)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rules::light::aurora::{AuroraLight, Heights, OvalNow};

    fn aurora() -> Aurora {
        let light = AuroraLight { main: [1e-11, 4e-11, 1e-11], top: [1e-11, 0.0, 0.0], low: [1e-11, 0.0, 1e-11] };
        let oval = OvalNow { equatorward: 66.0, poleward: 71.0, shift: 8.0 };
        let heights = Heights { k: 1.0, floor: 80.0, base: 105.0, top: 400.0 };
        let now = AuroraNow { oval, activity: 0.5, dance: 0.0, kr: 60.0, heights, light, seed: 1 };
        Aurora { now, pole: [0.0, 1.0, 0.0], night: [1.0, 0.0, 0.0], land: [0.0; 3], sent: [0.0; 3], from: [0.0, 1.0, 0.0], sky: [0.0; 3] }
    }

    #[test]
    fn their_light_falls_under_their_ring() {
        let (a, km) = (aurora(), 6371.0);
        let at = |lat: f64, x: f64| share(&a.now, [cos(lat * PI / 180.0) * x, sin(lat * PI / 180.0), 0.0], a.pole, a.night, km);
        assert!(at(67.6, 1.0) > 0.95, "all of it under their middle at midnight, {}", at(67.6, 1.0));
        assert!((0.1..0.9).contains(&at(63.4, 1.0)), "some of it by their edge, {}", at(63.4, 1.0));
        assert!(at(50.0, 1.0) == 0.0 && at(89.0, 1.0) == 0.0, "none far from it");
        assert!((0.2..0.3).contains(&at(75.6, -1.0)), "less by its day's side, {}", at(75.6, -1.0));
        // (`aurora_on_land` told of a few places says the same, within what an edge so soft may be off.)
        let falls = |lat: f64| lum(aurora_on_land(&a.now, [cos(lat * PI / 180.0), sin(lat * PI / 180.0), 0.0], a.pole, a.night, km).light);
        let most = falls(67.6);
        for lat in [55.0, 60.0, 63.0, 65.0, 67.6, 70.0, 73.0, 76.0, 80.0] {
            println!("{lat}: {:.2} of it for {:.2}", at(lat, 1.0), falls(lat) / most);
            assert!((at(lat, 1.0) - falls(lat) / most).abs() < 0.35, "at {lat} degrees");
        }
    }
}
