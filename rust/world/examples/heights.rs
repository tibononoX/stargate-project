//! Worlds' heights written out, for measuring where their mountains stand (docs/terrain/2.16; scripts/mountains/measure.mjs runs it and reads them).
//! No game, no card. Each file is 32-bit numbers, little-endian, a line of text beside it where its reader needs one.
//!   heights maps <folder> <threads> <seed>...                        each world's map: its cells' four numbers, `map_<seed>.cells.f32`; what each is, `maps.txt`
//!   heights tiles <folder> <threads> <seed> <level>                  every tile of a level: its heights, `tiles_<seed>_<level>.f32`, face by face, row by row
//!   heights ground <folder> <threads> <seed> <lat,lon | most> <half km> <step m> <name>
//!                                                                    the ground over its sea on a square grid round a place, each point as a pixel `step` wide
//!                                                                    sees it, `ground_<name>.f32`; `most`: where its map has most mountains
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
use world::map::ways::{V3, dot, face_way};
use world::patch::held::Reader;
use world::patch::trees::{give, tile_at};
use world::tiles::{CELLS, Lists, TILE, TileKey, TileNumbers, level_size};
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

type Done = Result<(), Box<dyn Error>>;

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
    let stand = match w.at.split_once(',') {
        Some((lat, lon)) => Stand::Landing([lat.parse()?, lon.parse()?]),
        None => Stand::At(most_mountainous(&m), 0.0),
    };
    let p = Placed::new(m.clone(), stand, Crew(Some(pool)));
    let radius = f64::from(p.numbers.R_);
    let n = (2.0 * w.half_km * 1000.0 / w.step).round() as usize + 1;
    let (cells, climate): (Vec<V4<f32>>, Vec<V4<f32>>) = (bytemuck::cast_slice(&m.map.cells).to_vec(), bytemuck::cast_slice(&m.map.climate).to_vec());
    let way = |k: usize| -> V3 {
        let [x, z] = [k % n, k / n].map(|v| (v as f64 * w.step - w.half_km * 1000.0) / radius);
        let long = (1.0 + x * x + z * z).sqrt();
        [x / long, 1.0 / long, z / long]
    };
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
    written(folder, &format!("ground_{}.f32", w.name), &high)?;
    let far = dot(way(0), way(n * n - 1)).acos() * radius / 1000.0;
    fs::write(folder.join(format!("ground_{}.txt", w.name)), format!("seed={seed} at={} n={n} step_m={} across_km={far:.0}\n", w.at, w.step))?;
    Ok(())
}

fn main() -> Done {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let [what, folder, threads, rest @ ..] = &all[..] else { return Err("what, where, how many threads: see the top of rust/world/examples/heights.rs".into()) };
    let (folder, pool) = (Path::new(folder), Pool::new(threads.parse()?));
    match (what.as_str(), rest) {
        ("maps", seeds) => maps(folder, &seeds.iter().map(|s| s.parse()).collect::<Result<Vec<u32>, _>>()?, &pool),
        ("tiles", [seed, level]) => tiles(folder, seed.parse()?, level.parse()?, &pool),
        ("ground", [seed, at, half, step, name]) => ground(folder, seed.parse()?, &Window { at, half_km: half.parse()?, step: step.parse()?, name }, &pool),
        _ => Err(format!("{what}?").into()),
    }
}
