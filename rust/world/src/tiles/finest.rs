use core::f64::consts::PI;
use std::sync::Arc;

use base::sums;

use super::{CELLS, Planes, RIVERS_KEPT, SIDE, TILE, TileKey, TileNumbers, finest, level_size, make};
use crate::map::crew::Crew;
use crate::map::own::{self, Carved, Own};
use crate::map::place::Finest;
use crate::map::ways::{V3, aside, cross, long, way_face};
use crate::map::{GlobeMap, MapPlan};

/// So high over a lake by it at least, m.
const OVER_WATER: f64 = 3.0;
/// How far round the gate its own ground is judged, m.
const OWN: [f64; 3] = own::OWN;
/// How much the slope its squares tell there counts, that of some 800 m round it: its spurs, its gullies and its crests run down it (`overBeds.wgsl`), however
/// level the few steps it stands on are.
const TOLD: f64 = 0.5;
/// How its rivers are read aside: lattices of its relief, and how far each takes one, of its size; their noises' salt; none at a face's edge, all so many cells in.
const BENDS: [(usize, f64); 6] = [(11, 0.1), (12, 0.2), (13, 0.22), (0, 0.14), (1, 0.1), (2, 0.06)];
const BENDS_SALT: i32 = 2130;
const BENDS_EDGE: f64 = 6.0;
/// How far off a river's banks it is at the least, m; the same where a valley's hills are not told of.
const BY_RIVER: f64 = 40.0;
const VALLEY: f64 = 800.0;

