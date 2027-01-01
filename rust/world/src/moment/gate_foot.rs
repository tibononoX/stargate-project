//! The ground at the gate's foot, which its stone and the DHD's take at theirs: its colour, how high the land is drawn under its legs, what its years
//! laid on it (moss, lichens, a desert's dark skin, as on its rocks), its moss's colour. Today's `tuner/camera/glTrial.ts` `groundAtGate` and the line
//! that sets `gate.footHigh`. What stands still of it (its covers there, how far north, its land under its legs) is read once, when the gate's squares
//! are there (`GateFoot`); its colours turn with the year's tones, each beat (`foot_of`). Held to today's to the bit: `tests/gate_foot.rs`.
use base::sums::{smooth, sqrt};
use forms::gate::told::Foot;
use rules::light::V3;

use super::place::Chart;
use super::things::LIVES;
use super::cells::{drawn, drawn_apart};
use crate::given::Frame;
use crate::map::ways::dot;
use crate::numbers::covers::COVERS;
use crate::sky::Colors;
use crate::sky::light::{Lays, lays};
use crate::sky::seasons::Now;
use crate::worlds::{Ground, Here, Own, Placed, Squares};

const N: usize = COVERS.len();
/// Its legs stand so far to each side of its middle, m (today's `GATE_LEGS`).
pub const LEGS: f64 = 2.4;
/// Its water so far, m.
pub const WATER: f64 = 2.6005;
/// What lies on the rocks of each cover, 0 to 1, in `COVERS`' order: moss, lichens, a desert's varnish (today's `rocks/paint.ts` `GROWS`; the cards
/// have it in `strewn.wgsl`).
pub const GROWS: [V3; N] = [
    [0.0, 0.05, 0.0],
    [0.06, 0.6, 0.0],
    [0.34, 0.9, 0.0],
    [0.64, 0.6, 0.0],
    [0.52, 0.35, 0.0],
    [0.3, 0.5, 0.0],
    [0.08, 0.5, 0.1],
    [0.04, 0.28, 0.3],
    [0.9, 0.16, 0.0],
    [0.0, 0.04, 0.75],
    [0.0, 0.0, 0.3],
    [0.0, 0.0, 0.2],
    [0.0, 0.0, 0.1],
    [0.0, 0.0, 0.0],
    [0.0, 0.0, 0.1],
    [0.0, 0.02, 0.6],
    [0.0, 0.2, 0.0],
    [0.1, 0.9, 0.0],
    [0.0, 0.2, 0.4],
    [0.6, 0.5, 0.0],
    [0.6, 0.3, 0.0],
    [0.1, 0.5, 0.15],
    [0.5, 0.8, 0.0],
    [0.9, 0.2, 0.0],
    [0.6, 0.2, 0.0],
    [0.9, 0.2, 0.0],
    [0.9, 0.4, 0.0],
    [0.2, 0.1, 0.0],
    [0.1, 0.2, 0.0],
    [0.2, 0.3, 0.1],
    [0.0, 0.0, 0.0],
    [0.5, 0.6, 0.0],
];

/// What stands still of the gate's foot: each cover's share at the gate and how much of the north's seasons it has (today's `coversAt(0, 0, 0, 0)`);
/// the land as it is drawn under its legs, their mean, m over the gate's ground; how far its world may bear what grows on stone, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    pub shares: [f32; N],
    pub north: f64,
    pub high: f64,
    pub lives: f64,
    /// Its coldest season, °C.
    pub winter: f64,
    /// The ground there, for its warmth and its snow.
    pub here: Here,
}

/// How far a world may bear what grows on stone: all of it from `LIVES` up.
pub fn lives_of(habitability: f64) -> f64 {
    (habitability / LIVES).min(1.0)
}

/// The gate's foot now: `tones`, its covers' tones in the two halves of its year (`sky::seasons::Tones::now`, what the frame has as `u_tones`);
/// `colors`: its world's as they are written.
pub fn foot_of(stands: &Stands, tones: &Now, colors: &Colors) -> Foot {
    let north = stands.north;
    let tone = |cover: usize, t: usize, c: usize| north * f64::from(tones[cover * 3 + t][c]) + (1.0 - north) * f64::from(tones[(N + cover) * 3 + t][c]);
    let (mut foot, mut aged, mut moss) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    for (i, share) in stands.shares.iter().enumerate().filter(|(_, s)| **s > 0.0) {
        let share = f64::from(*share);
        // (The ground the land draws for its cover there, not a rock's foot's.)
        let laid = lays(COVERS[i]);
        for (c, to) in foot.iter_mut().enumerate() {
            let (soil, grass) = (tone(i, 2, c), tone(i, 0, c));
            *to += share
                * match laid {
                    Lays::Litter => 0.6 * colors.floor[c] + 0.4 * soil,
                    Lays::Grass => 0.6 * soil + 0.4 * grass,
                    Lays::Rock => colors.rock[c],
                    Lays::Snow => 0.93,
                    Lays::Soil => soil,
                };
        }
        // (Moss and lichens where anything lives; its moss the green of its grass, darker: the covers' grass tones turn with the season, moss stays green.)
        let [m, lichen, varnish] = GROWS[i];
        for (k, v) in [m * stands.lives, lichen * stands.lives, varnish].into_iter().enumerate() {
            aged[k] += share * v;
        }
        for (to, grass) in moss.iter_mut().zip(colors.grass) {
            *to += share * 0.75 * grass;
        }
    }
    Foot { foot, high: stands.high, aged, moss }
}

