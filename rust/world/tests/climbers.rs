//! What climbs a world's trees (the plant maker's slice 8, docs/plant-maker-plan/11-vines-and-lianas.md): which kinds carry it, by their place.
use forms::climbers::{FORMS, Form};
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::{gate_orbit_as_today, globe_plan};
use world::numbers::kinds::Kind;
use world::numbers::trees::trees_of;

/// Forty worlds: some of their trees climbed, and none on a world without trees; no palm, tree fern, bamboo or cactus carries any, and a needled tree but beards and
/// shelves; no form twice on a tree; the same seed the same; every form somewhere.
#[test]
fn a_world_s_trees_carry_what_their_place_lets_climb() {
    let (mut worlds, mut climbed, mut kinds) = (0, 0, 0);
    let mut seen = [0usize; 9];
    for seed in 1..=40 {
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit_as_today(&env, seed), None).0;
        let own = || trees_of(&map, 0, seed, &env, &system, &system.planet);
        let Some(t) = own() else { continue };
        worlds += 1;
        let of = |t: &world::numbers::trees::WorldTrees| t.wholes.iter().map(|w| w.matter.climbers).collect::<Vec<_>>();
        assert!(own().is_some_and(|again| of(&again) == of(&t)), "{seed}: the same seed, the same climbers");
        climbed += usize::from(of(&t).iter().any(Option::is_some));
        for ((kind, _), w) in t.species.iter().zip(&t.wholes) {
            kinds += 1;
            let its: Vec<Form> = w.matter.climbers.iter().flat_map(|c| c.all.iter().flatten()).map(|c| c.form).collect();
            assert!(its.iter().enumerate().all(|(i, f)| !its[..i].contains(f)), "{seed} {kind:?}: {its:?}");
            match kind {
                Kind::Spruce | Kind::Larch | Kind::Pine => assert!(its.iter().all(|f| matches!(f, Form::Beard | Form::Shelf)), "{seed} {kind:?}: {its:?}"),
                Kind::Palm | Kind::TreeFern | Kind::ColumnCactus | Kind::Bamboo => assert!(its.is_empty(), "{seed} {kind:?}: {its:?}"),
                _ => {}
            }
            its.iter().for_each(|f| seen[*f as usize] += 1);
        }
    }
    println!("{climbed} worlds of {worlds} with climbed trees, {kinds} kinds: {:?}", FORMS.map(|f| (f.name(), seen[f as usize])));
    assert!(climbed > 0 && climbed < worlds && seen.iter().all(|n| *n > 0));
}
