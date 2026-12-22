//! A world's mushrooms, where they grow and how its block tells them (the plant maker's slice 4, docs/plant-maker-plan/05-mushrooms.md).
use std::sync::Arc;

use base::jobs::Pool;
use forms::flora::fungi::{Home, MOST, Mushroom};
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::crew::Crew;
use world::map::{gate_orbit_as_today, globe_plan};
use world::numbers::covers::{COVERS, Cover, covers_of};
use world::numbers::{Whose, fungi, sown};
use world::patch::trees::What;
use world::strewn::Strewn;
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

/// A world's mushrooms: four at most, no two of a form; its wood's only where it has woods, its meadows' where it has them, none on a world with
/// neither; the same seed the same; its block's rows read back as they were made, each a thing's kind of its own under 64, a small thing; none told
/// where none grow.
#[test]
fn a_world_s_mushrooms_are_its_woods_and_meadows_and_its_block_tells_them() {
    let (mut with, mut without) = (0, 0);
    for seed in 1..=16 {
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit_as_today(&env, seed), None).0;
        let whose = Whose { seed, env: &env, system: &system, body: &system.planet, saved: &world::numbers::UNSAVED };
        let (on, block) = (covers_of(&map), world::numbers::of(&whose, &map));
        let (grounds, all) = (fungi::grounds_of(&map, &on), fungi::of_map(&map, &whose));
        assert!(all == fungi::fungi_of(&map, &on, &whose), "{seed}: the same seed, the same mushrooms");
        assert_eq!(block.fungiMany_, all.len() as f32, "{seed}");
        assert_eq!(all.is_empty(), grounds.woods.is_none() && grounds.meadows.is_none(), "{seed}");
        if map.kit.no_plants > 0.5 || map.kit.no_water > 0.5 {
            assert!(all.is_empty(), "{seed}: mushrooms where nothing grows");
        }
        with += usize::from(!all.is_empty());
        without += usize::from(all.is_empty());
        assert!(all.len() <= MOST && all.iter().enumerate().all(|(i, k)| all[..i].iter().all(|o| o.form != k.form)), "{seed}");
        for (i, kind) in fungi::KINDS.into_iter().enumerate() {
            let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
            let Some(k) = all.get(i) else {
                assert!(fungi::sized(&block, kind).is_none(), "{seed}: a kind it has not");
                continue;
            };
            let sized = fungi::sized(&block, kind).expect("its row");
            assert!(near(sized[0], k.sized[0]) && near(sized[1], k.sized[1]) && kind < 64, "{seed}: {sized:?}");
            assert!(near(sown::size_of(&block, kind, 127), k.tall) && sown::room_of(&block, kind).is_none(), "{seed}");
            assert!((if k.home == Home::Woods { grounds.woods } else { grounds.meadows }).is_some(), "{seed}: {}", k.name());
        }
    }
    println!("{with} worlds with mushrooms, {without} without");
    assert!(with > 0 && without > 0);
}

/// Where world 3000 has woods and where it has meadows, counted as the game lists its small things over 60 m round of a dozen places of each: only kinds
/// that grow on that cover stand there, some a hectare under trees, fewer in grass, and there some in rings.
#[test]
fn mushrooms_stand_in_their_own_woods_and_meadows() {
    let pool = Pool::for_this_computer();
    let facts = Facts::new(Which::gate(3000)).expect("known");
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(facts), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let kinds = p.mapped.mushrooms();
    println!("world 3000's: {}", kinds.iter().map(Mushroom::name).collect::<Vec<_>>().join(", "));
    let (map, on) = (&p.mapped.map, covers_of(&p.mapped.map));
    let reach = 60.0;
    let hectares = std::f64::consts::PI * reach * reach / 1e4;
    let mut strewn = Strewn::new(map.size, What::Small);
    for home in [Home::Woods, Home::Meadows] {
        let its = |c: usize| on[c].is_some_and(|q| if home == Home::Woods { Cover::Map(q).wooded() >= 1.0 } else { q == world::map::covers::QuickBiome::Meadows });
        let cells: Vec<usize> = (0..on.len()).filter(|c| its(*c)).collect();
        let (mut stood, mut by) = (Vec::new(), [0usize; MOST]);
        for i in 0..12.min(cells.len()) {
            let (c, n) = (cells[(2 * i + 1) * cells.len() / 24], map.size);
            let middle = |v: usize| (v as f64 + 0.5) / n as f64;
            let up = p.globe.from_map(world::map::ways::face_way(c / (n * n), middle(c % n), middle(c / n % n)));
            assert!(strewn.hold(&p, up, reach, 99));
            let mut n = 0;
            for t in strewn.lying() {
                let Some(k) = fungi::KINDS.iter().position(|k| *k == t.kind) else { continue };
                let grass = !matches!(COVERS[usize::from(t.cover)], c if c.wooded() >= 1.0);
                assert_eq!(grass, kinds[k].home == Home::Meadows, "{} on cover {}", kinds[k].name(), t.cover);
                let way = t.way(&p);
                if (0..3).map(|k| (way[k] - up[k]).powi(2)).sum::<f64>().sqrt() * p.globe.radius < reach {
                    (n, by[k]) = (n + 1, by[k] + 1);
                }
            }
            stood.push(f64::from(n) / hectares);
        }
        let mean = stood.iter().sum::<f64>() / stood.len().max(1) as f64;
        println!("{home:?}, {} cells: {stood:.0?} a hectare, {mean:.0} on the mean; {by:?} of each kind", cells.len());
        assert!(cells.is_empty() || (1.0..200.0).contains(&mean), "{home:?}: {mean} a hectare");
    }
}