/// What stands still of any place a reader's squares are held round: `high`, how high it is over the gate's ground, m.
pub fn stands_at(reader: &Ground, place: &Placed, way: V3, high: f64) -> Stands {
    let (shares, here) = (reader.covers(place, way, 0.0).shares, reader.here(place, way));
    let winter = f64::from(here.summer) - 2.0 * f64::from(here.half);
    Stands { shares, north: north_at(place, way), high, lives: lives_of(place.mapped.facts.body.habitability), winter, here }
}
/// How much of the north's seasons the gate has (today's `coversAt`'s `north` at the chart's middle): by its latitude; on a world locked to its sun,
/// by how far it is from the way to that.
pub fn north_of(place: &Placed) -> f64 {
    north_at(place, [0.0, 1.0, 0.0])
}
/// The same anywhere on its world: `up`, the place's way up in the gate's land's frame (`At::up`: its north is not that frame's up, the gate's own is).
pub fn north_at(place: &Placed, up: V3) -> f64 {
    let sunward = place.mapped.map.sunward;
    let lat = dot(place.globe.from_map(sunward.unwrap_or([0.0, 1.0, 0.0])), up);
    let lat = if sunward.is_some() { -sqrt((1.0 - lat * lat).max(0.0)) * smooth(-0.1, 0.05, lat) } else { lat };
    smooth(-0.05, 0.05, lat)
}

/// The tones a frame was given (`u_tones`), as they were worked out.
pub fn tones_of(frame: &Frame) -> Now {
    let mut now = [[0.0; 3]; 2 * N * 3];
    for (to, tone) in now.iter_mut().zip(&frame.u_tones) {
        *to = [tone.v.x, tone.v.y, tone.v.z];
    }
    now
}

/// How high the land is drawn at places of the gate's own chart, as `GateFoot::high_at` has each, read on a job's thread: what creeps at a gate asks for
/// 1,548 of them, 0.35 to 0.5 s of the frame one came out of it in (2026-12-31).
pub fn highs_apart(place: &Placed, at: impl Iterator<Item = [f64; 2]>) -> Option<Vec<f64>> {
    let (mut reader, mut own, chart) = (Ground::new(place.mapped.map.size), Own::default(), Chart::default());
    at.map(|at| drawn_apart(&mut reader, &mut own, place, chart.way(at, place.globe.radius))).collect()
}

/// The gate's foot on a world: its reader of the ground (its own: the eye's holds the squares round the eye), and what it read.
pub struct GateFoot {
    reader: Ground,
    stands: Option<Stands>,
}
impl GateFoot {
    pub fn new(place: &Placed) -> GateFoot {
        GateFoot { reader: Ground::new(place.mapped.map.size), stands: None }
    }
    /// What stands still of it, read the first time the gate's squares are there; none till then.
    pub fn stands(&mut self, place: &Placed, squares: &Squares) -> Option<Stands> {
        if self.stands.is_none() {
            let gate = [0.0, 1.0, 0.0];
            if !self.reader.hold(place, gate, |k| squares.get(k)) {
                return None;
            }
            let still = stands_at(&self.reader, place, gate, 0.0);
            // (Its legs on the gate's own chart, whose x is its right.)
            let (chart, r) = (Chart::default(), place.globe.radius);
            let left = drawn(&mut self.reader, place, chart.way([-LEGS, 0.0], r), squares)?;
            let right = drawn(&mut self.reader, place, chart.way([LEGS, 0.0], r), squares)?;
            self.stands = Some(Stands { high: (left + right) / 2.0, ..still });
        }
        self.stands
    }
    /// How high the land is drawn at a place of the gate's own chart (m east and south of it), once its squares are there.
    pub fn high_at(&mut self, place: &Placed, squares: &Squares, at: [f64; 2]) -> Option<f64> {
        drawn(&mut self.reader, place, Chart::default().way(at, place.globe.radius), squares)
    }
    /// The same at a way of its planet, wherever the eye's chart is.
    pub fn high_under(&mut self, place: &Placed, squares: &Squares, way: V3) -> Option<f64> {
        drawn(&mut self.reader, place, way, squares)
    }
    /// How high the land is drawn along the gate's water, `wide` m to each side of its middle: so many heights, evenly from its left to its right.
    pub fn along<const M: usize>(&mut self, place: &Placed, squares: &Squares, wide: f64) -> Option<[f32; M]> {
        self.stands(place, squares)?;
        let mut line = [0.0; M];
        for (k, to) in line.iter_mut().enumerate() {
            *to = self.high_at(place, squares, [wide * (2.0 * k as f64 / (M - 1) as f64 - 1.0), 0.0])? as f32;
        }
        Some(line)
    }
    /// The gate's foot this beat, once its squares are there: `frame`, the moment's, given its seasons (`Over::at`); `colors`: its sky's.
    pub fn foot(&mut self, place: &Placed, squares: &Squares, frame: &Frame, colors: &Colors) -> Option<Foot> {
        let stands = self.stands(place, squares)?;
        Some(foot_of(&stands, &tones_of(frame), colors))
    }
}
