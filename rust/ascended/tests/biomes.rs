//! The Nature Viewer by biome (the owner, 2026-12-22: "the nature viewer should have a "by biome" option, listing you the biomes of the chosen
//! planet and showing the nature of a specific biome when selected"; `ascended::families::biomes`).

/// By biome: the world's biomes are its land's, the most of it first, their shares its whole land; each place of one is on it, the deepest
/// first, each apart from the others; what grows in each its own. A wood's places as the view goes to them, the thickest first, a wood at the
/// first; another's as they were.
#[test]
fn a_world_s_biomes_are_its_land_s() {
    use ascended::families::biomes::{PLACES, biomes, standing};
    use world::worlds::{Facts, Mapped, Placed, Stand, Which};
    let pool = base::jobs::Pool::for_this_computer();
    let crew = || world::map::crew::Crew(Some(&pool));
    let p = Placed::new(std::sync::Arc::new(Mapped::new(std::sync::Arc::new(Facts::new(Which::gate(3000)).expect("world 3000")), crew())), Stand::Drawn, crew());
    let m = &p.mapped;
    let (map, seed) = (&m.map, m.facts.seed);
    let covers = world::numbers::covers::covers_of(map);
    let all = biomes(map, m.grass().as_ref(), seed);
    for b in &all {
        println!("{:?}: {:.1} %, {} places, wooded {}, grass {:?}, under its trees {:?}", b.biome, 100.0 * b.share, b.places.len(), b.wooded, b.grass, b.shade);
    }
    assert!(all.len() >= 4, "world 3000 has several biomes");
    assert!((all.iter().map(|b| b.share).sum::<f64>() - 1.0).abs() < 1e-9);
    assert!(all.windows(2).all(|w| w[0].share >= w[1].share), "the most of its land first");
    for b in &all {
        assert!(!b.places.is_empty() && b.places.len() <= PLACES, "{:?}", b.biome);
        let ways: Vec<[f64; 3]> = b.places.iter().map(|[lat, lon]| world::other_world::way_on_planet(seed, *lat, *lon)).collect();
        for (k, w) in ways.iter().enumerate() {
            assert_eq!(covers[world::map::ways::cell_of(*w, map.size)], Some(b.biome), "a place of {:?} is on it", b.biome);
            assert!(ways[..k].iter().all(|v| world::map::ways::angle(*v, *w) >= 0.087), "apart");
        }
    }
    assert!(all.iter().any(|b| b.wooded >= 1.0 && b.shade.is_some()), "a wood, with its grass under its trees");
    assert!(all.iter().any(|b| !b.grass.is_empty()), "grass on its open ground");
    let wood = all.iter().find(|b| b.biome == world::map::covers::QuickBiome::Woods).expect("world 3000's woods");
    let stood = standing(&p, wood);
    println!("its woods' places: {stood:?}");
    assert_eq!(stood.len(), wood.places.len());
    assert!(stood.windows(2).all(|w| w[0].1 >= w[1].1) && stood[0].1 > 1000, "the thickest first, a wood: {stood:?}");
    let open = all.iter().find(|b| b.wooded == 0.0).expect("an open biome");
    assert!(standing(&p, open).iter().enumerate().all(|(k, (at, _))| *at == k), "the deepest first");
}
