//! What the northern lights cast on the land under them: what the sky shows of them, no more, as a moon's or a planet's light falls (the owner, 2026-12-26: "the sky
//! should light up the ground realistically, as planetshine would"). Worked out once under the middle of their ring at midnight, then for each place by how far under the
//! ring it is, and from the side the ring stands on: `share` and `side` here for what stands by the eye, `northernOn_` and `northernTo_`
//! (rules/northernOn.wgsl) for each pixel of the land, near or from orbit.
use base::num::V4;
use base::sums::{asin, cos, exp, sin, smooth};
use rules::light::aurora::{AuroraNow, LAST_RIBBON};
use rules::light::{V3, each};
use rules::vec3::{dot3, scale3, sub3, unit3};
use std::f64::consts::PI;

use super::hour::out_of;
use super::{Eye, Hour};
use crate::given::Frame;

/// How many times stronger than they are they are shown in the sky, as a camera left open has them; and how bright the
/// brightest of them is let be there, in the eye's units (`RICHEST_`, draw/shaders/northern.wgsl, the same). The land has both: by what they truly are it was black under
/// a bright sky, by thirteen times that with nothing held a great display lit it as by day.
pub const STRONGER: f64 = 13.0;
const RICHEST: f64 = 0.9;
/// How many times what they are they are shown, on the whole, to an eye so open.
pub fn shown(now: &AuroraNow, open: f64) -> f64 {
    STRONGER / (1.0 + STRONGER * open * now.kr * now.light.main.into_iter().fold(0.0, f64::max) / RICHEST)
}
/// Their light on the land goes from none to all over so far each way of their ring's edge, km: they stand some 100 km up.
const EDGE: f64 = 400.0;
/// How high they stand on the whole, km: what tells how low they are from beside their ring. How far round a thing their light goes, half a sky wide as
/// they are (`besideFaces_`, draw/shaders/suns_told.wgsl): what faces away from them has none left.
const STAND: f64 = 150.0;
const ROUND: f64 = 0.6;
const OVERHEAD: f64 = 0.7;
/// Gone to over so long, s: they are worked out again every two.
const TAU: f64 = 1.5;

/// Their light on level ground under the middle of their ring at midnight, a share of the Sun's by colour: none yet.
#[derive(Clone, Copy, Debug, Default)]
pub struct Northern(Option<V3>);

/// The way of the middle of their ring at midnight (nearer the pole where that midnight does not face straight away from the sun, as `lies` has it).
pub fn under_the_ring(now: &AuroraNow, pole: V3, night: V3, km: f64) -> V3 {
    let flat = sub3(night, scale3(pole, dot3(night, pole)));
    let flat = if dot3(flat, flat) > 1e-9 { unit3(flat) } else { return pole };
    let lat = (now.oval.equatorward + (0.5 - 0.5 * dot3(flat, night)) * now.oval.shift) * PI / 180.0 + 0.5 * LAST_RIBBON / km;
    each(|k| pole[k] * sin(lat) + flat[k] * cos(lat))
}
/// How far from its nearer pole a place is as their ring goes, radians from the equator, and how much of the night's side it is on.
fn lies(now: &AuroraNow, d: V3, pole: V3, night: V3) -> [f64; 2] {
    let flat = sub3(d, scale3(pole, dot3(d, pole)));
    let nightward = 0.5 + 0.5 * dot3(flat, night) / dot3(flat, flat).sqrt().max(1e-6);
    [asin(dot3(d, pole).abs().min(1.0)) - (1.0 - nightward) * now.oval.shift * PI / 180.0, nightward]
}
/// How much of them there is at a place by how far on the night's side it is.
pub(super) fn by_night(now: &AuroraNow, d: V3, pole: V3, night: V3) -> f64 {
    0.25 + 0.75 * lies(now, d, pole, night)[1]
}
/// How much of it falls on a place, 0 to 1 (`northernOn_`, the card's).
pub fn share(now: &AuroraNow, d: V3, pole: V3, night: V3, km: f64) -> f64 {
    let [lat, _] = lies(now, d, pole, night);
    let (from, wide, edge) = (now.oval.equatorward * PI / 180.0, (225.0 + 187.5 * now.activity) / km, EDGE / km);
    let to = from + LAST_RIBBON / km;
    smooth(from - wide - edge, from - wide + edge, lat) * (1.0 - smooth(to + wide - edge, to + wide + edge, lat)) * by_night(now, d, pole, night)
}
/// The way they are from a place on the whole: over it under their ring, low towards their pole or away from it beside it (`northernTo_`, the card's).
pub fn side(now: &AuroraNow, d: V3, pole: V3, night: V3, km: f64) -> V3 {
    let off = (now.oval.equatorward * PI / 180.0 - lies(now, d, pole, night)[0]) * km + 0.5 * LAST_RIBBON;
    // (Their ring is wide: overhead over most of it.)
    let off = off.signum() * (off.abs() - OVERHEAD * (0.5 * LAST_RIBBON + 225.0 + 187.5 * now.activity)).max(0.0);
    let pole = scale3(pole, if dot3(d, pole) < 0.0 { -1.0 } else { 1.0 });
    let to = sub3(pole, scale3(d, dot3(pole, d)));
    let to = if dot3(to, to) > 1e-9 { unit3(to) } else { return d };
    unit3(each(|k| d[k] * STAND + to[k] * off))
}

