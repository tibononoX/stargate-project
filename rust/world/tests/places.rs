//! Where trees and stones stand, against today's (tools/today/answers/grown.ts): the rule given today's own numbers, its steps after it.
#![allow(clippy::unwrap_used)]

use std::collections::HashMap;
use std::time::Instant;

use base::bytemuck::{self, Zeroable};
use base::num::{F8, I8, M8, U8, V4, Wide, told};
use today::{Value, list, value};
use world::given::{Block_, Frame, Lattices, Map_, World_};
use world::{lies, places, roof, under};

type Cell = [u32; 4];
const SEEDS: [u32; 8] = [3000, 114, 41, 6, 86, 161, 107, 66];
const TILE: usize = 64;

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
    metric: Vec<f64>,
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
    Given { frame, lattices, tiles, slots, metric: reals(&v["metric"]) }
}

const MAP: Map_ = Map_ { size: 96, side: 66, whereSide: 384, slots: 128 };

/// Every cell of a square, eight at a time, `f` worked out for each eight; the same again one at a time where asked, held to the same numbers.
fn square(side: usize, mut f: impl FnMut(M8, I8, i32) -> V4<U8>) -> Vec<Cell> {
    let mut out = vec![[0; 4]; side * side];
    for b in 0..side {
        for a in (0..side).step_by(8) {
            let lanes = (side - a).min(8);
            let v = f(M8::of(core::array::from_fn(|k| k < lanes)), i32::lanes(|k| (a + k.min(lanes - 1)) as i32), b as i32);
            let parts = [v.x, v.y, v.z, v.w].map(U8::array);
            for k in 0..lanes {
                out[b * side + a + k] = parts.map(|p| p[k]);
            }
        }
    }
    out
}

fn grown(w: &World, g: &Given, border: i32, took: &mut f64) -> Vec<Cell> {
    let mut frame = g.frame.clone();
    frame.u_first.x -= border;
    frame.u_first.y -= border;
    let side = TILE + 2 * border as usize;
    let from = Instant::now();
    let mut s = places::eight::State::new(&frame, &w.world, &g.lattices, &MAP, &w.cells, &w.climate, &g.tiles, &g.slots);
    let out = square(side, |on, a, b| {
        s.grownCell(on, a, b);
        s.o
    });
    *took += from.elapsed().as_secs_f64();
    out
}

fn by_one(w: &World, g: &Given) -> Vec<Cell> {
    let mut s = places::one::State::new(&g.frame, &w.world, &g.lattices, &MAP, &w.cells, &w.climate, &g.tiles, &g.slots);
    (0..TILE * TILE)
        .map(|k| {
            s.grownCell((k % TILE) as i32, (k / TILE) as i32);
            s.o.array()
        })
        .collect()
}

fn vectors(c: &[Cell]) -> Vec<V4<u32>> {
    c.iter().map(|c| V4::from(*c)).collect()
}

/// The steps after: the roof, then under it; or what lies big, clear of both.
fn stood(w: &World, g: &Given, grown: &[Cell], trees: Option<&[Cell]>) -> Vec<Cell> {
    let mut frame = g.frame.clone();
    (frame.u_metric.x, frame.u_metric.y, frame.u_metric.z) = (g.metric[0] as f32, g.metric[1] as f32, g.metric[2] as f32);
    let (x, y) = (frame.u_first.x, frame.u_first.y);
    let cells = vectors(grown);
    if let Some(trees) = trees {
        (frame.u_first.x, frame.u_first.y) = (x - 2, y - 2);
        let (block, trees) = (Block_ { wide: 68, treesWide: 68, zero: 0, pad: 0 }, vectors(trees));
        let mut s = lies::eight::State::new(&frame, &w.world, &block, &cells, &trees);
        return square(TILE, |on, a, b| {
            s.liesCell(on, a, b);
            s.o
        });
    }
    (frame.u_first.x, frame.u_first.y) = (x - 3, y - 3);
    let block = Block_ { wide: 80, treesWide: 0, zero: 0, pad: 0 };
    let roofed = {
        let mut s = roof::eight::State::new(&frame, &w.world, &block, &cells);
        square(70, |on, a, b| {
            s.roofCell(on, a, b);
            s.o
        })
    };
    (frame.u_first.x, frame.u_first.y) = (x, y);
    let (block, roofed) = (Block_ { wide: 70, treesWide: 0, zero: 0, pad: 0 }, vectors(&roofed));
    let mut s = under::eight::State::new(&frame, &w.world, &block, &roofed);
    square(TILE, |on, a, b| {
        s.underCell(on, a, b);
        s.o
    })
}

