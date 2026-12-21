//! What the grass is told each beat: the climate at the chart's middle (its summer there, its rain, how much colder a metre up, its dry edge),
//! which its tufts read their ground's by; how much colder than its summer it is there now; the wind; who walks in it.
use base::num::{V2, V3 as Three, V4};

use super::View;
use super::place::At;
use crate::given::Frame;
use crate::worlds::{Ground, Placed, Squares};

/// The wind while a world has no weather of its own yet (plan, phase 7): its way on the chart, and how hard it blows (today's lightest: 0.12 still,
/// 0.9 a gale).
const WIND: [f32; 3] = [1.0, 0.0, 0.2];
/// Where nobody is: who walks, while flying; the ship parked by the gate, which this game has not yet.
const NOWHERE: f32 = 1e6;

/// The gate's own climate, read once its ground's squares are there: its summer, its rain, its dry edge, half its year's swing.
#[derive(Default)]
pub struct Meadow(Option<[f32; 4]>);
impl Meadow {
    /// The gate's climate read, if it is not yet and its squares are there. (The reader then holds the gate's squares: whoever reads elsewhere after
    /// holds its own again.)
    pub fn read(&mut self, reader: &mut Ground, place: &Placed, squares: &Squares) {
        let gate = [0.0, 1.0, 0.0];
        if self.0.is_none() && reader.hold(place, gate, |k| squares.get(k)) {
            let h = reader.here(place, gate);
            self.0 = Some([h.summer, h.rain, 0.02 * (h.summer - h.half) + h.term, h.half]);
        }
    }
    /// `now`: the world's own time, s; `under`: the ground under the eye, m over the gate's; `by`: how far the grass's places are moved from its own
    /// chart onto the chart now (`Under::grass`).
    pub fn give(&self, place: &Placed, at: &At, v: &View, (now, under): (f64, f64), by: [f64; 2], f: &mut Frame) {
        let [summer, rain, dry, half] = self.0.unwrap_or([20.0, 1.2, 0.54, 10.0]);
        f.u_here = V4::new(summer, rain, place.globe.land[2] as f32, dry);
        // (How much colder than its summer the chart's middle is now: half its swing, by its half of the planet's season.)
        let pole = place.globe.from_map(place.mapped.map.sunward.unwrap_or([0.0, 1.0, 0.0]));
        let north = base::sums::smooth(-0.05, 0.05, pole[1]) as f32;
        f.u_drop = half * (1.0 - (north * f.u_season - (1.0 - north) * f.u_season));
        f.u_wind = V4::new(WIND[0], WIND[1], WIND[2], (now % 100_000.0) as f32);
        f.u_whoAt = if v.walks { Three { x: f.u_eyeAt.x, y: under as f32, z: f.u_eyeAt.z } } else { Three { x: NOWHERE, y: NOWHERE, z: NOWHERE } };
        let _ = at;
        // (Its tufts' chances and its gusts read by where they are on the grass's own chart, the chart now moving or not: today's look.ts u_unrolled.)
        (f.u_shipAt, f.u_shipYaw) = (Three { x: NOWHERE, y: NOWHERE, z: 0.0 }, V2::new(-1.0, 0.0));
        f.u_unrolled = V2::new(-by[0] as f32, -by[1] as f32);
    }
}
