//! The Earth as it is, coarse, from `tests/given/earth` (made by scripts/earth: their sources there): its heights and its land every half degree, its
//! Köppen-Geiger classes of 1991 to 2020 every half degree, its seasons' warmth and rain every degree; read onto a map's cells.

use std::path::{Path, PathBuf};

use base::sums;
use world::map::ways::{Grid, RAD, V3, cell_of};

/// Its land's grids, half a degree a pixel; its climate's, a degree.
pub const FINE: (usize, usize) = (720, 360);
pub const COARSE: (usize, usize) = (360, 180);
/// Numbers a pixel of `seasons.i16`: the warmth of December to February, March to May, June to August, September to November (tenths of °C), of its
/// warmest and coldest months; the rain of the same seasons, mm a month.
const SEASONS: usize = 10;
/// What `seasons.i16` holds where it has nothing (the sea).
const NOTHING: i16 = i16::MIN;

pub fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/given/earth")
}

/// A pixel's middle, of a grid so wide and high whose first row is the northmost and first column at 180° west.
pub fn way_of(i: usize, j: usize, (wide, high): (usize, usize)) -> V3 {
    let lat = (90.0 - ((j as f64 + 0.5) * 180.0) / high as f64) * RAD;
    let lon = (-180.0 + ((i as f64 + 0.5) * 360.0) / wide as f64) * RAD;
    [sums::cos(lat) * sums::sin(lon), sums::sin(lat), sums::cos(lat) * sums::cos(lon)]
}
/// A way's latitude and longitude, degrees: north up its axis, east as its winds have it.
pub fn lat_lon(d: V3) -> (f64, f64) {
    (sums::asin(d[1].min(1.0).max(-1.0)) / RAD, sums::atan2(d[0], d[2]) / RAD)
}
/// The pixel a way is in.
pub fn pixel_of(d: V3, (wide, high): (usize, usize)) -> usize {
    let (lat, lon) = lat_lon(d);
    let j = (((90.0 - lat) / 180.0) * high as f64).max(0.0) as usize;
    let i = (((lon + 180.0) / 360.0) * wide as f64).max(0.0) as usize;
    j.min(high - 1) * wide + i.min(wide - 1)
}

/// A place's seasons as the map's four moments have them (June, September, December, March): their warmth, °C; its warmest and coldest months; their
/// rain, m a year.
#[derive(Clone, Copy, Debug)]
pub struct Seasons {
    pub warmth: [f64; 4],
    pub warmest: f64,
    pub coldest: f64,
    pub rain: [f64; 4],
}
impl Seasons {
    pub fn year(&self) -> f64 {
        self.warmth.iter().sum::<f64>() / 4.0
    }
    pub fn rain(&self) -> f64 {
        self.rain.iter().sum::<f64>() / 4.0
    }
}

/// The Earth's, each cell's: how high it stands over the sea (m, under it where it is sea); how much of it is land; its class (Beck's number, 0 none);
/// its seasons, where it has any.
pub struct Earth {
    pub above: Vec<f32>,
    pub land: Vec<f64>,
    pub koppen: Vec<u8>,
    pub seasons: Vec<Option<Seasons>>,
}

fn read(name: &str) -> Option<Vec<u8>> {
    std::fs::read(folder().join(name)).ok()
}
fn shorts(bytes: &[u8]) -> Vec<i16> {
    bytes.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect()
}

/// Each pixel of a fine grid onto the cell it is in, by its share of the sphere; a cell none falls in takes the pixel at its middle.
fn onto(grid: &Grid, each: &mut dyn FnMut(usize, usize, f64)) {
    let (wide, high) = FINE;
    let mut met = vec![false; grid.len()];
    for j in 0..high {
        for i in 0..wide {
            let d = way_of(i, j, FINE);
            let c = cell_of(d, grid.size);
            met[c] = true;
            each(c, j * wide + i, sums::cos(sums::asin(d[1])));
        }
    }
    for (c, _) in met.iter().enumerate().filter(|(_, m)| !**m) {
        each(c, pixel_of(grid.ways[c], FINE), 1.0);
    }
}