/// The finest level's land round a gate: its tiles made as they are asked for, kept till its place is drawn.
pub struct Underfoot<'a> {
    plan: &'a MapPlan,
    map: &'a GlobeMap,
    planes: &'a Planes,
    /// Whether its levels are one land (`make`).
    held: bool,
    /// The finest its world has: a small moon's finer ones, never drawn, took minutes to make (`super::finest`).
    level: u32,
    crew: Crew<'a>,
    kept: Vec<(TileKey, Arc<TileNumbers>)>,
    /// How far aside its rivers are read by the gate, m along its map's face's two ways.
    bends: [f64; 2],
}
/// A tile's number between its cells, at so many of its level's cells along its face: in this tile and its border, never the next tile's.
fn between(tile: TileKey, [x, y]: [f64; 2], values: &[f32], k: usize) -> f64 {
    let on = |v: f64, tile: u32| (v - f64::from(tile * TILE) + 0.5).max(0.0).min(SIDE as f64 - 1.001);
    let (u, v) = (on(x, tile.i), on(y, tile.j));
    let (a, b) = (u as usize, v as usize);
    let (fu, fv) = (u - a as f64, v - b as f64);
    let h = |i: usize, j: usize| f64::from(values[(j * SIDE + i) * 4 + k]);
    (h(a, b) * (1.0 - fu) + h(a + 1, b) * fu) * (1.0 - fv) + (h(a, b + 1) * (1.0 - fu) + h(a + 1, b + 1) * fu) * fv
}
/// How a tile's land leans there, up along it, rise over run.
fn leaning(tile: TileKey, at: [f64; 2], made: &TileNumbers, up: V3) -> V3 {
    let lies: V3 = core::array::from_fn(|k| between(tile, at, &made.lies, k));
    let out: f64 = (0..3).map(|k| lies[k] * up[k]).sum();
    core::array::from_fn(|k| lies[k] - out * up[k])
}
/// A place of a map as one of its levels alone has it, its small relief left out: for who looks far over it.
pub(crate) struct Afar {
    pub tile: TileKey,
    at: [f64; 2],
}
impl Afar {
    /// The way d of the map, on a planet of that radius.
    pub fn new(d: V3, radius_km: f64, level: u32) -> Afar {
        let ((face, s, t), g) = (way_face(aside(d, radius_km)), level_size(level));
        let at = [s * f64::from(g), t * f64::from(g)];
        let tile = |v: f64| ((v / f64::from(TILE)) as u32).min(g / TILE - 1);
        Afar { tile: TileKey { level, face: face as u32, i: tile(at[0]), j: tile(at[1]) }, at }
    }
    /// Its ground and its water's top there, m over its sea.
    pub fn read(&self, made: &TileNumbers) -> [f64; 2] {
        [&made.land, &made.water].map(|v| between(self.tile, self.at, v, 0))
    }
    /// How steep its ground is there, rise over run; none where water lies.
    pub fn leans(&self, made: &TileNumbers, d: V3) -> Option<f64> {
        let [ground, water] = self.read(made);
        (water <= ground - OVER_WATER).then(|| long(leaning(self.tile, self.at, made, d)))
    }
}
/// A way on its tile: where on its face, in the finest level's cells.
#[derive(Clone, Copy)]
struct Where {
    tile: TileKey,
    x: f64,
    y: f64,
}
impl<'a> Underfoot<'a> {
    pub fn new(plan: &'a MapPlan, map: &'a GlobeMap, planes: &'a Planes, held: bool, crew: Crew<'a>) -> Underfoot<'a> {
        let own = Own::new(map.radius_km, Carved::of(map, held, plan.seed));
        let bend = |n: i32| BENDS.iter().enumerate().fold(0.0, |s, (k, (i, by))| s + 2.0 * by * Own::SIZES[*i] * (own.lattice(*i, BENDS_SALT + 2 * k as i32 + n) - 0.5));
        Underfoot { plan, map, planes, held, level: finest(map.radius_km).max(1), crew, kept: Vec::new(), bends: [bend(0), bend(1)] }
    }
    /// The tiles made meanwhile, as one's own.
    pub fn into_tiles(self) -> Vec<(TileKey, TileNumbers)> {
        self.kept.into_iter().map(|(key, t)| (key, Arc::unwrap_or_clone(t))).collect()
    }
    /// The same, as they are kept.
    pub(crate) fn tiles(&self) -> &[(TileKey, Arc<TileNumbers>)] {
        &self.kept
    }
    /// One made elsewhere, kept with them.
    pub(crate) fn keep(&mut self, key: TileKey, tile: &Arc<TileNumbers>) {
        if self.kept(key).is_none() {
            self.kept.push((key, tile.clone()));
        }
    }
    /// These tiles, those made that are not: once for all who read them (`near`), side by side.
    pub fn all(&mut self, keys: &[TileKey]) {
        let not: Vec<TileKey> = keys.iter().copied().filter(|k| self.kept(*k).is_none()).collect();
        let made = self.crew.few(not.len(), |k| self.one(not[k]));
        self.kept.extend(not.iter().copied().zip(made));
    }
    /// The tiles these places are in made ready side by side, for whoever may ask for them next one after another; none of them is kept here for it: what is kept
    /// tells where a gate is looked for (`has`). Nothing with no threads to share it with: some may never be asked for.
    pub(crate) fn ahead(&self, places: impl Iterator<Item = V3>) {
        if self.crew.0.is_none() {
            return;
        }
        let mut keys: Vec<TileKey> = Vec::with_capacity(8);
        for key in places.map(|d| self.square(d)).filter(|key| self.kept(*key).is_none()) {
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        self.crew.few(keys.len(), |k| self.one(keys[k]));
    }
    fn one(&self, key: TileKey) -> Arc<TileNumbers> {
        let near = &self.planes.near;
        near.square(key, |out| near.lent(|lists| make(self.plan, self.map, self.planes, key, lists, out, self.held)))
    }
    /// A tile, made if it is not: where it is kept.
    fn tile(&mut self, key: TileKey) -> usize {
        self.all(&[key]);
        self.kept.iter().position(|k| k.0 == key).unwrap_or_else(|| unreachable!("just made"))
    }
    /// The square a place is in.
    pub(crate) fn square(&self, d: V3) -> TileKey {
        self.at(d).tile
    }
    pub fn kept(&self, key: TileKey) -> Option<&TileNumbers> {
        self.kept.iter().find(|k| k.0 == key).map(|k| &*k.1)
    }
    fn at(&self, d: V3) -> Where {
        let (face, s, t) = way_face(aside(d, self.map.radius_km));
        let g = level_size(self.level);
        let (x, y) = (s * f64::from(g), t * f64::from(g));
        let tile = |v: f64| ((v / f64::from(TILE)) as u32).min(g / TILE - 1);
        Where { tile: TileKey { level: self.level, face: face as u32, i: tile(x), j: tile(y) }, x, y }
    }
    /// A tile's number there, between its cells, in this tile and its border, never the next tile's.
    fn read(&self, w: &Where, x: f64, y: f64, values: &[f32], k: usize) -> f64 {
        between(w.tile, [x, y], values, k)
    }
    /// Its ground there, m; none where water lies, or on another face than its tile's (too near a face's edge to be read off one tile).
    fn ground(&self, w: &Where, made: &TileNumbers, d: V3) -> Option<f64> {
        let (face, s, t) = way_face(aside(d, self.map.radius_km));
        if face as u32 != w.tile.face {
            return None;
        }
        let g = f64::from(level_size(self.level));
        let (x, y) = (s * g, t * g);
        let ground = self.read(w, x, y, &made.land, 0);
        let (surface, river) = (self.read(w, x, y, &made.water, 0), self.read(w, x, y, &made.water, 1));
        (surface <= ground - OVER_WATER && river <= 0.02).then_some(ground)
    }
    /// Whether it is off its rivers, its nearest cell's; on a land held to today's out of their valleys too, whose hills rise from them as its own ground does not.
    fn off_rivers(&self, w: &Where, made: &TileNumbers) -> bool {
        let g = f64::from(level_size(self.level));
        let cell = ((PI / 2.0) * self.map.radius_km * 1000.0) / g;
        let t = (w.x.min(w.y).min(g - w.x).min(g - w.y) / BENDS_EDGE).max(0.0).min(1.0);
        let bend = t * t * (3.0 - 2.0 * t) / cell;
        let on = |v: f64, tile: u32, by: f64| sums::round(v - f64::from(tile * TILE) + bend * by + 0.5).max(1.0).min(f64::from(TILE)) as usize;
        let (a, b) = (on(w.x, w.tile.i, self.bends[0]), on(w.y, w.tile.j, self.bends[1]));
        (1..=RIVERS_KEPT).all(|r| {
            let c = (r * CELLS + b * SIDE + a) * 4;
            let [off, wide, _, river] = core::array::from_fn(|k| f64::from(made.water[c + k]));
            let half = (wide / 128.0).floor() / 10.0 * ((wide % 128.0) / 127.0);
            clear_of_river(off, half, (river / 4_194_304.0).floor() - 1.0, if self.held { BY_RIVER } else { VALLEY })
        })
    }
}
/// Whether a place is clear of a river's bed and its banks by so much and as much again as it is wide: its off, how wide half of it is there (m), its threads (over 0 braided,
/// under 0 several channels).
fn clear_of_river(off: f64, half: f64, threads: f64, by: f64) -> bool {
    let bed = half * (1.0 + 1.5 * threads.max(0.0) + 1.3 * (-threads).max(0.0));
    let bank = (0.5 * (half / 1.5).min(1.0) + 0.008 * half).min(2.5);
    half <= 0.0 || off.abs() - bed - bank / 0.35 >= by + 2.0 * half
}

