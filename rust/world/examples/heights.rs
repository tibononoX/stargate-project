//! Worlds' heights written out, for measuring where their mountains stand (docs/terrain/2.16; scripts/mountains/measure.mjs runs it and reads them).
//! No game, no card. Each file is 32-bit numbers, little-endian, a line of text beside it where its reader needs one.
//!   heights maps <folder> <threads> <seed>...                        each world's map: its cells' four numbers, `map_<seed>.cells.f32`; what each is, `maps.txt`
//!   heights tiles <folder> <threads> <seed> <level>                  every tile of a level: its heights, `tiles_<seed>_<level>.f32`, face by face, row by row
//!   heights ground <folder> <threads> <seed> <lat,lon | most> <half km> <step m> <name>
//!                                                                    the ground over its sea on a square grid round a place, each point as a pixel `step` wide
//!                                                                    sees it, `ground_<name>.f32`; `most`: where its map has most mountains
//!                                                                    `planet:lat,lon`: a place as the game tells it, its world's gate where it is
//!   heights bare <folder> <threads> <seed> <lat,lon | most> <half km> <step m> <name>
//!                                                                    the same grid of its tiles' land alone, no relief laid on it: of the level whose
//!                                                                    cells are nearest so wide, read straight between them, `ground_<name>.f32`
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use base::bytemuck::{self, Zeroable};
use base::jobs::Pool;
use base::num::{V2, V4};
use world::given::{Frame, Lattices};
use world::ground::one::State;
use world::map::crew::Crew;
use world::other_world::way_on_planet;
use world::map::ways::{V3, aside, cell_of, dot, face_way, way_face};
use world::patch::held::Reader;
use world::patch::trees::{give, tile_at};
use world::tiles::{CELLS, LEVELS, Lists, SIDE, TILE, TileKey, TileNumbers, cell_km, level_size};
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

type Done = Result<(), Box<dyn Error>>;
/// Before a place told by its planet, as the game and `examples/walls.rs` tell them, not by its map; its world's gate is then where it stands.
const PLANET: &str = "planet:";

fn mapped(seed: u32, pool: &Pool) -> Result<Arc<Mapped>, String> {
    let facts = Facts::new(Which::gate(seed)).ok_or_else(|| format!("no world {seed}"))?;
    Ok(Arc::new(Mapped::new(Arc::new(facts), Crew(Some(pool)))))
}
fn written(folder: &Path, name: &str, values: &[f32]) -> std::io::Result<()> {
    fs::write(folder.join(name), bytemuck::cast_slice::<f32, u8>(values))
}

fn maps(folder: &Path, seeds: &[u32], pool: &Pool) -> Done {
    let mut told = String::new();
    for seed in seeds {
        let m = mapped(*seed, pool)?;
        let (body, map, plates) = (&m.facts.body, &m.map, &m.plan.ground.plates);
        let (land, continents) = (&map.land, plates.iter().filter(|p| p.continent).count());
        told += &format!("{seed}\tradius_km={}\tregime={:?}\tsea={}\tpeak={}\tplates={}\tcontinents={continents}", map.radius_km, body.regime, land.sea, land.peak, plates.len());
        told += &format!("\tyoung={}\tage={}\tgravity={}\n", land.young, m.facts.system.star.age, body.gravity);
        written(folder, &format!("map_{seed}.cells.f32"), &map.cells)?;
    }
    fs::write(folder.join("maps.txt"), told)?;
    Ok(())
}

fn tiles(folder: &Path, seed: u32, level: u32, pool: &Pool) -> Done {
    let m = mapped(seed, pool)?;
    let across = (level_size(level) / TILE) as usize;
    let of = |k: usize| {
        let key = TileKey { level, face: (k / across / across) as u32, j: (k / across % across) as u32, i: (k % across) as u32 };
        let mut tile = TileNumbers::default();
        m.tile(key, &mut Lists::default(), &mut tile);
        (0..CELLS).map(|c| tile.land[4 * c]).collect::<Vec<f32>>()
    };
    let all = Crew(Some(pool)).fill(6 * across * across, of);
    written(folder, &format!("tiles_{seed}_{level}.f32"), &all.concat())?;
    Ok(())
}

/// Where on its land its map has most mountains.
fn most_mountainous(m: &Mapped) -> V3 {
    let (cells, size) = (&m.map.cells, m.map.size);
    let land = (0..6 * size * size).filter(|c| cells[4 * c] > 300.0);
    let most = land.max_by(|a, b| cells[4 * a + 3].total_cmp(&cells[4 * b + 3]).then(b.cmp(a))).unwrap_or(0);
    let at = |k: usize| (k as f64 + 0.5) / size as f64;
    face_way(most / size / size, at(most % size), at(most / size % size))
}

