//! A world's load, held to its parts (docs/systems/a-worlds-load.md): how many of each thing it makes and how long each may take, first with nothing
//! kept, then with all the first one kept. The times are three to five times what they were on the owner's machine (2026-12-23), left to a busy one: past
//! them a part has grown by much, and the load with it. `desk --world=3000 --load` tells the whole of it.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::{Path, PathBuf};

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use world::worlds::Which;

/// Its jobs by the file they are asked in: how many at the most, how long one may take on the average, ms: made; read.
const PARTS: [(&str, usize, [f64; 2]); 4] = [("afield.rs", 1500, [300.0, 40.0]), ("specked.rs", 420, [400.0, 40.0]), ("squares.rs", 280, [500.0, 80.0]), ("pool.rs", 180, [400.0, 400.0])];

/// World 3000 loaded behind its screen, its cache's folder this one: each part's jobs and their time all told, ms; how long till all was there, s; and
/// the share of its first view's points that are plainly others five seconds later: what came late, seen.
fn loaded(card: &desk::card::Card, cache: &Path) -> ([(usize, f64); 4], f64, f64) {
    let pool = Pool::for_this_computer();
    let from = From { hour: Some(10.0), now: Some(1.797e12), cache: Some(cache.into()), ..From::default() };
    let trust = open::trust(card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settle_anew(&pool);
    let began = std::time::Instant::now();
    while f.loading().is_some() {
        f.frame(card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
        assert!(began.elapsed().as_secs() < 90, "still waits for {:?}", f.waited().into_iter().filter(|w| w.0).map(|w| w.1).collect::<Vec<_>>());
    }
    let took = began.elapsed().as_secs_f64();
    let first = desk::bench::picture(card, &mut scene).expect("its first view");
    for _ in 0..300 {
        f.frame(card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    }
    let later = desk::bench::picture(card, &mut scene).expect("its view later");
    let other = first.chunks(4).zip(later.chunks(4)).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 24)).count();
    let of = |file: &str| f.load.jobs.iter().filter(|w| w.place.file().ends_with(file)).fold((0, 0.0), |(n, t), w| (n + w.jobs, t + w.took.as_secs_f64() * 1000.0));
    (PARTS.map(|p| of(&format!("\\{}", p.0).replace('\\', std::path::MAIN_SEPARATOR_STR))), took, other as f64 / (first.len() / 4) as f64)
}

#[test]
fn a_load_holds_to_its_parts() {
    let Some(card) = common::card(false) else { return };
    let cache = std::env::temp_dir().join(format!("stargate-load-{}", std::process::id()));
    let both = [0, 1].map(|_| loaded(&card, &cache));
    std::fs::remove_dir_all(&cache).expect("its folder");
    for (k, (parts, took, late)) in both.iter().enumerate() {
        println!("{}: {took:.1} s; {:.2} % of its first view others five seconds later", ["nothing kept", "all kept"][k], late * 100.0);
        assert!(*late < 0.02, "{:.1} % of its first view came later", late * 100.0);
        for ((file, most, slow), (jobs, ms)) in PARTS.iter().zip(parts) {
            let each = ms / (*jobs).max(1) as f64;
            println!("  {file}: {jobs} of {each:.1} ms");
            assert!((1..=*most).contains(jobs), "{file}: {jobs} jobs, {most} at the most");
            assert!(each < slow[k], "{file}: {each:.1} ms each, under {} looked for", slow[k]);
        }
    }
    // (Its tiles, by far the most of it, read and not made.)
    let tiles = both.map(|(parts, ..)| parts[0].1 + parts[1].1);
    assert!(tiles[1] < 0.4 * tiles[0], "what stands: {:.1} s of the jobs' time made, {:.1} read", tiles[0] / 1000.0, tiles[1] / 1000.0);
}
