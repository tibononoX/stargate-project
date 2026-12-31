//! One land at every level (`world/src/tiles/levels.rs`; rust-plan/13, step 1): a level averaged is its parent, its tiles meet along their edges, and the
//! finest is still what its own rule says, give or take what its parents asked of it.
#![allow(clippy::unwrap_used)]
#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use base::jobs::Pool;
use world::kept::{Keeps, Kept};
use world::map::crew::Crew;
use world::map::ways::{face_way, way_face};
use world::tiles::levels::{near, told};
use world::patch::held::SLOTS;
use world::patch::trees::{Lattice, tile_at};
use world::tiles::{CELLS, LEVELS, Lists, Planes, SIDE, TILE, TileKey, TileNumbers, cell_km, level_size, make};
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

/// So many of a level's tiles, all over its world.
fn some(level: u32, many: u32) -> impl Iterator<Item = TileKey> {
    let side = level_size(level) / TILE;
    (0..many).map(move |k| TileKey { level, face: k % 6, i: k * 7919 % side, j: (k * 104_729 + 13) % side })
}
fn tile(m: &Mapped, key: TileKey, held: bool, lists: &mut Lists, out: &mut TileNumbers) {
    make(&m.plan, &m.map, &m.planes, key, lists, out, held);
}

/// (All but those by a river, whose bed keeps its height at the finest level, and a few by a lake, which keeps its own at every one; in mountains, whose
/// valleys a parent does not know, near it: no further than `near` has it, and nineteen in twenty of the highest within 450 m.)
#[test]
fn a_level_averaged_is_its_parent() {
    let pool = Pool::for_this_computer();
    let worlds = [3000, 41, 107, 66].map(|seed| (seed, frame::world(Which::gate(seed), &pool).0));
    std::thread::scope(|all| {
        for (seed, p) in &worlds {
            all.spawn(move || averaged(*seed, &p.mapped));
        }
    });
}
/// No cell stands deeper than a sea can be: where a mountain by a coast was held to a parent that told of less, a few of its cells took all of it, and under
/// `DEEP` a metre told is a hundred: they lay 364 km under the sea, which stood there under a cliff (ticket 178, world 3000 at 8.0045 S, 47.694 E).
#[test]
fn no_cell_is_deeper_than_a_sea() {
    let m = frame::world(Which::gate(3000), &Pool::for_this_computer()).0.mapped.clone();
    let (mut lists, mut out, mut least) = (Lists::default(), TileNumbers::default(), 0.0f32);
    let by_it = [(362, 228), (363, 228), (362, 227), (363, 227)].map(|(i, j)| TileKey { level: LEVELS, face: 0, i, j });
    for key in by_it.into_iter().chain(some(LEVELS, 24)).chain(some(LEVELS - 1, 24)) {
        tile(&m, key, true, &mut lists, &mut out);
        let low = (0..CELLS).map(|c| out.land[4 * c]).fold(f32::MAX, f32::min);
        assert!(low > -12_000.0, "{key:?}: {low} m");
        least = least.min(low);
    }
    println!("the deepest of them: {least} m");
}

