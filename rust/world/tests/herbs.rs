//! A world's small plants, where they grow and how its block tells them (the plant maker's slice 7, docs/plant-maker-plan/10-small-plants.md).
use std::sync::Arc;

use base::jobs::Pool;
use forms::flora::herbs::{HOMES, Herb, MOST};
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::covers::QuickBiome as Q;
use world::map::crew::Crew;
use world::map::{gate_orbit, globe_plan};
use world::numbers::covers::{COVERS, Cover, covers_of};
use world::numbers::{Whose, herbs, sown};
use world::patch::trees::What;
use world::strewn::Strewn;
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

/// A world's small plants: twenty-two at most, each a thing's kind of its own, a part's first its part's; none where nothing grows; the same seed the
/// same; its block's rows read back as they were made; what a cover's part is told as, a kind that takes it in one of that cover's places.
#[test]
fn a_world_s_small_plants_are_its_places_and_its_block_tells_them() {
    let pool = Pool::for_this_computer();
    let grown = Crew(Some(&pool)).few(16, |k| {
        let seed = k as u32 + 1;
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit(&env, seed), None).0;
        let whose = Whose { seed, env: &env, system: &system, body: &system.planet, saved: &world::numbers::UNSAVED };
        let block = world::numbers::of(&whose, &map);
        let all = herbs::of_map(&map, &whose);
        assert!(all == herbs::of_map(&map, &whose), "{seed}: the same seed, the same plants");
        assert_eq!(block.herbMany_, all.len() as f32, "{seed}");
        if map.kit.no_plants > 0.5 || map.kit.no_water > 0.5 {
            assert!(all.is_empty(), "{seed}: plants where nothing grows");
        }
        assert!(all.len() <= MOST && all.iter().enumerate().all(|(i, k)| all[..i].iter().all(|o| o.0 != k.0) && herbs::KINDS.contains(&k.0)), "{seed}");
        for (kind, k) in &all {
            assert!(all.iter().filter(|o| o.1.part == k.part).any(|o| o.0 == usize::from(k.part)), "{seed}: its part's own number, {}", k.name());
            let near = |a: f64, b: f64| (a - b).abs() < 1e-5;
            assert!(near(sown::size_of(&block, *kind, 0), k.sized[0]) && near(sown::size_of(&block, *kind, 127), k.tall), "{seed}: {}", k.name());
            assert_eq!(sown::room_of(&block, *kind).is_none(), k.low(), "{seed}: {}", k.name());
        }
        for kind in herbs::KINDS {
            assert_eq!(herbs::which(&block, kind), all.iter().any(|k| k.0 == kind), "{seed}: {kind}");
        }
        for (c, cover) in COVERS.into_iter().enumerate() {
            for (p, part) in herbs::KINDS.into_iter().enumerate() {
                let i = c * MOST + p;
                let told = [block.herbHere_[i / 4].x, block.herbHere_[i / 4].y, block.herbHere_[i / 4].z, block.herbHere_[i / 4].w][i % 4] as usize;
                let own = herbs::at(&all, cover, part as u8);
                assert_eq!(told, own.unwrap_or(0), "{seed}: {part} on {cover:?}");
                let takes = |k: &Herb| k.takes.iter().any(|t| usize::from(t.1) == part && HOMES[t.0].needs().iter().any(|n| n.0 == t.1));
                assert!(own.is_none_or(|n| all.iter().any(|k| k.0 == n && takes(&k.1))), "{seed}: {part} on {cover:?}");
            }
        }
        !all.is_empty()
    });
    let with = grown.iter().filter(|g| **g).count();
    let without = grown.len() - with;
    println!("{with} worlds with small plants, {without} without");
    assert!(with > 0 && without > 0);
}

/// Where a world has each of its covers, counted as the game lists its things round three places of it: only kinds that take a part
/// on that cover stand there, each on its own cells, as big as it is made; a believable number a hectare: in woods, ferns in full clumps, a few a square metre
/// (the owner, 2026-12-27: "much denser"); in fields of flowers as many, and on open ground out of them no more than there were.
#[test]
fn small_plants_stand_in_their_own_covers() {
    let pool = Pool::for_this_computer();
    for seed in [3000, 66] {
        let facts = Facts::new(Which::gate(seed)).expect("known");
        let p = Placed::new(Arc::new(Mapped::new(Arc::new(facts), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
        let kinds = p.mapped.herbs();
        println!("\nworld {seed}: {}", kinds.iter().map(|(n, k)| format!("{n} {} {:.2} m", k.name(), k.tall)).collect::<Vec<_>>().join(", "));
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
                let mut fielded = 0;
                let looked = 3.min(cells.len());
                for i in 0..looked {
                    let (cell, middle) = (cells[(2 * i + 1) * cells.len() / 6], |v: usize| (v as f64 + 0.5) / n as f64);
                    let up = p.globe.from_map(world::map::ways::face_way(cell / (n * n), middle(cell % n), middle(cell / n % n)));
                    assert!(strewn.hold(&p, up, reach, 99));
                    for t in strewn.lying() {
                        let Some(k) = kinds.iter().position(|k| k.0 == t.kind) else {
                            assert!(!herbs::KINDS.contains(&t.kind), "{seed}: today's {}", t.kind);
                            continue;
                        };
                        let on = COVERS[usize::from(t.cover)];
                        let rim = usize::from(kinds[k].1.part) == 36;
                        assert!(kinds[k].1.low() == (what == What::Small) && (rim || herbs::KINDS.iter().any(|p| herbs::at(&kinds, on, *p as u8) == Some(t.kind))), "{seed}: kind {} on {on:?}", t.kind);
                        assert!(t.size <= kinds[k].1.tall + 1e-6 && t.size >= kinds[k].1.sized[0] - 1e-6, "{seed}: {} m", t.size);
                        let way = t.way(&p);
                        let near = (0..3).map(|a| (way[a] - up[a]).powi(2)).sum::<f64>().sqrt() * p.globe.radius < reach;
                        let here = near && usize::from(t.cover) == c;
                        by[k] += usize::from(here);
                        fielded += usize::from(here && t.field);
                    }
                }
                let there: usize = by.iter().sum();
                let said = if looked > 0 {
                    let each: Vec<String> = kinds.iter().zip(by).filter(|(_, m)| *m > 0).map(|(k, m)| format!("{} {:.0}", k.1.name(), m as f64 / looked as f64 / hectares)).collect();
                    format!("{what:?} on {q:?}: {} a hectare", if each.is_empty() { "none".into() } else { each.join(", ") })
                } else {
                    String::new()
                };
                let wood = matches!(q, Q::Taiga | Q::Woods | Q::Jungle | Q::EvergreenForest | Q::TemperateRainforest);
                let most = if what == What::Big { 150.0 } else if wood { 50_000.0 } else { 4000.0 };
                let each = |many: usize| many as f64 / looked.max(1) as f64 / hectares;
                assert!(each(there - fielded) <= most && each(fielded) <= 50_000.0, "{seed}: {there} on {q:?}, {fielded} of them in fields");
                said
            });
            said.iter().filter(|s| !s.is_empty()).for_each(|s| println!("{s}"));
        }
    }
}
