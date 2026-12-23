//! What a tile of trees is given, worked out from the Rust's own map, against what today's game hands its card (tools/today/answers/grown.ts).
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::time::Instant;

use base::bytemuck::{Pod, Zeroable, bytes_of};
use base::jobs::Pool;
use base::num::Part;
use rules::environment::seeded_planet;
use rules::system::star_system;
use today::{Value, lines, value};
use world::given::{Frame, Lattices};
use world::map::{gate_orbit, globe_plan};
use world::patch::{Carved, Globe};
use world::patch::trees::{Tile, What, give};

fn reals(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|v| v.as_f64().unwrap_or(0.0)).collect()
}
/// A part's numbers as the block holds them.
fn held<T: Pod>(block: &T, parts: &[Part], name: &str) -> (Vec<f64>, bool) {
    let p = parts.iter().find(|p| p.name == name).unwrap();
    let bytes = bytes_of(block);
    let one = |k: usize| {
        let at = p.at + k / p.each * p.step + k % p.each * 4;
        let four: [u8; 4] = bytes[at..at + 4].try_into().unwrap();
        if p.whole { f64::from(i32::from_le_bytes(four)) } else { f64::from(f32::from_le_bytes(four)) }
    };
    ((0..p.each * p.many).map(one).collect(), p.whole)
}

#[test]
fn a_tile_is_given_what_today_s_is() {
    if today::folder().is_none() {
        return println!("today's answers are not here");
    }
    let pool = Pool::for_this_computer();
    let (mut apart, mut took, mut tiles) = (BTreeMap::<String, (usize, f64)>::new(), 0.0, 0);
    // (Not on worlds of plates, 3000, 114 and 66: their mountains left today's on purpose, docs/rust-plan/18.)
    for seed in [41, 6, 86, 161, 107] {
        let head = lines(&format!("places/{seed}.jsonl")).unwrap().swap_remove(0);
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, 96, &gate_orbit(&env, seed), Some(&pool)).0;
        let globe = Globe::new(&map, reals(&head["turn"]).try_into().unwrap(), head["sea"].as_f64().unwrap(), Carved::default());
        for k in 1..12 {
            for (what, name) in [(What::Trees, "trees"), (What::Big, "big"), (What::Small, "small")] {
                let v = value(&format!("places/{seed}/{k}.{name}.numbers.json")).unwrap();
                let told = v["told"].as_object().unwrap();
                let whole = |n: &str| v[n].as_i64().unwrap() as i32;
                let tile = Tile { face: reals(&told["u_face"])[0] as usize, i: whole("ti"), j: whole("tj"), what };
                let (mut f, mut l) = (Box::new(Frame::zeroed()), Lattices::zeroed());
                let from = Instant::now();
                globe.give(&mut f);
                give(&globe, tile, 0, reals(&told["u_high"])[0], &mut f, &mut l);
                took += from.elapsed().as_secs_f64();
                tiles += 1;
                for (n, values) in told {
                    let (mut ours, whole) = match n.as_str() {
                        "u_cell" => held(&l, Lattices::PARTS, "cell"),
                        "u_in" => held(&l, Lattices::PARTS, "within"),
                        _ => held(&*f, Frame::PARTS, n),
                    };
                    // (Lists of two or three a row, four apart in their block.)
                    match n.as_str() {
                        "u_cell" | "u_in" => ours = ours.chunks_exact(4).flat_map(|c| c[..3].to_vec()).collect(),
                        "u_local" | "u_inBase" => ours = ours.chunks_exact(4).flat_map(|c| c[..2].to_vec()).collect(),
                        _ => {}
                    }
                    let theirs = reals(values);
                    for (a, b) in theirs.iter().zip(&ours) {
                        let off = if whole { (a - b).abs() } else { (f64::from(*a as f32) - b).abs() / a.abs().max(1.0) };
                        let e = apart.entry(n.clone()).or_default();
                        e.1 = e.1.max(off);
                        if off > 1e-6 {
                            e.0 += 1;
                            assert!(
                                e.0 > 3 || {
                                    println!("{seed} {k} {name} {n}: {a} and {b}");
                                    true
                                }
                            );
                        }
                    }
                }
            }
        }
    }
    println!("{tiles} tiles, {:.0} us each", took * 1e6 / f64::from(tiles));
    let wrong: Vec<_> = apart.iter().filter(|(_, v)| v.0 > 0).collect();
    println!("{apart:?}");
    assert!(wrong.is_empty(), "{wrong:?}");
}