fn averaged(seed: u32, m: &Mapped) {
    let (mut lists, mut a, mut b) = (Lists::default(), TileNumbers::default(), TileNumbers::default());
    for level in 2..=LEVELS {
        let (mut cells, mut lakes, mut off, mut most, mut high) = (0, 0, 0, 0.0f32, Vec::new());
        for key in some(level, 24) {
            tile(m, key, true, &mut lists, &mut a);
            tile(m, TileKey { level: level - 1, i: key.i / 4, j: key.j / 4, ..key }, true, &mut lists, &mut b);
            for q in 0..256usize {
                let (x, y) = (q % 16, q / 16);
                let mean = (0..16).map(|r| told(a.land[4 * ((4 * y + r / 4 + 1) * SIDE + 4 * x + r % 4 + 1)])).sum::<f32>() / 16.0;
                let mount = (0..16).map(|r| a.land[4 * ((4 * y + r / 4 + 1) * SIDE + 4 * x + r % 4 + 1) + 3]).sum::<f32>() / 16.0;
                let up = told(b.land[4 * (((key.j % 4) as usize * 16 + y + 1) * SIDE + (key.i % 4) as usize * 16 + x + 1)]);
                cells += 1;
                // (Under its water, or held by one: its land's relief let be there, `tile.wgsl` besideOf's first.)
                let lake = (0..16).map(|r| 4 * ((4 * y + r / 4 + 1) * SIDE + 4 * x + r % 4 + 1)).any(|c| a.water[c] > 0.0 || a.water[4 * CELLS + c + 2] % 64.0 < 63.0);
                if mount > 0.3 && !lake {
                    high.push((mean - up).abs());
                }
                // (Its mountains are told in thousandths.)
                let far = (mean - up).abs() - near(mount + 1e-3) > 0.02;
                // (By a lake: in a valley its parent knows nothing of.)
                if far && lake {
                    lakes += 1;
                } else if far {
                    off += 1;
                    most = most.max((mean - up).abs());
                }
            }
        }
        println!("world {seed}, level {level}: {off} of {cells} parents not their cells' mean, by {most:.1} m at most; {lakes} more by lakes");
        high.sort_by(f32::total_cmp);
        if let Some(last) = high.last() {
            let at = |share: usize| high[(high.len() - 1) * share / 100];
            println!("  in its {} highest, no lake in them: half under {:.0} m, nineteen in twenty under {:.0}, all under {last:.0}", high.len(), at(50), at(95));
            assert!(at(95) < if level < LEVELS { 600.0 } else { 100.0 }, "world {seed}, level {level}: {}", at(95));
        }
        assert!(off * if level < LEVELS { 200 } else { 25 } < cells && lakes * 15 < cells, "world {seed}, level {level}: {off} of {cells}, by {most} m at most");
    }
}

/// A tile whose heights are kept for the levels under it is told the same as when it was first made, and by a world that kept none of them.
#[test]
fn a_tile_kept_is_the_tile_made() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let m = &p.mapped;
    let bits = |v: &TileNumbers| v.kinds().flatten().map(|v| v.to_bits()).collect::<Vec<_>>();
    let mut lists = Lists::default();
    for key in (1..LEVELS).flat_map(|level| some(level, 4)) {
        let (mut a, mut b, mut c) = (TileNumbers::default(), TileNumbers::default(), TileNumbers::default());
        tile(m, key, true, &mut lists, &mut a);
        tile(m, key, true, &mut lists, &mut b);
        assert!(bits(&a) == bits(&b), "{key:?} kept");
        if key.level == LEVELS - 1 {
            let bare = Planes::new(&m.map, &m.plan, Crew(None));
            make(&m.plan, &m.map, &bare, key, &mut Lists::default(), &mut c, true);
            assert!(bits(&a) == bits(&c), "{key:?} made again");
        }
    }
}

