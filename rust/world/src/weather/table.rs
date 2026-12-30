//! What the weather reads of its world's climate, kept as the map worked it out: by cell, at the year's four moments (docs/rust-weather-plan/15).
use std::f64::consts::PI;

use base::num::V4;
use base::sums::{cos, sin};

use crate::given::World_;
use crate::map::climate::MOMENTS;
use crate::map::ways::{CHANNELS, V3, around, cell_around, dot, face_way};

/// A world's belts, whole: where its tropics end and its polar easterlies begin, degrees from its rain belt; -1 where it turns backwards; where that belt
/// lies over the year, degrees north, and how far it follows the sun over land and over sea; where the swirls they bend in are read.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Belts {
    pub edges: [f64; 2],
    pub turns: f64,
    pub offset: f64,
    pub follows: [f64; 2],
    pub swirls: f64,
}
impl Belts {
    /// Told to the one block all its rules read.
    pub fn give(&self, w: &mut World_) {
        let four = |v: [f64; 4]| V4::from(v.map(|v| v as f32));
        w.windBelts_ = four([self.edges[0], self.edges[1], self.turns, self.offset]);
        w.windSun_ = four([self.follows[0], self.follows[1], 0.0, self.swirls]);
    }
}
/// A cell by its seas: how much warmer or colder its sea runs than its latitude, °C; on its coast, a cold current's fog, a warm one's warmth, how much
/// the storms that pass draw from its sea, how much of its rain is theirs, how mild they make its winters.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Coasted {
    pub gyre: f32,
    pub fog: f32,
    pub warm: f32,
    pub storms: f32,
    pub stormy: f32,
    pub mild: f32,
}
pub(super) type Four = [f32; MOMENTS];
#[derive(Clone, Debug, Default)]
pub struct Table {
    /// Cells a face's side.
    pub size: usize,
    pub belts: Belts,
    /// 1 on land.
    pub land: Vec<f32>,
    /// How much of what lies within some two cells is land: what its clouds go by, which no coast cuts off.
    pub inland: Vec<f32>,
    /// °C; m a year; what its sun and air could dry up, m a year.
    pub warmth: Vec<Four>,
    pub rain: Vec<Four>,
    pub dries: Vec<Four>,
    /// How far it lies from its rain belt, degrees north (on a world locked to its sun, how high that stands).
    pub band: Vec<Four>,
    /// How far its sea is up its wind, km (0 at sea).
    pub windward: Vec<Four>,
    /// Köppen's (`map::climate::Koppen`, `SEA`).
    pub class: Vec<u8>,
    pub coast: Vec<Coasted>,
    /// How its land rises over a cell or two, m a m east and north.
    pub rises: Vec<[f32; 2]>,
}
impl Table {
    /// Its year as the map has it at the last, which cools the ground it raises and smooths its rain a little: four numbers a cell, its warmth the second,
    /// its rain the third.
    pub fn as_mapped(mut self, cells: &[f32], radius_km: f64) -> Table {
        let mean = |v: &Four| v.iter().sum::<f32>() / MOMENTS as f32;
        for (c, of) in cells.chunks_exact(CHANNELS).enumerate() {
            let warmer = of[1] - mean(&self.warmth[c]);
            self.warmth[c].iter_mut().for_each(|v| *v += warmer);
            let falls = self.rain[c].map(|v| v.max(0.0));
            let was = mean(&falls);
            self.rain[c] = if was > 1e-4 { falls.map(|v| v * (of[2] / was)) } else { [of[2]; MOMENTS] };
        }
        self.rises = (0..self.land.len()).map(|c| rise(self.size, cells, c, radius_km * 1000.0)).collect();
        self
    }
    /// `inland`, from its land: each cell made the mean of itself and those beside it, a few times over.
    pub fn with_coasts(mut self) -> Table {
        let n = self.size;
        self.inland.clone_from(&self.land);
        for _ in 0..4 {
            let was = self.inland.clone();
            for (c, v) in self.inland.iter_mut().enumerate() {
                let (i, j, f) = ((c % n) as i32, (c / n % n) as i32, c / n / n);
                let beside = [(-1, 0), (1, 0), (0, -1), (0, 1)].map(|(x, y)| was[cell_around(f, i + x, j + y, n)]);
                *v = 0.2 * (was[c] + beside.iter().sum::<f32>());
            }
        }
        self
    }
    /// How much of it is land the way `d` (its map's frame), 0 to 1, between its cells.
    pub fn land_at(&self, d: V3) -> f64 {
        around(self.size, d).mix(|c| f64::from(self.land[c]))
    }
}

