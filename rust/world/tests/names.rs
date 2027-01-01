//! What all that grows and lies on a world is called (`world::numbers::names`, docs/rust-plan/35-the-first-loop/08-names.md). To read some worlds' names whole:
//! `STARGATE_NAMES=3000,114 cargo test -p world --test names -- --nocapture`.
use std::collections::HashMap;

use base::jobs::Pool;
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::crew::Crew;
use world::map::{gate_orbit, globe_plan};
use world::numbers::names::{Called, Names, names_of};
use world::numbers::{Whose, bushes, fungi, herbs, remains, stones};

fn names(seed: u32, told: impl Fn(&world::map::GlobeMap, &Whose, &Names)) -> Names {
    let env = seeded_planet(seed);
    let system = star_system(&env, seed);
    let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit(&env, seed), None).0;
    let whose = Whose { seed, env: &env, system: &system, body: &system.planet, saved: &world::numbers::UNSAVED };
    let names = names_of(&map, &whose);
    told(&map, &whose, &names);
    names
}

/// Each kind a world grows or strews has its two names, but its termites' mounds; no two of what grows share either, whatever their families, but the
/// parts of a tree with it; the same seed the same; its stones of one rock, one name.
#[test]
fn all_that_grows_and_lies_is_named() {
    let pool = Pool::for_this_computer();
    let asked: Vec<u32> = std::env::var("STARGATE_NAMES").map_or(Vec::new(), |s| s.split(',').filter_map(|n| n.trim().parse().ok()).collect());
    let seeds: Vec<u32> = if asked.is_empty() { (1..=16).collect() } else { asked.clone() };
    let all = Crew(Some(&pool)).few(seeds.len(), |i| {
        names(seeds[i], |map, whose, n| {
            let seed = whose.seed;
            let things = (bushes::KINDS.iter().take(bushes::of_map(map, whose).len()).copied())
                .chain(herbs::of_map(map, whose).iter().map(|k| k.0))
                .chain(fungi::KINDS.iter().take(fungi::of_map(map, whose).len()).copied())
                .chain(stones::KINDS.iter().take(stones::of_map(map, whose).len()).copied());
            for k in things {
                assert!(n.of(Called::Thing(k)).is_some(), "World {seed}: thing {k} has no name");
            }
            let mounds = [23, 58].map(|k| n.of(Called::Thing(k)).is_some());
            assert!(mounds == [false; 2] && remains::kind_of(::forms::flora::remains::Form::Nest) == 23);
            assert_eq!(names_of(map, whose).all, n.all, "World {seed}: the same again");
        })
    });
    let (mut grown, mut twice) = (0, 0);
    for (seed, n) in seeds.iter().zip(&all) {
        if !asked.is_empty() {
            println!("\nWorld {seed}");
            n.all.iter().for_each(|(what, n)| println!("  {:<34} {:<34} {what:?}", n.plain, n.latin));
        }
        let rock = |w: &Called| matches!(w, Called::Thing(k) if stones::KINDS.contains(k));
        let part = |p: &str| ["Breathing roots", "Aerial roots", "Stump", "Driftwood", "Uprooted foot"].contains(&p);
        let (mut latin, mut plain) = (HashMap::new(), HashMap::new());
        for (what, name) in n.all.iter().filter(|(w, n)| !rock(w) && !part(&n.plain) && *w != Called::Thing(world::numbers::creeping::KIND)) {
            assert!(latin.insert(name.latin.clone(), *what).is_none(), "World {seed}: two are {}", name.latin);
            twice += usize::from(plain.insert(name.plain.clone(), *what).is_some());
            grown += 1;
        }
        let places: HashMap<&str, &str> = n.all.iter().filter(|(w, _)| rock(w)).filter_map(|(_, n)| n.latin.split_once(' ')).map(|(place, rock)| (rock, place)).collect();
        for (_, n) in n.all.iter().filter(|(w, _)| rock(w)) {
            assert_eq!(n.latin.split_once(' ').map(|(p, r)| places[r] == p), Some(true), "World {seed}: one rock, one name");
        }
    }
    println!("{grown} that grow on {} worlds, {twice} of them with a plain name another has", seeds.len());
    assert!(grown > 0 && 50 * twice <= grown, "{twice} of {grown} share a plain name");
}