struct Window<'a> {
    at: &'a str,
    half_km: f64,
    step: f64,
    name: &'a str,
}
impl Window<'_> {
    fn stand(&self, m: &Mapped) -> Result<Stand, Box<dyn Error>> {
        Ok(match self.at.split_once(',') {
            Some(_) if self.at.starts_with(PLANET) => Stand::Drawn,
            Some((lat, lon)) => Stand::Landing([lat.parse()?, lon.parse()?]),
            None => Stand::At(most_mountainous(m), 0.0),
        })
    }
    /// The way to its middle from the world's: its own place up, or the one told by the planet, whose gate stands where it does.
    fn middle(&self, seed: u32, p: &Placed) -> Result<V3, Box<dyn Error>> {
        Ok(match self.at.strip_prefix(PLANET).and_then(|at| at.split_once(',')) {
            Some((lat, lon)) => p.globe.from_map(way_on_planet(seed, lat.parse()?, lon.parse()?)),
            None => [0.0, 1.0, 0.0],
        })
    }
    /// Points along a side.
    fn side(&self) -> usize {
        (2.0 * self.half_km * 1000.0 / self.step).round() as usize + 1
    }
    /// The way to a point from the middle of a world so wide, m, `up` the way to its own middle.
    fn way(&self, k: usize, radius: f64, up: V3) -> V3 {
        let n = self.side();
        let [x, z] = [k % n, k / n].map(|v| (v as f64 * self.step - self.half_km * 1000.0) / radius);
        // (Its two sides: x and z, laid down on the ground there.)
        let level = |a: V3| {
            let off = dot(a, up);
            let v: V3 = std::array::from_fn(|i| a[i] - off * up[i]);
            v.map(|c| c / dot(v, v).sqrt())
        };
        let e = level(if up[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] });
        let s = [e[1] * up[2] - e[2] * up[1], e[2] * up[0] - e[0] * up[2], e[0] * up[1] - e[1] * up[0]];
        let way: V3 = std::array::from_fn(|i| up[i] + x * e[i] + z * s[i]);
        way.map(|c| c / dot(way, way).sqrt())
    }
    fn written(&self, folder: &Path, p: &Placed, up: V3, high: &[f32]) -> Done {
        let (n, seed, radius, map) = (self.side(), p.mapped.facts.seed, f64::from(p.numbers.R_), &p.mapped.map);
        // (Its middle's way on its map, and how much of mountains that has there.)
        let way = p.globe.to_map(up);
        let mountains = map.cells[4 * cell_of(aside(way, radius / 1000.0), map.size) + 3];
        written(folder, &format!("ground_{}.f32", self.name), high)?;
        let far = dot(self.way(0, radius, up), self.way(n * n - 1, radius, up)).acos() * radius / 1000.0;
        fs::write(
            folder.join(format!("ground_{}.txt", self.name)),
            format!("seed={seed} at={} n={n} step_m={} across_km={far:.0} middle={way:.5?} mountains={mountains:.2}\n", self.at, self.step),
        )?;
        Ok(())
    }
}
/// A world's tiles as its ground asks for them, made as they are first asked for.
struct Tiles<'a> {
    of: &'a Mapped,
    kept: HashMap<TileKey, TileNumbers>,
    lists: Lists,
}
impl Tiles<'_> {
    /// So many kept: past them, none.
    const MOST: usize = 160;
    fn held(&mut self, keys: &[TileKey], reader: &mut Reader) -> Result<(), String> {
        for _ in 0..2 {
            if self.kept.len() > Self::MOST {
                self.kept.clear();
            }
            for key in keys {
                self.kept.entry(*key).or_insert_with(|| {
                    let mut made = TileNumbers::default();
                    self.of.tile(*key, &mut self.lists, &mut made);
                    made
                });
            }
            if reader.hold(keys, |key| self.kept.get(&key)) {
                return Ok(());
            }
            reader.clear();
        }
        Err("its tiles are too many to be read at once".into())
    }
}

