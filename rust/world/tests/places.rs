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