/// By the eye: their light on level ground, and the way they are, as the land lies (right, up, back), with their light on what faces it.
pub struct Here {
    pub level: V3,
    pub beside: [V3; 2],
}
impl Northern {
    /// A beat of it, `s` seconds on.
    pub fn beat(&mut self, h: &Hour, s: f64) {
        let goal = h.aurora.as_ref().and_then(|a| a.ring).unwrap_or([0.0; 3]);
        let (was, by) = (self.0.unwrap_or(goal), 1.0 - exp(-s / TAU));
        self.0 = Some(each(|k| was[k] + (goal[k] - was[k]) * by));
    }
    /// Given to the card, and answered for the place under the eye, as `land_light` has its own for an eye so open; `km`: its world's radius. None while they
    /// are not drawn.
    pub fn give(&self, h: &Hour, eye: &Eye, km: f64, open: f64, f: &mut Frame) -> Option<Here> {
        f.u_auroraLand = V4::new(0.0, 0.0, 0.0, 0.0);
        let (a, light) = h.aurora.as_ref().zip(self.0).filter(|_| f.u_auroraOn.x > 0.0)?;
        let much = h.clear * shown(&a.now, open);
        let light = light.map(|c| c * much);
        f.u_auroraLand = V4::new(light[0] as f32, light[1] as f32, light[2] as f32, 0.0);
        let part = share(&a.now, eye.up, a.pole, a.night, km);
        let level = light.map(|c| c * part * open / PI);
        let way = out_of(&eye.frame, side(&a.now, eye.up, a.pole, a.night, km));
        (part > 0.0).then_some(Here { level, beside: [way, level.map(|c| c * (1.0 + ROUND) / (way[1].max(0.0) + ROUND))] })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rules::light::aurora::{AuroraLight, Heights, OvalNow, aurora_on_land};
    use rules::light::lum;
    use super::super::hour::Aurora;

    fn aurora() -> Aurora {
        let light = AuroraLight { main: [1e-11, 4e-11, 1e-11], top: [1e-11, 0.0, 0.0], low: [1e-11, 0.0, 1e-11] };
        let oval = OvalNow { equatorward: 66.0, poleward: 71.0, shift: 8.0 };
        let heights = Heights { k: 1.0, floor: 80.0, base: 105.0, top: 400.0 };
        let now = AuroraNow { oval, activity: 0.5, dance: 0.0, kr: 60.0, heights, light, seed: 1 };
        Aurora { now, pole: [0.0, 1.0, 0.0], night: [1.0, 0.0, 0.0], land: [0.0; 3], sent: [0.0; 3], from: [0.0, 1.0, 0.0], sky: [0.0; 3], ring: None }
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
    }    /// And the way they are from there is that of their light as it falls, by their ring, over it and past it.
    #[test]
    fn they_stand_where_their_ring_is() {
        let (a, km) = (aurora(), 6371.0);
        for lat in [61.0, 63.0, 65.0, 67.6, 70.0, 73.0, 75.0] {
            let d = [cos(lat * PI / 180.0), sin(lat * PI / 180.0), 0.0];
            let (ours, theirs) = (side(&a.now, d, a.pole, a.night, km), aurora_on_land(&a.now, d, a.pole, a.night, km).from);
            println!("{lat}: {:.2} up for {:.2}, {:.3} of it the same way", dot3(ours, d), dot3(theirs, d), dot3(ours, theirs));
            assert!(dot3(ours, theirs) > 0.8, "at {lat} degrees");
        }
        let south = side(&a.now, [cos(1.1), -sin(1.1), 0.0], a.pole, a.night, km);
        assert!(south[1] < -0.5 && south[0] < cos(1.1), "in the south towards the south's: {south:?}");
    }
}
