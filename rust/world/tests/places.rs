//! Where trees and stones stand, against today's (tools/today/answers/grown.ts): the rule given today's own numbers, its steps after it.
#![allow(clippy::unwrap_used)]

#[path = "common/stand.rs"]
mod stand;

use std::collections::HashMap;
use std::time::Instant;

use base::bytemuck::Zeroable;
use base::num::{V4, as_far, told};
use stand::{Apart, cells_of, compared};
use today::{Value, list, value};
use world::given::{Frame, Lattices, Map_, World_};
use world::patch::stand::{Cell, Read, clear, grown, storeys};
use world::patch::trees::{BORDER, ROUND};
use world::places;

const SEEDS: [u32; 8] = [3000, 114, 41, 6, 86, 161, 107, 66];
use stand::TILE;

struct World {
    world: World_,
    cells: Vec<V4<f32>>,
    climate: Vec<V4<f32>>,
}

fn fours(name: &str) -> Vec<V4<f32>> {
    list::<[f32; 4]>(name).unwrap().into_iter().map(V4::from).collect()
}

/// A tile's frame, the map's finest tiles it reads: each with a slot, told by place.
struct Given {
    frame: Box<Frame>,
    lattices: Lattices,
    tiles: Vec<V4<f32>>,
    slots: Vec<u32>,
}

fn reals(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|v| v.as_f64().unwrap_or(0.0)).collect()
}

fn told_by_three(l: &mut Lattices, name: &str, v: &[f64]) -> bool {
    let four: Vec<f64> = v.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 0.0]).collect();
    told(l, Lattices::PARTS, name, &four)
}

fn given(seed: u32, name: &str) -> Given {
    let v = value(&format!("places/{seed}/{name}.numbers.json")).unwrap();
    let mut frame: Box<Frame> = Box::new(Frame::zeroed());
    let mut lattices = Lattices::zeroed();
    for (n, values) in v["told"].as_object().unwrap() {
        // (The relief's lattices have a block of their own.)
        let there = match n.as_str() {
            "u_cell" => told_by_three(&mut lattices, "cell", &reals(values)),
            "u_in" => told_by_three(&mut lattices, "within", &reals(values)),
            // (A list of pairs, four numbers apart in a block.)
            "u_local" | "u_inBase" => told(&mut *frame, Frame::PARTS, n, &reals(values).chunks_exact(2).flat_map(|c| [c[0], c[1], 0.0, 0.0]).collect::<Vec<_>>()),
            _ => told(&mut *frame, Frame::PARTS, n, &reals(values)),
        };
        assert!(there, "no {n}");
    }
    let side = 66 * 66;
    let keys: Vec<[usize; 4]> = v["tiles"].as_array().unwrap().iter().map(|k| reals(k).iter().map(|v| *v as usize).collect::<Vec<_>>().try_into().unwrap()).collect();
    let mut tiles = vec![V4::all(0.0); side * 128 * 5];
    let mut slots = vec![0u32; 384 * 384 * 6];
    for (slot, [l, f, i, j]) in keys.into_iter().enumerate() {
        let at = format!("places/{seed}/map/{l}-{f}-{i}-{j}");
        tiles[slot * side..][..side].copy_from_slice(&fours(&format!("{at}.land.f32")));
        // (Its water, then its three rivers', each kind 128 tiles after the last.)
        for (k, w) in fours(&format!("{at}.water.f32")).chunks_exact(side).enumerate() {
            tiles[((k + 1) * 128 + slot) * side..][..side].copy_from_slice(w);
        }
        let k = (((l - 1) * 6 + f) * 384 + j) * 384 + i;
        slots[k / 4] |= (slot as u32 + 1) << (8 * (k % 4));
    }
    let m = reals(&v["metric"]);
    (frame.u_metric.x, frame.u_metric.y, frame.u_metric.z) = (m[0] as f32, m[1] as f32, m[2] as f32);
    Given { frame, lattices, tiles, slots }
}

const MAP: Map_ = Map_ { size: 96, side: 66, whereSide: 384, slots: 128 };

impl World {
    fn read<'a>(&'a self, g: &'a Given) -> Read<'a> {
        Read { numbers: &self.world, cells: &self.cells, climate: &self.climate, map: &MAP, tiles: &g.tiles, places: &g.slots }
    }
}
fn by_one(w: &World, g: &Given) -> Vec<Cell> {
    let mut s = places::one::State::new(&g.frame, &w.world, &g.lattices, &MAP, &w.cells, &w.climate, &g.tiles, &g.slots);
    (0..TILE * TILE)
        .map(|k| {
            s.grownCell((k % TILE) as i32, (k / TILE) as i32);
            s.o
        })
        .collect()
}

