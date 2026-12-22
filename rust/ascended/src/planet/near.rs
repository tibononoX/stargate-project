//! The Planet Viewer's planet nearer (docs/ascended-editor-plan/05-the-planet-viewer.md, AV2): once the view rests, a picture of what is in it at
//! the finest level its pixels show, from the map's own finer tiles (`Mapped::tile`, `world::tiles::make`: 64 by 64 cells a tile, four levels down to some half a km
//! a cell), the plates' steps worked out again at each pixel; drawn over the step's whole picture while the view stays as it was.
use std::collections::HashMap;
use std::sync::Arc;

use egui::{Pos2, Rect};
use world::map::WET;
use world::map::ways::{V3, aside, cell_of, way_face};
use world::tiles::{Lists, SIDE, TILE, TileKey, TileNumbers, cell_km, finest, level_size};
use world::worlds::Mapped;

use super::drawn::{Look, flat, globe, under};
use super::painted::{When, at_moment, plated};
use super::{Here, Step, coloured};

/// The tiles kept from one near picture to the next.
pub type Kept = HashMap<TileKey, Arc<TileNumbers>>;

/// The most tiles a picture reads (else a coarser level); the most kept from one picture to the next; the widest picture, pixels.
pub const MOST: usize = 96;
pub const KEPT: usize = 160;
const WIDEST: f32 = 1024.0;
/// Its rivers' colour, as its lines'.
const RIVER: [u8; 3] = [60, 150, 255];

/// What a near picture is of: its step, how it is looked at over which rectangle (points), at which moment, at which level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Asked {
    pub step: Step,
    pub look: Look,
    pub rect: Rect,
    pub when: Option<When>,
    pub level: u32,
    /// The level it was asked at (`level`: the one it was made at).
    pub wanted: u32,
    /// Its tiles' rivers painted over it.
    pub rivers: bool,
    /// Where its star stands (`Step::Lit`).
    pub star: super::lit::Star,
}
/// A near picture made: its pixels (`size`, four bytes each, none where the planet is not), the tiles made for it.
pub struct Made {
    pub asked: Asked,
    pub size: [usize; 2],
    pub rgba: Vec<u8>,
    pub tiles: Vec<(TileKey, Arc<TileNumbers>)>,
    /// How much of it is land, shallows, shelves and deeper, a level each (`Step::Coast`).
    pub shares: Vec<[f64; 4]>,
}

/// About how many km a pixel of the view is at its middle.
pub fn pixel_km(look: Look, r: Rect, radius_km: f64) -> f64 {
    if look.globe { radius_km / f64::from(globe(r, look.near).1) } else { 2.0 * std::f64::consts::PI * radius_km / f64::from(flat(r, look.near).width()) }
}
/// The finer level a look shows: the first whose cells are no wider than a pixel and a half there; none while its map's own are.
pub fn level_for(look: Look, r: Rect, radius_km: f64) -> u32 {
    let px = pixel_km(look, r, radius_km) * f64::from((r.width() / WIDEST).max(1.0));
    (0..=finest(radius_km)).find(|l| cell_km(*l, radius_km) <= 1.5 * px).unwrap_or(finest(radius_km))
}

/// The tile a way is in at a level, and where in its level's face (cells).
pub fn key_of(d: V3, level: u32, radius_km: f64) -> (TileKey, f64, f64) {
    let (face, s, t) = way_face(aside(d, radius_km));
    let g = level_size(level);
    let (x, y) = (s * f64::from(g), t * f64::from(g));
    let tile = |v: f64| ((v / f64::from(TILE)) as u32).min(g / TILE - 1);
    (TileKey { level, face: face as u32, i: tile(x), j: tile(y) }, x, y)
}
/// A tile's number there, between its cells, in this tile and its border (`tiles::finest`'s read).
pub fn read(key: &TileKey, (x, y): (f64, f64), values: &[f32], k: usize) -> f64 {
    let on = |v: f64, tile: u32| (v - f64::from(tile * TILE) + 0.5).max(0.0).min(SIDE as f64 - 1.001);
    let (u, v) = (on(x, key.i), on(y, key.j));
    let (a, b) = (u as usize, v as usize);
    let (fu, fv) = (u - a as f64, v - b as f64);
    let h = |i: usize, j: usize| f64::from(values[(j * SIDE + i) * 4 + k]);
    (h(a, b) * (1.0 - fu) + h(a + 1, b) * fu) * (1.0 - fv) + (h(a, b + 1) * (1.0 - fu) + h(a + 1, b + 1) * fu) * fv
}

/// The pixels a near picture of `r` has: as many as its points, at most `WIDEST` across.
pub fn size_of(r: Rect) -> [usize; 2] {
    let k = (WIDEST / r.width()).min(1.0);
    [((r.width() * k) as usize).max(1), ((r.height() * k) as usize).max(1)]
}

/// A near picture's size, and the way under each of its pixels, rows from its top; none where the planet is not.
pub fn ways_of(asked: &Asked, seed: u32) -> ([usize; 2], Vec<Option<V3>>) {
    let size = size_of(asked.rect);
    let at = |p: usize| {
        let (x, y) = ((p % size[0]) as f32 + 0.5, (p / size[0]) as f32 + 0.5);
        Pos2::new(asked.rect.left() + x * asked.rect.width() / size[0] as f32, asked.rect.top() + y * asked.rect.height() / size[1] as f32)
    };
    (size, (0..size[0] * size[1]).map(|p| under(seed, asked.look, asked.rect, at(p))).collect())
}

