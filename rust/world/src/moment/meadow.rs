//! What the grass is told each beat: the climate at its own chart's middle (its summer there, its rain, how much colder a metre up, its dry
//! edge), which its tufts read their ground's by, read again each time that chart is laid anew (every 6 km: `Under::grass`); how much colder than its summer it is there now; the wind. (Who walks in it, and where they went: `trodden`.)
use base::num::{V2, V3 as Three, V4};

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
    fn of(place: &Placed, chart: &Chart, middle: V3, lean: f64) -> Blows {
        let w = place.wind(place.globe.to_map(middle), lean);
        let to = place.globe.from_map(w.to);
        let [right, _, back] = chart.frame(middle);
        let [x, z] = [dot(to, right), dot(to, back)];
        let l = base::sums::length([x, z]);
        if l < 1e-6 { Blows { speed: w.speed, ..Blows::default() } } else { Blows { to: [x / l, z / l], speed: w.speed } }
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
/// Where nobody is: the ship landed by the gate, where there is none.
const NOWHERE: f32 = 1e6;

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
}
impl Meadow {
    /// The wind at the grass's chart's middle, held while that and the season stay: turned as one went, its gusts would run back and forth.
    pub fn wind(&mut self, place: &Placed, chart: &Chart, middle: V3, lean: f64) {
        let lean = (lean / LEANS).round() * LEANS;
        if self.blown != Some((middle, lean)) {
            (self.blows, self.blown) = (Blows::of(place, chart, middle, lean), Some((middle, lean)));
        }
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
    /// `now`: what is played, s (`When::played`); `by`: how far the grass's places are moved from its own chart onto the chart now (`Under::grass`);
    /// `landed`: where the Tel'tak stands on it, and the cosine and sine of how it is turned.
    pub fn give(&self, place: &Placed, now: f64, (by, landed): ([f64; 2], Option<[[f64; 2]; 2]>), f: &mut Frame) {
        let [summer, rain, dry, half] = self.climate.unwrap_or([20.0, 1.2, 0.54, 10.0]);
        f.u_here = V4::new(summer, rain, place.globe.land[2] as f32, dry);
        // (How much colder than its summer the chart's middle is now: half its swing, by its half of the planet's season.)
        let pole = place.globe.from_map(place.mapped.map.sunward.unwrap_or([0.0, 1.0, 0.0]));
        f.u_drop = half * (1.0 - season_at(pole, self.at.unwrap_or([0.0, 1.0, 0.0]), f.u_season));
        let [x, z] = self.blows.to.map(|c| c as f32);
        f.u_wind = V4::new(x, z, pushes(self.blows.speed) as f32, (now % 100_000.0) as f32);
        // (Its tufts' chances and its gusts read by where they are on the grass's own chart, the chart now moving or not: today's look.ts u_unrolled.)
        let [[x, y], [c, s]] = landed.map_or([[NOWHERE; 2], [-1.0, 0.0]], |l| l.map(|p| p.map(|v| v as f32)));
        (f.u_shipAt, f.u_shipYaw) = (Three { x, y, z: 0.0 }, V2::new(c, s));
        f.u_unrolled = V2::new(-by[0] as f32, -by[1] as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Grass has the season of where it stands, not of where the gate does.
    #[test]
    fn each_half_of_the_planet_has_its_own_season() {
        let pole = [0.0, -0.6, 0.8];
        assert!((season_at(pole, pole, 1.0) - 1.0).abs() < 1e-6);
        assert!((season_at(pole, pole.map(|v| -v), 1.0) + 1.0).abs() < 1e-6);
        assert!(season_at(pole, [1.0, 0.0, 0.0], 1.0).abs() < 1e-6, "none on its equator");
    }
}