#[test]
fn trees_and_stones_stand_where_today_s_do() {
    if today::folder().is_none() {
        return println!("today's answers are not here");
    }
    let mut all: HashMap<&str, Apart> = HashMap::new();
    let (mut took, mut tiles) = (0.0, 0);
    let (mut grew, mut roofed, mut made) = (Vec::new(), Vec::new(), Vec::new());
    for seed in SEEDS {
        let at = |n: &str| format!("places/{seed}/map/{n}.f32");
        let Some(cells) = list::<[f32; 4]>(&at("cells")) else { continue };
        let world: World_ = as_far(&list::<u8>(&format!("rules/{seed}/world.u8")).unwrap());
        let w = World { world, cells: cells.into_iter().map(V4::from).collect(), climate: fours(&at("climate")) };
        for k in 1..12 {
            for what in ["trees", "big", "small"] {
                let g = given(seed, &format!("{k}.{what}"));
                let first = [g.frame.u_first.x as usize, g.frame.u_first.y as usize];
                tiles += 1;
                let (r, from) = (w.read(&g), Instant::now());
                match what {
                    "trees" => {
                        grown(&g.frame, &g.lattices, r, BORDER, &mut grew);
                        storeys(&g.frame, r, &grew, &mut roofed, &mut made);
                    }
                    "big" => {
                        let t = given(seed, &format!("{k}.trees"));
                        grown(&t.frame, &t.lattices, w.read(&t), ROUND, &mut roofed);
                        grown(&g.frame, &g.lattices, r, ROUND, &mut grew);
                        clear(&g.frame, r, [&grew, &roofed], &mut made);
                    }
                    _ => {
                        grown(&g.frame, &g.lattices, r, 0, &mut made);
                        assert!(made == by_one(&w, &g), "{seed} {k}: eight are not as one");
                    }
                }
                took += from.elapsed().as_secs_f64();
                let today = cells_of(&format!("places/{seed}/{k}.{what}.u32"));
                compared(what, &today, &made, first, all.entry(what).or_default());
            }
        }
    }
    println!("{tiles} tiles, {:.1} ms each", took * 1000.0 / tiles as f64);
    for (what, t) in &all {
        println!("  {what}: {t:?}");
    }
    for (what, t) in &all {
        assert!((t.missing + t.added + t.other) * 100 < t.today.max(1), "{what}: {t:?}");
    }
}

/// The low cacti's rows a test's block is given (world/rules/world.wgsl `lowKinds_`): a barrel, globes, a cholla and pads, each its size's least,
/// how much more, its room; the coldest season's warmth it lives through (the cholla's and the globes' warm enough to be missed in some deserts),
/// its share of its cells, big or small, its lean.
const LOW: [[f32; 4]; 8] =
    [[0.0, 0.4, 1.2, 0.35], [-100.0, 0.25, 1.0, 0.2], [1.0, 0.06, 0.3, 0.0], [5.0, 0.5, 0.0, 0.0], [2.0, 0.5, 1.5, 0.6], [12.0, 0.3, 1.0, 0.0], [3.0, 0.4, 1.4, 0.55], [-100.0, 0.2, 1.0, 0.0]];
const LOW_AT: u32 = 43;

/// A cell's kind, its cover; the warmth of its coldest season as it keeps it, °C (world/rules/lies.wgsl `cactusWarm`).
fn kind_of(c: &Cell) -> u32 {
    (c.z >> 7) & 63
}
fn winter_of(c: &Cell) -> f32 {
    let half = (c.z >> 29) | (((c.w >> 1) & 31) << 3);
    ((c.z >> 19) & 1023) as f32 / 8.0 - 64.0 - half as f32 / 8.0
}
/// A low cactus as it must stand: on a desert (cover 9), as warm as it lives through, of its size (big or small).
fn as_it_must(c: &Cell, big: bool, tile: &str) {
    let k = (kind_of(c) - LOW_AT) as usize;
    assert!(k < 4 && kind_of(c) < 64, "{tile}: kind {}", kind_of(c));
    assert_eq!((c.z >> 13) & 31, 9, "{tile}: a low cactus off a desert");
    assert_eq!(LOW[2 * k + 1][2] > 0.5, big, "{tile}: kind {} in the other size's cells", kind_of(c));
    assert!(winter_of(c) >= LOW[2 * k + 1][0], "{tile}: kind {} where its coldest season is {} °C", kind_of(c), winter_of(c));
}

