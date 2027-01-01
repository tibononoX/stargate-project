//! A world's bamboo, and the forest it stands in (docs/plant-maker-plan/03-bamboo.md): its monsoon forests', or a mountain's in its cloud forests.
use forms::flora::culms::BambooForm;
use forms::species::Build;
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::{gate_orbit, globe_plan};
use world::numbers::Whose;
use world::numbers::covers::covers_of;
use world::numbers::kinds::Kind;
use world::numbers::own_forms::{CLOUDED, forms_of};
use world::numbers::trees::{forms_on, roles_by, trees_of};

/// One bamboo a world, of the forest it has more of: a mountain's where that is cloud forest, its place as cool; its block tells the card's rules the
/// same. Both sorts of worlds met, and none where there is neither forest.
#[test]
fn a_world_s_bamboo_is_of_its_larger_forest() {
    let (mut clouds, mut monsoons, mut neither) = (Vec::new(), Vec::new(), 0);
    for seed in 1..=60 {
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit(&env, seed), None).0;
        let Some(t) = trees_of(&map, forms_of(seed), seed, &env, &system, &system.planet) else { continue };
        let covers = covers_of(&map);
        let forms = forms_on(&map, forms_of(seed), &covers);
        assert!(t.forms == forms && forms & !CLOUDED == forms_of(seed), "{seed}");
        let whose = Whose { seed, env: &env, system: &system, body: &system.planet, saved: &world::numbers::UNSAVED };
        assert_eq!(world::numbers::with(&whose, &map, Some(&t), None).forms_, forms, "{seed}: its block");
        let own = t.species.iter().zip(&t.wholes).find(|((k, _), _)| *k == Kind::Bamboo).map(|(_, w)| match w.build {
            Build::Culms { culms } => culms.form,
            _ => panic!("{seed}: a bamboo of another make"),
        });
        let role = roles_by(&map, forms, &covers).into_iter().find(|(k, _)| *k == Kind::Bamboo).map(|(_, r)| r);
        assert_eq!(own.is_some(), role.is_some(), "{seed}");
        match (own, role) {
            (Some(form), Some(role)) if forms & CLOUDED != 0 => {
                assert!(form == BambooForm::Mountain && role.place.mean() < 21.0, "{seed}: {form:?} at {:.0} °C in its cloud forests", role.place.mean());
                clouds.push(seed);
            }
            (Some(_), _) => monsoons.push(seed),
            _ => neither += 1,
        }
    }
    println!("bamboo in the cloud forests of {clouds:?}, in the monsoon forests of {monsoons:?}, none on {neither}");
    // (Mountains high and mild enough are fewer than wet lowlands. Five of these since the rain was mended, 2026-12-29: over 120 worlds there is as much cloud forest as before,
    // 2 % less, but 22 % more monsoon forest, so that fewer have more of the first.)
    assert!(clouds.len() > 3 && monsoons.len() > clouds.len());
}
