//! The gates to test on (`world::tried`) stand on what the address book lists them for.
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use world::map::crew::Crew;
use world::tried::{For, gates, stood};
use world::worlds::{Facts, Ground, Mapped, Own, Placed, Stand, Which};

/// So much of the ground round one is the same, at the least.
const INSIDE: f64 = 0.5;

fn wrong((what, seed): (For, u32), own: &mut Own) -> Option<String> {
    let said = |why: String| Some(format!("{}, world {seed}: {why}", what.name()));
    let Some(facts) = Facts::new(Which::gate(seed)) else { return said("no such world".into()) };
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(facts), Crew(None))), Stand::Drawn, Crew(None));
    let Some(s) = stood(&p, &mut Ground::new(p.mapped.map.size), own) else { return said("its ground cannot be read".into()) };
    if !s.is(what) {
        return said(format!("it stands on {:?}, in {:?}", s.cover, s.biome));
    }
    (s.inside(what) < INSIDE).then(|| said(format!("at its edge, {:.2} of its ground", s.inside(what)))).flatten()
}

#[test]
fn each_stands_on_what_it_is_listed_for() {
    let (all, next) = (gates().collect::<Vec<_>>(), AtomicUsize::new(0));
    assert!(all.len() > 30, "{} listed", all.len());
    let mut seeds: Vec<u32> = all.iter().map(|g| g.1).collect();
    seeds.sort_unstable();
    seeds.dedup();
    assert_eq!(seeds.len(), all.len(), "a world is listed twice");
    let one = || {
        let (mut own, mut out) = (Own::default(), Vec::new());
        while let Some(g) = all.get(next.fetch_add(1, Ordering::Relaxed)) {
            out.extend(wrong(*g, &mut own));
        }
        out
    };
    let wrong: Vec<String> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..4).map(|_| s.spawn(one)).collect();
        hands.into_iter().flat_map(|h| h.join().expect("a hand")).collect()
    });
    assert!(wrong.is_empty(), "the land has moved: find them again (the top of rust/world/examples/gates_to_test.rs)\n{}", wrong.join("\n"));
}