/// Kept from one start of the game to the next: by name, in the memory here.
#[derive(Clone, Default)]
struct Room(Arc<Mutex<HashMap<String, Vec<u8>>>>);
impl Keeps for Room {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        self.0.lock().unwrap().get(name).cloned()
    }
    fn keep(&self, name: &str, bytes: &[u8]) {
        self.0.lock().unwrap().insert(name.into(), bytes.into());
    }
}
/// A tile whose parents' heights are read back is the one whose parents were made; and one of the first level is read, never made again.
#[test]
fn a_square_kept_is_the_square_made() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let (m, room) = (&p.mapped, Room::default());
    let keys: Vec<_> = [(1, 1), (2, 1), (3, 4), (LEVELS, 8)].into_iter().flat_map(|(level, many)| some(level, many)).collect();
    let all = |kept: bool| {
        let planes = Planes::new(&m.map, &m.plan, Crew(None));
        if kept {
            assert!(planes.levels.kept.set(Kept::new(Box::new(room.clone()))).is_ok());
        }
        let (from, mut lists, mut t) = (Instant::now(), Lists::default(), TileNumbers::default());
        let bits: Vec<Vec<u32>> = keys
            .iter()
            .map(|key| {
                make(&m.plan, &m.map, &planes, *key, &mut lists, &mut t, true);
                t.kinds().flatten().map(|v| v.to_bits()).collect()
            })
            .collect();
        (bits, from.elapsed().as_secs_f64())
    };
    let (none, made, read) = (all(false), all(true), all(true));
    println!("{} tiles: {:.2} s with none kept, {:.2} s keeping {} heights, {:.2} s reading them", keys.len(), none.1, made.1, room.0.lock().unwrap().len(), read.1);
    assert!(none.0 == made.0, "the same, whether they are kept or not");
    assert!(none.0 == read.0, "the same, read back");
}

/// The land goes on across the cube's edges as its own rule has it, whose cells past them are not quite the next face's; or by no more than three tenths of what a
/// cell is off the next: in mountains a cell that bends is the mean of the finer ones in it, and those are not quite the next face's either.
#[test]
fn a_level_goes_on_across_the_cube_s_edges() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let m = &p.mapped;
    let mut lists = Lists::default();
    for level in 2..=LEVELS {
        let g = f64::from(level_size(level));
        let tiles = level_size(level) / TILE;
        let off = [false, true].map(|held| {
            let mut made: HashMap<TileKey, TileNumbers> = HashMap::new();
            let mut at = |face: usize, x: i64, y: i64, border: bool| {
                let key = TileKey { level, face: face as u32, i: x.clamp(0, g as i64 - 1) as u32 / TILE, j: y as u32 / TILE };
                let t = made.entry(key).or_insert_with(|| {
                    let mut t = TileNumbers::default();
                    tile(m, key, held, &mut lists, &mut t);
                    t
                });
                assert!(border || (0..g as i64).contains(&x));
                let c = (y - i64::from(key.j * TILE) + 1) as usize * SIDE + (x - i64::from(key.i * TILE) + 1) as usize;
                told(t.land[4 * c])
            };
            let (mut off, mut step) = (Vec::new(), Vec::new());
            for (face, j) in (0..4usize).flat_map(|f| [1, 3].map(|k| (f, tiles * k / 5))) {
                for y in (0..i64::from(TILE)).map(|y| i64::from(j * TILE) + y) {
                    let here = at(face, g as i64, y, true);
                    // (The neighbour's four cells round its middle, as far between them as it lies.)
                    let (next, s, t) = way_face(face_way(face, (g + 0.5) / g, (y as f64 + 0.5) / g));
                    let (fx, fy) = ((s * g - 0.5).clamp(0.0, g - 1.001), (t * g - 0.5).clamp(0.0, g - 1.001));
                    let (u, v) = (fx.fract() as f32, fy.fract() as f32);
                    let mut four = |a: i64, b: i64| at(next, fx as i64 + a, fy as i64 + b, false);
                    let there = (four(0, 0) * (1.0 - u) + four(1, 0) * u) * (1.0 - v) + (four(0, 1) * (1.0 - u) + four(1, 1) * u) * v;
                    off.push(here - there);
                    step.push(here - at(face, g as i64 - 1, y, true));
                }
            }
            [off, step].map(|v| (v.iter().map(|v| v * v).sum::<f32>() / v.len() as f32).sqrt())
        });
        println!(
            "level {level}: a border across the cube's edge off its neighbour's own by {:.2} m (rms) by the rule alone, {:.2} held; a cell off the next {:.2}",
            off[0][0], off[1][0], off[1][1]
        );
        assert!(off[1][0] < (1.5 * off[0][0] + 0.1).max(0.3 * off[1][1]), "level {level}: {off:?}");
    }
}

