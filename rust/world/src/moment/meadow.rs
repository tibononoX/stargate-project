//! What the grass is told each beat: the climate at its own chart's middle (its summer there, its rain, how much colder a metre up, its dry
//! edge), which its tufts read their ground's by, read again each time that chart is laid anew (every 6 km: `Under::grass`); how much colder than its summer it is there now; the wind. (Who walks in it, and where they went: `trodden`.)
use base::num::{V2, V4};

use crate::given::Frame;
use crate::map::ways::{V3, dot};
use crate::weather::pushes;
use super::place::Chart;
use crate::worlds::{Ground, Placed, Squares};

/// The wind what grows is moved by and the ear hears (`weather::wind_at`), on a chart: the way it blows to, a unit; m/s over open ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blows {
    pub to: [f64; 2],
    pub speed: f64,
}
/// How far into its summer (1) or its winter (-1) a way on the planet is, its north pole's way `pole`: the planet's season in the north, the other way round in the
/// south. (Told by where the gate stands, far from it in the other half grass was green on the snow, 2026-12-26.)
fn season_at(pole: V3, way: V3, season: f32) -> f32 {
    let up: f64 = (0..3).map(|k| pole[k] * way[k]).sum();
    let north = base::sums::smooth(-0.05, 0.05, up) as f32;
    north * season - (1.0 - north) * season
}
impl Default for Blows {
    fn default() -> Blows {
        Blows { to: [1.0, 0.0], speed: 6.0 }
    }
}
impl Blows {
    /// Of a wind there, m/s in its map's frame.
    fn of(place: &Placed, chart: &Chart, middle: V3, wind: V3) -> Blows {
        let to = place.globe.from_map(wind);
        let speed = base::sums::length(wind);
        let [right, _, back] = chart.frame(middle);
        let [x, z] = [dot(to, right), dot(to, back)];
        let l = base::sums::length([x, z]);
        if l < 1e-6 { Blows { speed, ..Blows::default() } } else { Blows { to: [x / l, z / l], speed } }
    }
    /// Its gusts at a place on the chart, for who hears them: how many fronts along it is (as the grass's and the trees' shaders have it). `now`, `by`: as
    /// `Meadow::give` is told them.
    pub fn fronts(&self, at: [f64; 2], now: f64, by: [f64; 2]) -> f64 {
        let along = (at[0] - by[0]) * self.to[0] + (at[1] - by[1]) * self.to[1];
        along * 0.045 - (now % 100_000.0) * 0.16
    }
}
/// The sun leaning so much further, its wind is read again: not before, since its gusts, counted from the chart's middle, start anew as it turns.
const LEANS: f64 = 1.0 / 32.0;
/// Nor as a storm goes by, but once it has turned so far (the cosine of some 15°), and then in a lull: it falls away and comes up again from there, so many s each, none of its gusts
/// seen to leap.
const VEERS: f64 = 0.966;
const LULL: f64 = 2.0;