/// A world's own low cacti (the plant maker's slice 2, docs/plant-maker-plan/04-cacti.md), against the same world without them, both told they
/// have the cacti's form (`own_forms::CACTUS`): every cell as it was, but a desert's grey shrub that is one of its big kinds now (in the same place,
/// of the same share of its size), or where its tussock would be (none stands on a world with the cacti) its globes; past the clearing (`clear`),
/// those within two cells of one, whose room is its own. None off a desert, none colder than it lives through, none in the other size's cells.
#[test]
fn low_cacti_take_a_desert_s_grey_shrubs_and_tussocks_alone() {
    if today::folder().is_none() {
        return println!("today's answers are not here");
    }
    let (mut stood, mut moved, mut cold) = ([0usize; 2], 0usize, 0usize);
    let (mut grew, mut trees, mut made) = ([Vec::new(), Vec::new()], Vec::new(), [Vec::new(), Vec::new()]);
    for seed in SEEDS {
        let at = |n: &str| format!("places/{seed}/map/{n}.f32");
        let Some(cells) = list::<[f32; 4]>(&at("cells")) else { continue };
        let mut world: World_ = as_far(&list::<u8>(&format!("rules/{seed}/world.u8")).unwrap());
        world.forms_ |= world::numbers::own_forms::CACTUS;
        let mut low = world;
        (low.lowMany_, low.lowKinds_) = (4.0, LOW.map(V4::from));
        let (cells, climate): (Vec<V4<f32>>, _) = (cells.into_iter().map(V4::from).collect(), fours(&at("climate")));
        let w = [world, low].map(|world| World { world, cells: cells.clone(), climate: climate.clone() });
        for k in 1..12 {
            for (what, big) in [("big", true), ("small", false)] {
                let tile = format!("{seed} {k} {what}");
                let g = given(seed, &format!("{k}.{what}"));
                let border = if big { ROUND } else { 0 };
                if big {
                    let t = given(seed, &format!("{k}.trees"));
                    grown(&t.frame, &t.lattices, w[0].read(&t), ROUND, &mut trees);
                }
                for i in 0..2 {
                    grown(&g.frame, &g.lattices, w[i].read(&g), border, &mut grew[i]);
                    if big {
                        clear(&g.frame, w[i].read(&g), [&grew[i], &trees], &mut made[i]);
                    }
                }
                // (What would stand: the same but the low cacti.)
                let side = TILE + 2 * border as usize;
                let mut lows = Vec::new();
                for (c, (a, b)) in grew[0].iter().zip(&grew[1]).enumerate() {
                    if b.w == 0 || kind_of(b) < LOW_AT {
                        assert!(a == b, "{tile}: cell {c} moved, no low cactus in it: {a:?}, {b:?}");
                        continue;
                    }
                    assert_eq!((b.z >> 13) & 31, 9, "{tile}: a low cactus off a desert");
                    if big {
                        assert!(a.w != 0 && kind_of(a) == 24 && (a.x, a.y, a.z - (24 << 7), a.w) == (b.x, b.y, b.z - (kind_of(b) << 7), b.w), "{tile}: no grey shrub under {b:?}: {a:?}");
                    } else {
                        assert!(a.w == 0, "{tile}: a tussock under a globe: {a:?}");
                        as_it_must(b, big, &tile);
                        stood[1] += 1;
                    }
                    lows.push(((c % side) as i64, (c / side) as i64));
                }
                if !big {
                    continue;
                }
                // (What is clear: the same but within two cells of one, or the low cacti too cold for where they would stand, grey shrubs again.)
                let r = i64::from(ROUND);
                for (c, (a, b)) in made[0].iter().zip(&made[1]).enumerate() {
                    let (x, y) = ((c % TILE) as i64 + r, (c / TILE) as i64 + r);
                    if b.w != 0 && kind_of(b) >= LOW_AT {
                        as_it_must(b, big, &tile);
                        stood[0] += 1;
                    } else if lows.contains(&(x, y)) && b.w != 0 {
                        cold += 1;
                    }
                    if a != b {
                        assert!(lows.iter().any(|(i, j)| (i - x).abs() <= r && (j - y).abs() <= r), "{tile}: cell {c} moved, no low cactus near: {a:?}, {b:?}");
                        moved += usize::from(b.w == 0 || kind_of(b) < LOW_AT);
                    }
                }
            }
        }
    }
    println!("{} big low cacti stood, {cold} grey shrubs again where too cold, {moved} things cleared otherwise near them; {} globes", stood[0], stood[1]);
    assert!(stood[0] > 0 && stood[1] > 0 && cold > 0, "the low cacti tried");
}