/// A near picture: the ways of its pixels, the tiles they fall in (made where not kept: at a coarser level if more than `MOST`), their colours.
pub fn near(asked: Asked, mapped: &Mapped, kept: &HashMap<TileKey, Arc<TileNumbers>>, crew: world::map::crew::Crew<'_>) -> Made {
    let (seed, radius) = (mapped.facts.seed, mapped.map.radius_km);
    let (size, ways) = ways_of(&asked, seed);
    let tiled = !matches!(asked.step, Step::Plates | Step::Meet | Step::Continents | Step::Raw);
    // (The level asked, or coarser till its tiles are no more than `MOST`.)
    let keys_at = |level: u32| {
        let mut keys: Vec<TileKey> = ways.iter().step_by(7).flatten().map(|d| key_of(*d, level, radius).0).collect();
        keys.sort_by_key(|k| (k.face, k.i, k.j));
        keys.dedup();
        keys
    };
    let level = (1..=asked.level.max(1)).rev().find(|l| *l == 1 || keys_at(*l).len() <= MOST).unwrap_or(1);
    let mut keys = if tiled { keys_at(level) } else { Vec::new() };
    // (More than `MOST` even at its first finer level: its map's own cells are shown.)
    if keys.len() > MOST {
        return Made { asked: Asked { level: 0, ..asked }, size: [1, 1], rgba: vec![0; 4], tiles: Vec::new(), shares: Vec::new() };
    }
    super::levels::also(asked.step, level).for_each(|l| keys.extend(keys_at(l)));
    let wanted: Vec<TileKey> = keys.iter().filter(|k| !kept.contains_key(k)).copied().collect();
    let made: Vec<Option<Arc<TileNumbers>>> = crew.fill(wanted.len(), |k| {
        let (mut lists, mut out) = (Lists::default(), TileNumbers::default());
        mapped.tile(wanted[k], &mut lists, &mut out);
        Some(Arc::new(out))
    });
    let tiles: Vec<(TileKey, Arc<TileNumbers>)> = wanted.into_iter().zip(made).filter_map(|(k, t)| Some((k, t?))).collect();
    let mut all: HashMap<TileKey, Arc<TileNumbers>> = tiles.iter().cloned().collect();
    for k in &keys {
        if let Some(t) = kept.get(k) {
            all.insert(*k, t.clone());
        }
    }
    let rgba = crew.fill(ways.len(), |p| match ways[p] {
        None => [0u8; 4],
        Some(d) if !tiled => {
            let [r, g, b] = plated(asked.step, &mapped.plan, d);
            [r, g, b, 255]
        }
        Some(d) if asked.step == Step::Lit => {
            let [r, g, b] = super::lit::coloured(mapped, &all, level, d, asked.star);
            [r, g, b, 255]
        }
        Some(d) if asked.step.levelled() => super::levels::coloured(asked.step, mapped, &all, level, d).map_or([0; 4], |[r, g, b]| [r, g, b, 255]),
        Some(d) => {
            let (key, x, y) = key_of(d, level, radius);
            all.get(&key).map_or([0; 4], |t| {
                let here = here_in(mapped, (&key, x, y), t, d, asked.when);
                let mut rgb = coloured(asked.step, &here).unwrap_or([0, 0, 0]);
                if asked.rivers && !here.sea && asked.step != Step::Water {
                    rgb = super::mix(rgb, RIVER, (here.river * 8.0).clamp(0.0, 1.0).sqrt());
                }
                let [r, g, b] = rgb;
                [r, g, b, 255]
            })
        }
    });
    let shares = if asked.step == Step::Coast { super::levels::shares(mapped, &all, level, &ways) } else { Vec::new() };
    Made { asked: Asked { level, ..asked }, size, rgba: rgba.concat(), tiles, shares }
}

/// What a tile holds at a place, as `coloured` reads it: its land (height, warmth, rain, mountains) and its water (its surface, how much of it a river
/// covers, its salt); its sea where its map's cell is wet; at a moment of its year, its warmth and rain moved as its map's cell's are then.
fn here_in(mapped: &Mapped, (key, x, y): (&TileKey, f64, f64), t: &TileNumbers, d: V3, when: Option<When>) -> Here {
    let map = &mapped.map;
    let land = |k: usize| read(key, (x, y), &t.land, k);
    let water = |k: usize| read(key, (x, y), &t.water, k);
    let c = cell_of(d, map.size);
    let (high, mut warmth, mut rain) = (land(0), land(1), land(2));
    if let Some(when) = when {
        let south = world::other_world::lat_lon_on_planet(mapped.facts.seed, d)[0] < 0.0;
        let (w, r) = at_moment(map, c, south, when);
        let (mean_w, mean_r) = (f64::from(map.cells[c * 4 + 1]), f64::from(map.cells[c * 4 + 2]));
        (warmth, rain) = (warmth + w - mean_w, rain * r / mean_r.max(1e-3));
    }
    let surface = water(0);
    Here {
        high,
        warmth,
        rain,
        mountains: land(3),
        sea: high <= 0.0 && map.wet[c * WET] >= -0.5,
        standing: if surface > high + 0.3 { surface - high } else { 0.0 },
        salt: water(2) > 0.5,
        river: water(1),
    }
}
