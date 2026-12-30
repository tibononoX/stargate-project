//! A world's bushes, where they grow and how its block tells them (the plant maker's slice 6, docs/plant-maker-plan/09-bushes.md).
use std::sync::Arc;

use base::jobs::Pool;
use forms::flora::shrubs::{MOST, Shrub};
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::crew::Crew;
use world::map::{gate_orbit, globe_plan};
use world::numbers::covers::{COVERS, Cover, covers_of};
use world::numbers::{Whose, bushes, sown};
use world::patch::trees::What;
use world::strewn::Strewn;
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

/// A world's bushes: eight at most, no two of a form; none where nothing grows; on every cover that has some, one tall kind and one low at most; the
/// same seed the same; its block's rows read back as they were made, each a thing's kind of its own under 64.
#[test]
fn a_world_s_bushes_are_its_places_and_its_block_tells_them() {
    let pool = Pool::for_this_computer();
    let grown = Crew(Some(&pool)).few(16, |k| {
        let seed = k as u32 + 1;
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit(&env, seed), None).0;
        let whose = Whose { seed, env: &env, system: &system, body: &system.planet, saved: &world::numbers::UNSAVED };
        let (on, block) = (covers_of(&map), world::numbers::of(&whose, &map));
        let all = bushes::of_map(&map, &whose);
        assert!(all == bushes::bushes_of(&map, &on, &whose), "{seed}: the same seed, the same bushes");
        assert_eq!(block.bushMany_, all.len() as f32, "{seed}");
        if map.kit.no_plants > 0.5 || map.kit.no_water > 0.5 {
            assert!(all.is_empty(), "{seed}: bushes where nothing grows");
        }
        assert!(all.len() <= MOST && all.iter().enumerate().all(|(i, k)| all[..i].iter().all(|o| o.form != k.form)), "{seed}");
        for c in COVERS {
            for low in [false, true] {
                let there: Vec<&str> = all.iter().filter(|k| k.low() == low && bushes::grows_on(k, c)).map(Shrub::name).collect();
                assert!(there.len() <= 1, "{seed}: {there:?} on {c:?}");
            }
        }
        for (i, kind) in bushes::KINDS.into_iter().enumerate() {
            let near = |a: f64, b: f64| (a - b).abs() < 1e-5;
            let Some(k) = all.get(i) else {
                assert!(bushes::sized(&block, kind).is_none(), "{seed}: a kind it has not");
                continue;
            };
            assert!(near(sown::size_of(&block, kind, 0), k.sized[0]) && near(sown::size_of(&block, kind, 127), k.tall) && kind < 64, "{seed}: {}", k.name());
            assert_eq!(sown::room_of(&block, kind).is_none(), k.low(), "{seed}: {}", k.name());
        }
        !all.is_empty()
    });
    let with = grown.iter().filter(|g| **g).count();
    let without = grown.len() - with;
    println!("{with} worlds with bushes, {without} without");
    assert!(with > 0 && without > 0);
}

/// Where a world has each of its covers, counted as the game lists its things round three places of it: only kinds that grow on that cover stand there,
/// a believable number a hectare; a wood's edge, a taiga, a savanna, a desert and a heath each with some, where the world has them.
#[test]
fn bushes_stand_in_their_own_covers() {
    let pool = Pool::for_this_computer();
    for seed in [3000, 66] {
        let facts = Facts::new(Which::gate(seed)).expect("known");
        let p = Placed::new(Arc::new(Mapped::new(Arc::new(facts), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
        let kinds = p.mapped.bushes();
        println!("\nworld {seed}: {}", kinds.iter().map(|k| format!("{} {:.2} m", k.name(), k.tall)).collect::<Vec<_>>().join(", "));
        let (n, on) = (p.mapped.map.size, covers_of(&p.mapped.map));
        for what in [What::Big, What::Small] {
            let reach = if what == What::Small { 40.0 } else { 150.0 };
            let hectares = std::f64::consts::PI * reach * reach / 1e4;
            // (Each cover's places by whichever thread is free, its ground held anew.)
            let said = Crew(Some(&pool)).few(COVERS.len(), |c| {
                let Cover::Map(q) = &COVERS[c] else { return String::new() };
                let mut strewn = Strewn::new(n, what);
                let cells: Vec<usize> = (0..on.len()).filter(|i| on[*i] == Some(*q)).collect();
                let mut by = [0usize; MOST];
                let looked = 3.min(cells.len());
                for i in 0..looked {
                    let (cell, middle) = (cells[(2 * i + 1) * cells.len() / 6], |v: usize| (v as f64 + 0.5) / n as f64);
                    let up = p.globe.from_map(world::map::ways::face_way(cell / (n * n), middle(cell % n), middle(cell / n % n)));
                    assert!(strewn.hold(&p, up, reach, 99));
                    for t in strewn.lying() {
                        let Some(k) = bushes::KINDS.iter().position(|k| *k == t.kind) else { continue };
                        let on = COVERS[usize::from(t.cover)];
                        assert!(k < kinds.len() && kinds[k].low() == (what == What::Small) && bushes::grows_on(&kinds[k], on), "{seed}: kind {} on {on:?}", t.kind);
                        assert!(t.size <= kinds[k].tall + 1e-6 && t.size >= kinds[k].sized[0] - 1e-6, "{seed}: {} m", t.size);
                        let way = t.way(&p);
                        let near = (0..3).map(|a| (way[a] - up[a]).powi(2)).sum::<f64>().sqrt() * p.globe.radius < reach;
                        by[k] += usize::from(near && usize::from(t.cover) == c);
                    }
                }
                let there: usize = by.iter().sum();
                let said = if looked > 0 {
                    let each: Vec<String> = kinds.iter().zip(by).filter(|(_, m)| *m > 0).map(|(k, m)| format!("{} {:.0}", k.name(), m as f64 / looked as f64 / hectares)).collect();
                    format!("{what:?} on {q:?}: {} a hectare", if each.is_empty() { "none".into() } else { each.join(", ") })
                } else {
                    String::new()
                };
                let most = if what == What::Small { 2500.0 } else { 150.0 };
                assert!(there as f64 / looked.max(1) as f64 / hectares <= most, "{seed}: {there} on {q:?}");
                said
            });
            said.iter().filter(|s| !s.is_empty()).for_each(|s| println!("{s}"));
        }
    }
}
