//! A place found by what it is (`desk::driven::finds`): each of the 32 covers, on a world that has it.
#![cfg(feature = "driven")]
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use desk::displays::heights::Reads;
use desk::driven::finds::{Sought, sought};
use world::map::crew::Crew;
use world::numbers::covers::COVERS;
use world::sky::seasons::{Year, snowed, warmth};
use world::tried::{For, gates, ground};
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

/// Worlds tried for a cover no test gate stands on: the first has great fresh lakes in warm, wet woods.
const OTHERS: [u32; 7] = [107_373, 3000, 20, 1021, 7, 42, 512];

fn placed(seed: u32) -> Option<Arc<Placed>> {
    let mapped = Mapped::new(Arc::new(Facts::new(Which::gate(seed))?), Crew(None));
    Some(Arc::new(Placed::new(Arc::new(mapped), Stand::Drawn, Crew(None))))
}
/// Whether it is found on one of those worlds, and is that very cover where it is said to be; if not, why.
fn wrong(k: usize) -> Option<String> {
    let (c, name) = (COVERS[k], ground(COVERS[k]));
    let own = gates().find(|(f, _)| *f == For::Ground(c)).map(|g| g.1);
    let s = Sought::read(&name).ok()?;
    let mut why = Vec::new();
    for seed in own.into_iter().chain(OTHERS) {
        let Some(p) = placed(seed) else { continue };
        match sought(&p, &s, (p.gate.place.up, 0.0), &mut Reads::default(), &|| true) {
            Ok(f) => {
                let there = Reads::default().here(&p, f.at).map(|h| h.cover);
                return (there != Some(c)).then(|| format!("{name}, world {seed}: {there:?} there, told as {}", f.says));
            }
            Err(e) => why.push(format!("world {seed}: {e}")),
        }
    }
    Some(format!("{name}: {}", why.join("; ")))
}

#[test]
fn every_cover_is_found_where_it_is() {
    let next = AtomicUsize::new(0);
    let one = || {
        let mut out = Vec::new();
        while let Some(k) = Some(next.fetch_add(1, Ordering::Relaxed)).filter(|k| *k < COVERS.len()) {
            out.extend(wrong(k));
        }
        out
    };
    let wrong: Vec<String> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..4).map(|_| s.spawn(one)).collect();
        hands.into_iter().flat_map(|h| h.join().expect("a hand")).collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Snow is found where it lies at that time of the year, its north's summer and its winter: the years told from the middle of summer are no measure of how much
/// of a summer it is (ticket 302: in the middle of winter, green grass was told as snow).
#[test]
fn snow_is_found_where_it_lies_now() {
    let p = placed(3000).expect("a gate's world");
    let s = Sought::read("the nearest snow").expect("asked as a player would");
    for years in [0.0, 0.5] {
        let f = sought(&p, &s, (p.gate.place.up, years), &mut Reads::default(), &|| true).expect("snow");
        let here = Reads::default().here(&p, f.at).expect("land");
        let year = Year::at(years, true);
        assert!(snowed(&here, year), "{years}: {:.1} °C at {}", warmth(&here, year), f.says);
    }
}