/// How a cell's land rises by those beside it, m a m east and north; its sea lies flat.
fn rise(n: usize, cells: &[f32], c: usize, radius: f64) -> [f32; 2] {
    let (i, j, f) = (c % n, c / n % n, c / n / n);
    let way = |c: usize| face_way(c / n / n, ((c % n) as f64 + 0.5) / n as f64, ((c / n % n) as f64 + 0.5) / n as f64);
    let d = way(c);
    let l = base::sums::far(d[0], d[2]).max(1e-9);
    let east = [d[2] / l, 0.0, -d[0] / l];
    let north = crate::map::ways::cross(d, east);
    // (The plane that fits the eight round it best.)
    let (mut m, mut v) = ([0.0f64; 3], [0.0f64; 2]);
    let high = |c: usize| f64::from(cells[c * CHANNELS]).max(0.0);
    for (x, y) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
        let to = cell_around(f, i as i32 + x, j as i32 + y, n);
        let [a, b] = [east, north].map(|w| dot(way(to), w) * radius);
        let h = high(to) - high(c);
        m = [m[0] + a * a, m[1] + a * b, m[2] + b * b];
        v = [v[0] + a * h, v[1] + b * h];
    }
    let whole = (m[0] * m[2] - m[1] * m[1]).max(1.0);
    [(m[2] * v[0] - m[1] * v[1]) / whole, (m[0] * v[1] - m[1] * v[0]) / whole].map(|v| v as f32)
}

/// How far into the year, a share of it, the season a moment stands for has its middle after that moment: some 25 days of the Earth's.
pub const LATE: f64 = 25.0 / 365.25;
/// What a three months' mean leaves of a wave once a year, and of one twice a year.
const LEFT: [f64; 2] = [0.900_316_316_157_106, 0.636_619_772_367_581_3];
/// What falls or dries at a phase of the year, of four seasons' means: never under nought, its year's sum kept whole and most of each season's; eased from the middle of one season
/// to the next one's.
pub fn falls_in(four: Four, phase: f64) -> f64 {
    let at = (phase - 0.25 - LATE).rem_euclid(1.0) * MOMENTS as f64;
    let (k, u) = (at as usize % MOMENTS, at - at.floor());
    let [a, b] = [k, (k + 1) % MOMENTS].map(|k| f64::from(four[k]).max(0.0));
    a + (b - a) * u * u * (3.0 - 2.0 * u)
}
/// A number that four seasons' means are told of, at a phase of the year (0 the north's spring equinox): the smooth wave whose seasons have those means.
pub fn in_season(four: Four, phase: f64) -> f64 {
    let v = four.map(f64::from);
    let mean = (v[0] + v[1] + v[2] + v[3]) / 4.0;
    let once = [(v[0] - v[2]) / 2.0 / LEFT[0], (v[1] - v[3]) / 2.0 / LEFT[0]];
    let twice = (v[0] - v[1] + v[2] - v[3]) / 4.0 / LEFT[1];
    // (The first moment is the north's summer solstice.)
    let a = 2.0 * PI * (phase - 0.25 - LATE);
    mean + once[0] * cos(a) + once[1] * sin(a) + twice * cos(2.0 * a)
}