impl Finest for Underfoot<'_> {
    fn made(&self) -> usize {
        self.kept.len()
    }
    fn has(&self, d: V3) -> bool {
        let tile = self.at(d).tile;
        self.kept.iter().any(|k| k.0 == tile)
    }
    fn leans(&self, d: V3) -> Option<f64> {
        let w = self.at(d);
        Afar { tile: w.tile, at: [w.x, w.y] }.leans(self.kept(w.tile)?, aside(d, self.map.radius_km))
    }
    fn tilt_at(&mut self, d: V3) -> Option<f64> {
        let w = self.at(d);
        let k = self.tile(w.tile);
        let made = &*self.kept[k].1;
        let middle = self.ground(&w, made, d).filter(|_| self.off_rivers(&w, made))?;
        let norm = |v: V3| v.map(|c| c / long(v));
        let e = norm(cross(d, if d[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
        let n = norm(cross(d, e));
        let radius = self.map.radius_km * 1000.0;
        let mut most = TOLD * long(leaning(w.tile, [w.x, w.y], made, aside(d, self.map.radius_km)));
        for (r, k) in OWN.iter().flat_map(|r| (0..8).map(move |k| (*r, f64::from(k)))) {
            let (s, c) = sums::sin_cos((k / 8.0) * 2.0 * PI);
            let (c, s) = ((c * r) / radius, (s * r) / radius);
            let h = self.ground(&w, made, norm(core::array::from_fn(|k| d[k] + e[k] * c + n[k] * s)))?;
            most = most.max((h - middle).abs() / r);
        }
        Some(most)
    }
}
