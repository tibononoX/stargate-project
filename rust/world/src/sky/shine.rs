//! Planetshine on what flies: the light its world's sunlit side sends up to it, and that of any other body it is near (docs/rust-plan/15-the-new-light, part 12, G5c).
use base::sums::exp;
pub use rules::heavens::ShineTold;
use rules::heavens::{Round, Shine, albedo_of, sun_on_moon};
use rules::light::air::AirLayers;
use rules::light::sky_light::{SKY_LIGHT, SkyLight};
use rules::light::{V3, each};
use rules::vec3::{dot3, length3, scale3, sub3, unit3};

use super::edge::told_from;
use super::hour::Hour;
use super::light::LandLight;
use super::{Eye, Sky};
use crate::map::place::Placed;
use crate::patch::{on_map, to_map};

/// The way of the world's map for a way of its land's at the gate (`patch::to_map`).
pub(super) fn map_turn(gate: &Placed) -> [f64; 9] {
    to_map(gate)
}

/// From so high on, m, by degrees, it is no more the land under it that lights it but its whole world in view, its air and its clouds over it: as thick as an air's lower half is.
const LAND: f64 = 8000.0;
/// A body so near lights what flies by it, its radii from its middle.
const NEAR: f64 = 30.0;
/// How low a sun its air still lights a place by, a sine; how finely its light by its height is told.
const DUSK: f64 = -0.35;
const STEPS: usize = 81;

/// How bright a place of a world is by its sun's height there, beside a sun over its head, its last light's colours by its own air: `STEPS` ways down through all of that air, worked out
/// again only once the air, or the light it gives a place, is no longer what it was made of (every frame, it was some 3 % of the window's thread to whoever flies).
pub struct ByHeight {
    of: (AirLayers, bool),
    /// The sky's light on the ground, as it was: what `SkyLight::on` reads so low.
    lit: Vec<V3>,
    all: [V3; STEPS],
}
impl ByHeight {
    fn new(sky: &Sky, table: &SkyLight) -> ByHeight {
        let level = |sine: f64| {
            let (sun, light) = (sky.turns.on_land(sky.air_now(), 0.0, sine, sky.dry), table.on(0.0, sine));
            each(|c| sun[c] * sine.max(0.0) + light[c])
        };
        let noon = level(1.0);
        let step = (1.0 - DUSK) / (STEPS - 1) as f64;
        let all: [V3; STEPS] = core::array::from_fn(|k| {
            let its = level(DUSK + step * k as f64);
            each(|c| its[c] / noon[c].max(1e-9))
        });
        ByHeight { of: (*sky.air_now(), sky.dry), lit: low(table).to_vec(), all }
    }
    /// Whether it is this sky's still.
    fn is(&self, sky: &Sky, table: &SkyLight) -> bool {
        self.of == (*sky.air_now(), sky.dry) && self.lit == low(table)
    }
    fn at(&self, sine: f64) -> V3 {
        let at = (sine - DUSK) / ((1.0 - DUSK) / (STEPS - 1) as f64);
        if at < 0.0 {
            return [0.0; 3];
        }
        let k = (at as usize).min(STEPS - 2);
        let a = (at - k as f64).min(1.0);
        each(|c| self.all[k][c] * (1.0 - a) + self.all[k + 1][c] * a)
    }
}
/// Its two lowest rows.
fn low(table: &SkyLight) -> &[V3] {
    &table.values[..(2 * SKY_LIGHT[0]).min(table.values.len())]
}

impl Sky {
    /// What comes up to what flies where the eye is, for an eye so `open`, its way as the land lies there: from the land under it (`land`, that reflects `around`) near
    /// the ground, from all of its world's lit side in view high up, and from what other body it is near out in space.
    pub fn shine(&self, h: &Hour, eye: &Eye, (table, kept): (&SkyLight, &mut Option<ByHeight>), land: &LandLight, around: V3, open: f64) -> ShineTold {
        let (_, frame) = eye.sky_from(self.radius);
        let up = eye.up;
        let near = Shine::of_ground(frame[1], land.off_the_ground(around));
        let high = 1.0 - exp(-eye.y.max(0.0) / LAND);
        let mut all = near.times(1.0 - high);
        if high > 1e-3 {
            let k = open / std::f64::consts::PI;
            if !kept.as_ref().is_some_and(|b| b.is(self, table)) {
                *kept = None;
            }
            let by = &*kept.get_or_insert_with(|| ByHeight::new(self, table));
            let there = |sine: f64| by.at(sine);
            let suns = |n: V3| {
                let main = there(dot3(n, h.heavens.sun));
                h.suns.iter().fold(main, |sum, s| {
                    let its = there(dot3(n, s.way));
                    each(|c| sum[c] + its[c] * s.at_home[c])
                })
            };
            let gives = |n: V3| {
                let (its, back) = (suns(n), self.by_place.at(on_map(&self.on_map, n)));
                each(|c| k * h.star[c] * its[c] * back[c])
            };
            all = all.with(&Shine::of_ball(1.0 + eye.y / self.radius, up, h.heavens.sun, gives).times(high));
            // (On the ground, and in its air, they are of the sky's lights: `Sky::land_light`.)
            let space = told_from(eye.y);
            if space > 0.0 && eye.aloft.is_some() {
                all = self.others(h, scale3(up, self.radius + eye.y), k).fold(all, |sum, s| sum.with(&s.times(space)));
            }
        }
        let told = all.told(frame[1].map(|c| -c));
        ShineTold { way: frame.map(|a| dot3(a, told.way)), ..told }
    }
    /// Its moons, the giant it goes round and the other planets, those near `at` (from the world's middle, m).
    fn others<'a>(&'a self, h: &'a Hour, at: V3, k: f64) -> impl Iterator<Item = Shine> + 'a {
        let sky = &h.heavens;
        let moons = sky.moons_of(Round::Home).map(|m| {
            let lit = sun_on_moon(m.at, m.radius, sky.sun, sky.sun_radius, self.radius);
            (m.at, m.radius, sky.sun, [albedo_of(m.surface) * lit; 3])
        });
        let giant = sky.giant.zip(self.system.giant.as_ref()).map(|(g, of)| (g.at, of.radius, sky.sun, of.face.mean));
        let planets = sky.planets.iter().filter_map(|p| {
            let n = self.neighbours.iter().find(|n| n.index == p.index)?;
            Some((scale3(p.way, p.far), p.radius, p.sun, n.reflects.map(|c| c * p.light)))
        });
        moons.chain(giant).chain(planets).filter_map(move |(its, radius, sun, back)| {
            let off = sub3(at, its);
            let far = length3(off) / radius;
            // (By degrees as one comes near.)
            let comes = 1.0 - base::sums::smooth(0.5 * NEAR, NEAR, far);
            (comes > 0.0).then(|| {
                Shine::of_ball(far, unit3(off), sun, |n| {
                    let lit = dot3(n, sun).max(0.0) * k * comes;
                    each(|c| lit * h.star[c] * back[c])
                })
            })
        })
    }
}