/// A square tells how its land lies: the way up its slope, on its map's frame and along its ground, is what its own heights rise by from cell to cell; how high
/// it stands over its stream's bed is 0 to 1, some of it on one and more of it on none; and in km, out of the ground: what stands 300 m and more over its bed is high on its side, but where that side is over 600 m high (some one in seven, the deep valleys of young ranges).
#[test]
fn a_square_tells_how_its_land_lies() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let m = &p.mapped;
    let (mut lists, mut t) = (Lists::default(), TileNumbers::default());
    for level in 2..=LEVELS {
        let g = f64::from(level_size(level));
        let (mut off, mut rises, mut far, mut over) = (0f64, 0f64, [0usize; 2], [0usize; 3]);
        let mut steps = 0f64;
        for key in some(level, 24) {
            tile(m, key, true, &mut lists, &mut t);
            for (x, y) in (0..TILE * TILE).map(|k| (k % TILE, k / TILE)) {
                let c = (y + 1) as usize * SIDE + x as usize + 1;
                let way = |dx: f64, dy: f64| face_way(key.face as usize, (f64::from(key.i * TILE + x) + 0.5 + dx) / g, (f64::from(key.j * TILE + y) + 0.5 + dy) / g);
                let by = |a: [f64; 3], b: [f64; 3]| (0..3).map(|i| f64::from(t.lies[4 * c + i]) * (a[i] - b[i])).sum::<f64>() * m.plan.ground.radius_km * 1000.0;
                let high = |c: usize| f64::from(told(t.land[4 * c]));
                for (told, is) in [(by(way(1.0, 0.0), way(-1.0, 0.0)), high(c + 1) - high(c - 1)), (by(way(0.0, 1.0), way(0.0, -1.0)), high(c + SIDE) - high(c - SIDE))] {
                    (off, rises) = (off + (told - is).powi(2), rises + is * is);
                }
                let (high, km) = (t.lies[4 * c + 3], (0..3).map(|i| f64::from(t.lies[4 * c + i]) * way(0.0, 0.0)[i]).sum::<f64>());
                assert!((0.0..=1.0).contains(&high) && (-0.001..12.0).contains(&km), "{key:?} {c}: {high}, {km} km");
                over[if high < 0.25 { 0 } else { 1 + usize::from(high > 0.99) }] += 1;
                // (No cell alone high over its stream among low ones, nor low among high: it stood as a square with cliffs all round it, ticket 181.)
                let beside = |c: usize, x: f64, y: f64| 1000.0 * (0..3).map(|i| f64::from(t.lies[4 * c + i]) * way(x, y)[i]).sum::<f64>();
                steps = steps.max((beside(c + 1, 1.0, 0.0) - 1000.0 * km).abs()).max((beside(c + SIDE, 0.0, 1.0) - 1000.0 * km).abs());
                far[usize::from(high > 0.5)] += usize::from(km > 0.3);
            }
        }
        let cell = 1000.0 * cell_km(level, m.plan.ground.radius_km);
        println!("level {level}: at most {steps:.0} m higher over its stream than the next cell, {cell:.0} m on");
        assert!(steps < 0.85 * cell, "level {level}: {steps} m in {cell}");
        let off = (off / rises).sqrt();
        println!(
            "level {level}: its slopes {:.0} % off its heights'; near its streams' beds, up from them, high over them {over:?}; 300 m over them low and high on their sides {far:?}",
            100.0 * off
        );
        assert!(off < 0.45 && (level < 3 || far[1] > 200 && far[1] > 4 * far[0]), "level {level}: {off}, {far:?}");
        assert!(level < 3 || over.iter().all(|n| *n > 200), "level {level}: {over:?}");
    }
}