#[derive(Default, Debug)]
struct Apart {
    today: usize,
    here: usize,
    missing: usize,
    added: usize,
    other: usize,
    high: f64,
}

/// Today's tile in its block, against ours: what stands in one and not in the other, what is another kind or age, how far apart their feet are.
fn compared(what: &str, today: &[Cell], ours: &[Cell], first: [usize; 2], t: &mut Apart) {
    // (A tree's kind, its age and its leaves; a thing's kind and its cover.)
    let mask = if what == "trees" { 0x1ffff } else { 0x7ff };
    for (k, b) in ours.iter().enumerate() {
        let a = today[(first[1] + k / TILE) % 256 * 256 + (first[0] + k % TILE) % 256];
        t.today += usize::from(a[3] != 0);
        t.here += usize::from(b[3] != 0);
        match (a[3] != 0, b[3] != 0) {
            (true, false) => t.missing += 1,
            (false, true) => t.added += 1,
            (true, true) => {
                t.other += usize::from(a[0] != b[0] || (a[2] >> 7) & mask != (b[2] >> 7) & mask);
                t.high = t.high.max(f64::from((f32::from_bits(a[1]) - f32::from_bits(b[1])).abs()));
            }
            _ => {}
        }
    }
}

#[test]
fn trees_and_stones_stand_where_today_s_do() {
    if today::folder().is_none() {
        return println!("today's answers are not here");
    }
    let mut all: HashMap<&str, Apart> = HashMap::new();
    let (mut took, mut tiles) = (0.0, 0);
    for seed in SEEDS {
        let at = |n: &str| format!("places/{seed}/map/{n}.f32");
        let Some(cells) = list::<[f32; 4]>(&at("cells")) else { continue };
        let world: World_ = bytemuck::pod_read_unaligned(&list::<u8>(&format!("rules/{seed}/world.u8")).unwrap());
        let w = World { world, cells: cells.into_iter().map(V4::from).collect(), climate: fours(&at("climate")) };
        for k in 1..12 {
            for what in ["trees", "big", "small"] {
                let g = given(seed, &format!("{k}.{what}"));
                let first = [g.frame.u_first.x as usize, g.frame.u_first.y as usize];
                tiles += 1;
                let made = match what {
                    "trees" => stood(&w, &g, &grown(&w, &g, 8, &mut took), None),
                    "big" => stood(&w, &g, &grown(&w, &g, 2, &mut took), Some(&grown(&w, &given(seed, &format!("{k}.trees")), 2, &mut 0.0))),
                    _ => {
                        let made = grown(&w, &g, 0, &mut took);
                        assert!(made == by_one(&w, &g), "{seed} {k}: eight are not as one");
                        made
                    }
                };
                let today: Vec<Cell> = list(&format!("places/{seed}/{k}.{what}.u32")).unwrap();
                compared(what, &today, &made, first, all.entry(what).or_default());
            }
        }
    }
    println!("{tiles} tiles, {:.1} ms each", took * 1000.0 / tiles as f64);
    for (what, t) in &all {
        println!("  {what}: {t:?}");
    }
    let _ = F8::all(0.0);
    for (what, t) in &all {
        assert!((t.missing + t.added + t.other) * 100 < t.today.max(1), "{what}: {t:?}");
    }
}