/// The climate where the grass's own chart has its middle, read once its ground's squares are there: its summer as it would be at the gate's
/// ground's height, its rain, its dry edge, half its year's swing; and where it was read. (Before 2026-12-22 the gate's alone, read once: far
/// from the gate grass grew by the gate's summer and season, BUGS.md.)
#[derive(Default)]
pub struct Meadow {
    climate: Option<[f32; 4]>,
    at: Option<V3>,
    /// Its wind there, and what it was read for: the chart's middle, how far its sun leaned.
    blows: Blows,
    blown: Option<(V3, f64)>,
    /// What always blows there, m/s in its map's frame; how far it has fallen away for a lull, 0 to 1; when it was last asked, s.
    always: V3,
    lull: f64,
    asked: f64,
}
impl Meadow {
    /// The wind at the grass's chart's middle, what always blows there and what its weather brings (`storm`), its way held while that and the season stay: turned as one went, its
    /// gusts would run back and forth. `now`: what is played, s.
    pub fn wind(&mut self, (place, chart): (&Placed, &Chart), middle: V3, (lean, storm): (f64, V3), now: f64) {
        let lean = (lean / LEANS).round() * LEANS;
        let anew = self.blown != Some((middle, lean));
        if anew {
            let w = place.wind(place.globe.to_map(middle), lean);
            (self.always, self.blown) = (w.to.map(|c| c * w.speed), Some((middle, lean)));
        }
        let wanted = Blows::of(place, chart, middle, core::array::from_fn(|k| self.always[k] + storm[k]));
        let gone = now - self.asked;
        self.asked = now;
        self.veer(wanted, anew, gone);
    }
    /// On to another wind, `gone` s later: at once where all is laid anew, or as nobody sees it turn (no time gone by, or too much).
    fn veer(&mut self, wanted: Blows, anew: bool, gone: f64) {
        let held = self.blows.to;
        let turned = held[0] * wanted.to[0] + held[1] * wanted.to[1] < VEERS;
        if anew || !(1e-6..LULL).contains(&gone) {
            (self.blows, self.lull) = (wanted, 0.0);
            return;
        }
        self.lull = (self.lull + if turned { gone } else { -gone } / LULL).clamp(0.0, 1.0);
        let to = if self.lull >= 1.0 { wanted.to } else { held };
        self.blows = Blows { to, speed: wanted.speed * (1.0 - 0.9 * base::sums::smooth(0.0, 1.0, self.lull)) };
    }
    pub fn blows(&self) -> Blows {
        self.blows
    }
    /// The climate at `middle` (a way on the planet: the grass's chart's middle) read, if it is not yet and its squares are there; the last one's
    /// kept till then. (The reader then holds those squares: whoever reads elsewhere after holds its own again.)
    pub fn read(&mut self, reader: &mut Ground, place: &Placed, squares: &Squares, middle: V3) {
        if self.at != Some(middle) && reader.hold(place, middle, |k| squares.get(k)) {
            let h = reader.here(place, middle);
            // (Its tufts' summer is this less so much a metre over the gate's ground: told so, as it would be there.)
            let level = place.globe.land[2] as f32 * h.bed as f32;
            self.climate = Some([h.summer + level, h.rain, 0.02 * (h.summer - h.half) + h.term, h.half]);
            self.at = Some(middle);
        }
    }
    /// `now`: what is played, s (`When::played`); `by`: how far the grass's places are moved from its own chart onto the chart now (`Under::grass`).
    pub fn give(&self, place: &Placed, now: f64, by: [f64; 2], f: &mut Frame) {
        let [summer, rain, dry, half] = self.climate.unwrap_or([20.0, 1.2, 0.54, 10.0]);
        f.u_here = V4::new(summer, rain, place.globe.land[2] as f32, dry);
        // (How much colder than its summer the chart's middle is now: half its swing, by its half of the planet's season.)
        let pole = place.globe.from_map(place.mapped.map.sunward.unwrap_or([0.0, 1.0, 0.0]));
        f.u_drop = half * (1.0 - season_at(pole, self.at.unwrap_or([0.0, 1.0, 0.0]), f.u_season));
        let [x, z] = self.blows.to.map(|c| c as f32);
        f.u_wind = V4::new(x, z, pushes(self.blows.speed) as f32, (now % 100_000.0) as f32);
        // (Its tufts' chances and its gusts read by where they are on the grass's own chart, the chart now moving or not: today's look.ts u_unrolled.)
        f.u_unrolled = V2::new(-by[0] as f32, -by[1] as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A storm's wind comes up as it is told; it turns only in a lull, and is as strong again after.
    #[test]
    fn the_wind_veers_in_a_lull() {
        let mut m = Meadow { blows: Blows { to: [1.0, 0.0], speed: 6.0 }, ..Meadow::default() };
        m.veer(Blows { to: [0.99, 0.141], speed: 9.0 }, false, 0.02);
        assert_eq!(m.blows, Blows { to: [1.0, 0.0], speed: 9.0 });
        let storm = Blows { to: [0.0, 1.0], speed: 20.0 };
        let (mut before, mut turned_at) = (m.blows, None);
        for _ in 0..400 {
            m.veer(storm, false, 0.02);
            if m.blows.to != before.to {
                assert!(turned_at.is_none(), "it turned twice");
                turned_at = Some(m.blows.speed);
            } else {
                assert!((m.blows.speed - before.speed).abs() < 12.0, "{before:?} to {:?}", m.blows);
            }
            before = m.blows;
        }
        assert!(turned_at.unwrap() < 2.5, "it turned at {turned_at:?} m/s");
        assert_eq!(m.blows, storm);
    }
    /// Grass has the season of where it stands, not of where the gate does.
    #[test]
    fn each_half_of_the_planet_has_its_own_season() {
        let pole = [0.0, -0.6, 0.8];
        assert!((season_at(pole, pole, 1.0) - 1.0).abs() < 1e-6);
        assert!((season_at(pole, pole.map(|v| -v), 1.0) + 1.0).abs() < 1e-6);
        assert!(season_at(pole, [1.0, 0.0, 0.0], 1.0).abs() < 1e-6, "none on its equator");
    }
}