/// How far what a level ends with is from what its own rule says at its cells' middles, as means count it; what a tile of it costs.
#[test]
#[ignore]
fn how_far_a_level_is_moved() {
    let pool = Pool::for_this_computer();
    for seed in [3000, 66] {
        let p = frame::world(Which::gate(seed), &pool).0;
        let m = &p.mapped;
        let (mut lists, mut a, mut b) = (Lists::default(), TileNumbers::default(), TileNumbers::default());
        for level in 1..=LEVELS {
            let (mut d, mut turned, mut coast, mut signed) = (Vec::new(), 0, 0, 0.0);
            let mut ms = [0.0; 3];
            for key in some(level, 18) {
                let mut time = |k: usize, held, out: &mut TileNumbers| {
                    let from = Instant::now();
                    tile(m, key, held, &mut lists, out);
                    ms[k] += from.elapsed().as_secs_f64() * 1000.0 / 18.0;
                };
                time(0, false, &mut b);
                time(1, true, &mut a);
                time(2, true, &mut a);
                for c in 0..SIDE * SIDE {
                    let (is, was) = (a.land[4 * c], b.land[4 * c]);
                    d.push((told(is) - told(was)).abs());
                    signed += told(is) - told(was);
                    let sea = b.water[4 * c] == 0.0;
                    turned += usize::from(sea && (is < 0.0) != (was < 0.0));
                    coast += usize::from(sea && was.abs() < 50.0);
                }
            }
            let mean = signed / d.len() as f32;
            d.sort_by(f32::total_cmp);
            let rms = (d.iter().map(|v| v * v).sum::<f32>() / d.len() as f32).sqrt();
            let at = |k: usize| d[d.len() * k / 1000 - 1];
            println!(
                "world {seed}, level {level}: off its rule by {mean:.1} m on the whole, {rms:.1} rms, half under {:.1}, 95 % {:.1}, 99.9 % {:.0}, most {:.0}; {turned} cells went under or over the sea, of {coast} within 50 m of it; a tile {:.1} ms by its rule, {:.1} with its parents, {:.1} alone",
                at(500),
                at(950),
                at(999),
                at(1000),
                ms[0],
                ms[1],
                ms[2]
            );
        }
    }
}

/// No place of a world, however big, reads more of its finest squares than a reader has room for: its ground was then never told, and none stood or landed there (ticket 288:
/// three places in four of a moon of 370 km). A middling moon's ground is told where it opens.
#[test]
fn no_place_reads_more_squares_than_there_is_room_for() {
    let mut keys = Vec::new();
    for km in [12.0, 19.0, 60.0, 74.0, 150.0, 205.0, 294.0, 301.0, 370.0, 600.0, 1000.0, 1172.0, 1174.0, 1300.0, 3400.0, 6400.0] {
        let lattice = Lattice::new(km * 1000.0);
        let mut most = 0;
        for k in 0..4000 {
            let z = 1.0 - (2.0 * f64::from(k) + 1.0) / 4000.0;
            let (a, w) = (2.399_963 * f64::from(k), (1.0 - z * z).sqrt());
            lattice.reads(tile_at(lattice, [w * a.cos(), z, w * a.sin()]).0, &mut keys);
            most = most.max(keys.len());
        }
        println!("{km} km: {} levels, {most} squares at most", lattice.finest);
        assert!(most <= SLOTS, "{km} km: {most} squares at a place, by {} levels", lattice.finest);
    }
    let pool = Pool::for_this_computer();
    let m = Arc::new(Mapped::new(Arc::new(Facts::new(Which::named(3000, "planet-3000-3-moon-1").unwrap()).unwrap()), Crew(Some(&pool))));
    let p = Placed::new(m, Stand::Drawn, Crew(Some(&pool)));
    let high = p.high([0.0, 1.0, 0.0]);
    assert!(high > 5000.0 && (p.globe.land[0] + high).abs() < 2000.0, "its ground {high} m up by its map, {} told", -p.globe.land[0]);
}