fn ground(folder: &Path, seed: u32, w: &Window, pool: &Pool) -> Done {
    let m = mapped(seed, pool)?;
    let p = Placed::new(m.clone(), w.stand(&m)?, Crew(Some(pool)));
    let radius = f64::from(p.numbers.R_);
    let n = w.side();
    let (cells, climate): (Vec<V4<f32>>, Vec<V4<f32>>) = (bytemuck::cast_slice(&m.map.cells).to_vec(), bytemuck::cast_slice(&m.map.climate).to_vec());
    let up = w.middle(seed, &p)?;
    let way = |k: usize| w.way(k, radius, up);
    // (Place after place by the tile it is in: its squares held once.)
    let mut order: Vec<usize> = (0..n * n).collect();
    order.sort_by_cached_key(|k| {
        let t = tile_at(p.lattice, p.globe.to_map(way(*k))).0;
        (t.face, t.j / 16, t.i / 16, *k)
    });
    let (mut reader, mut keys) = (Reader::new(m.map.size), Vec::new());
    let (mut frame, mut lattices): (Box<Frame>, Lattices) = (Box::new(Zeroable::zeroed()), Zeroable::zeroed());
    let mut held = Tiles { of: &m, kept: HashMap::new(), lists: Lists::default() };
    let mut high = vec![0f32; n * n];
    for k in order {
        let d = way(k);
        let q = p.globe.to_map(d);
        let (tile, _) = tile_at(p.lattice, q);
        p.lattice.reads(tile, &mut keys);
        held.held(&keys, &mut reader)?;
        let near = p.high(d);
        p.globe.give(&mut frame);
        give(&p.globe, tile, 0, near, &mut frame, &mut lattices);
        p.globe.look(&mut frame);
        let e = p.lattice.on(tile, q);
        let mut s = State::new(&frame, &p.numbers, &lattices, &reader.map, &cells, &climate, &reader.tiles, &reader.places);
        high[k] = s.heightAt(V2::new(e[0] as f32, e[1] as f32), w.step as f32) + frame.u_high;
    }
    w.written(folder, &p, up, &high)
}

/// The land its tiles tell and nothing on it.
fn bare(folder: &Path, seed: u32, w: &Window, pool: &Pool) -> Done {
    let m = mapped(seed, pool)?;
    let p = Placed::new(m.clone(), w.stand(&m)?, Crew(Some(pool)));
    let (radius, n, up) = (f64::from(p.numbers.R_), w.side(), w.middle(seed, &p)?);
    let off = |l: &u32| (cell_km(*l, radius / 1000.0) * 1000.0 / w.step).ln().abs();
    let level = (1..=LEVELS).min_by(|a, b| off(a).total_cmp(&off(b))).unwrap_or(LEVELS);
    let g = f64::from(level_size(level));
    // (Each point's tile, and where in it.)
    let of: Vec<(TileKey, [f64; 2])> = (0..n * n)
        .map(|k| {
            let (face, s, t) = way_face(aside(p.globe.to_map(w.way(k, radius, up)), radius / 1000.0));
            let [x, y] = [s, t].map(|v| v * g - 0.5);
            let tile = |v: f64| ((v.max(0.0) as u32) / TILE).min(level_size(level) / TILE - 1);
            let key = TileKey { level, face: face as u32, i: tile(x), j: tile(y) };
            (key, [x - f64::from(key.i * TILE) + 1.0, y - f64::from(key.j * TILE) + 1.0])
        })
        .collect();
    let mut keys: Vec<TileKey> = Vec::new();
    of.iter().for_each(|(k, _)| {
        if !keys.contains(k) {
            keys.push(*k)
        }
    });
    let made = Crew(Some(pool)).fill(keys.len(), |k| {
        let mut tile = TileNumbers::default();
        m.tile(keys[k], &mut Lists::default(), &mut tile);
        tile.land
    });
    let kept: HashMap<TileKey, Vec<f32>> = keys.iter().copied().zip(made).collect();
    let high: Vec<f32> = of
        .iter()
        .map(|(key, [x, y])| {
            let (a, b) = (x.floor().min(SIDE as f64 - 2.0), y.floor().min(SIDE as f64 - 2.0));
            let at = |i: usize, j: usize| f64::from(kept[key][4 * ((b as usize + j) * SIDE + a as usize + i)]);
            let (u, v) = (x - a, y - b);
            ((at(0, 0) * (1.0 - u) + at(1, 0) * u) * (1.0 - v) + (at(0, 1) * (1.0 - u) + at(1, 1) * u) * v) as f32
        })
        .collect();
    w.written(folder, &p, up, &high)
}

fn main() -> Done {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let [what, folder, threads, rest @ ..] = &all[..] else { return Err("what, where, how many threads: see the top of rust/world/examples/heights.rs".into()) };
    let (folder, pool) = (Path::new(folder), Pool::new(threads.parse()?));
    match (what.as_str(), rest) {
        ("maps", seeds) => maps(folder, &seeds.iter().map(|s| s.parse()).collect::<Result<Vec<u32>, _>>()?, &pool),
        ("tiles", [seed, level]) => tiles(folder, seed.parse()?, level.parse()?, &pool),
        ("ground" | "bare", [seed, at, half, step, name]) => {
            let of = if what == "ground" { ground } else { bare };
            of(folder, seed.parse()?, &Window { at, half_km: half.parse()?, step: step.parse()?, name }, &pool)
        }
        _ => Err(format!("{what}?").into()),
    }
}