/// The Earth onto a map's cells: a cell is land where half of it is; its height its land's mean, or its sea's.
pub fn earth(grid: &Grid) -> Option<Earth> {
    let (heights, land, classes, seasons) = (shorts(&read("heights.i16")?), read("land.u8")?, read("koppen.u8")?, shorts(&read("seasons.i16")?));
    let n = grid.len();
    let (mut weight, mut dry, mut high, mut low) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let mut votes = vec![[0.0f64; 31]; n];
    onto(grid, &mut |c, p, w| {
        let (share, h) = (f64::from(land[p]) / 200.0, f64::from(heights[p]));
        weight[c] += w;
        dry[c] += w * share;
        if share > 0.0 {
            high[c] += w * share * h
        } else {
            low[c] += w * h
        }
        votes[c][usize::from(classes[p]).min(30)] += w;
    });
    let above = (0..n)
        .map(|c| match dry[c] / weight[c] >= 0.5 {
            true => (high[c] / dry[c]).max(1.0) as f32,
            false => (low[c] / (weight[c] - dry[c]).max(1e-9)).min(-1.0) as f32,
        })
        .collect();
    let koppen = votes
        .iter()
        .map(|v| {
            let land: f64 = v[1..].iter().sum();
            let most = (1..31).fold(1, |m, k| if v[k] > v[m] { k } else { m });
            if land >= v[0] { most as u8 } else { 0 }
        })
        .collect();
    let seasons = (0..n).map(|c| seasons_at(&seasons, pixel_of(grid.ways[c], COARSE))).collect();
    Some(Earth { above, land: (0..n).map(|c| dry[c] / weight[c]).collect(), koppen, seasons })
}
/// Mars's heights over its areoid onto a map's cells, m: each cell its degree's (`tests/given/mars`, MOLA's, by scripts/earth/coarse.mjs).
pub fn mars(grid: &Grid) -> Option<Vec<f32>> {
    let heights = shorts(&std::fs::read(folder().with_file_name("mars").join("heights.i16")).ok()?);
    Some((0..grid.len()).map(|c| f32::from(heights[pixel_of(grid.ways[c], COARSE)])).collect())
}
fn seasons_at(all: &[i16], p: usize) -> Option<Seasons> {
    let v = &all[p * SEASONS..(p + 1) * SEASONS];
    if v.contains(&NOTHING) {
        return None;
    }
    let t = |k: usize| f64::from(v[k]) / 10.0;
    // (A month's mm as the map's rain, m a year.)
    let r = |k: usize| (f64::from(v[k]) * 12.0) / 1000.0;
    Some(Seasons { warmth: [t(2), t(3), t(0), t(1)], warmest: t(4), coldest: t(5), rain: [r(8), r(9), r(6), r(7)] })
}

/// Beck's classes (1 to 30: Af, Am, Aw, BWh, BWk, BSh, BSk, Csa, Csb, Csc, Cwa, Cwb, Cwc, Cfa, Cfb, Cfc, Dsa to Dsd, Dwa to Dwd, Dfa to Dfd, ET, EF)
/// as the map's (`Koppen`'s order): its summer-dry and winter-dry temperate ones each one, Cfc with Cfb, its continental ones by their summers.
pub fn ours_of(beck: u8) -> Option<u8> {
    Some(match beck {
        1..=7 => beck - 1,
        8..=10 => 7,
        11..=13 => 8,
        14 => 9,
        15 | 16 => 10,
        17..=28 => 11 + u8::from((beck - 17) % 4 >= 2),
        29 => 13,
        30 => 14,
        _ => return None,
    })
}
/// A class's main letter: A, B, C, D, E as 0 to 4.
pub fn letter(ours: u8) -> usize {
    match ours {
        0..=2 => 0,
        3..=6 => 1,
        7..=10 => 2,
        11 | 12 => 3,
        _ => 4,
    }
}