/// A world's own mushrooms (the plant maker's slice 4, docs/plant-maker-plan/05-mushrooms.md), against the same world with today's one: every cell of the
/// small things as it was, but for today's mushrooms, which are one of its own of the same size's share in the same place (or none, off their
/// covers), and its own where nothing lay: in open grass, and in rings. None off its covers.
#[test]
fn a_world_s_mushrooms_take_today_s_and_empty_cells_alone() {
    /// Two in woods (taiga, woods, jungle, evergreen, temperate rainforest: covers 3, 4, 8, 20, 23), two in grass (5, 6, 7, 21, 29), every ring grown.
    const WOODS: [f32; 2] = [280.0, 144.0];
    const GRASS: [f32; 2] = [224.0, 8224.0];
    if today::folder().is_none() {
        return println!("today's answers are not here");
    }
    let (mut same, mut lost, mut new, mut rings) = (0usize, 0usize, [0usize; 2], 0usize);
    let mut grew = [Vec::new(), Vec::new()];
    for seed in SEEDS {
        let at = |n: &str| format!("places/{seed}/map/{n}.f32");
        let Some(cells) = list::<[f32; 4]>(&at("cells")) else { continue };
        let world: World_ = as_far(&list::<u8>(&format!("rules/{seed}/world.u8")).unwrap());
        let mut own = world;
        let rows = [WOODS, WOODS, GRASS, GRASS].map(|on| [[0.1, 0.05, on[0], on[1]], [0.3, f32::from(u8::from(on == WOODS)), 1.0, 0.0]]);
        (own.fungiMany_, own.fungiKinds_) = (4.0, core::array::from_fn(|k| V4::from(rows[k / 2][k % 2])));
        let (cells, climate): (Vec<V4<f32>>, _) = (cells.into_iter().map(V4::from).collect(), fours(&at("climate")));
        let w = [world, own].map(|world| World { world, cells: cells.clone(), climate: climate.clone() });
        for k in 1..12 {
            let g = given(seed, &format!("{k}.small"));
            for i in 0..2 {
                grown(&g.frame, &g.lattices, w[i].read(&g), 0, &mut grew[i]);
            }
            let mut here = 0;
            for (c, (a, b)) in grew[0].iter().zip(&grew[1]).enumerate() {
                let ours = b.w != 0 && world::numbers::fungi::KINDS.contains(&(kind_of(b) as usize));
                if ours {
                    let (i, cover) = (world::numbers::fungi::KINDS.iter().position(|k| *k == kind_of(b) as usize).unwrap(), (b.z >> 13) & 31);
                    let on: &[u32] = if i < 2 { &[3, 4, 8, 20, 23] } else { &[5, 6, 7, 21, 29] };
                    assert!(on.contains(&cover), "{seed} {k}: kind {} on cover {cover}", kind_of(b));
                    if a.w == 0 {
                        (new[usize::from(i > 1)], here) = (new[usize::from(i > 1)] + 1, here + usize::from(i < 2));
                    } else {
                        let bare = |c: &Cell| (c.x, c.y, c.z - (kind_of(c) << 7), c.w);
                        assert!(kind_of(a) == 17 && bare(a) == bare(b), "{seed} {k}: cell {c}: {b:?} in the place of {a:?}");
                        same += 1;
                    }
                } else if a != b {
                    assert!(kind_of(a) == 17 && b.w == 0, "{seed} {k}: cell {c} moved, no mushroom in it: {a:?}, {b:?}");
                    lost += 1;
                }
            }
            // (Under trees where nothing lay: a ring's alone.)
            rings += here;
        }
    }
    println!("{same} in today's places, {lost} of today's gone, {new:?} new in woods and in grass; {rings} in woods' rings");
    assert!(same > 0 && new[1] > 0 && rings > 0, "its mushrooms tried");
}
