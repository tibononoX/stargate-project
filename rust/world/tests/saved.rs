//! What the Ascended Editor saved, laid over the code's numbers (docs/ascended-editor-plan/03-tabs.md §4, phase A5; `world::saved`): the grass's
//! forms as one table by name, given to its maker as a value.
#![allow(clippy::unwrap_used)]

use forms::place::TreeWorld;
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::{gate_orbit, globe_plan};
use world::numbers::covers::covers_of;
use world::numbers::grass::{FORMS, Form, NAMES, grass_of, grass_with};
use world::saved::{CODE, FAMILIES, Saved};

/// Nothing saved, the code's: the same table, the same world's grass to the bit. A form saved lies over its own numbers alone, by name; what is
/// not the game's (a family, a form, a number's name, as many numbers, finite, a range the right way up) is refused and laid nowhere.
#[test]
fn the_saved_lie_over_the_code_s() {
    assert_eq!(Saved::default(), CODE);
    assert_eq!(CODE.grass, FORMS);
    assert_eq!(FAMILIES[0].1.len(), FORMS.len());
    let mut saved = Saved::default();
    let refused = saved.lay("grass", "hay meadow", &[("tall".into(), vec![0.3, 0.7]), ("stiff".into(), vec![1.4])]);
    assert!(refused.is_empty(), "{refused:?}");
    let k = NAMES.iter().position(|n| *n == "hay meadow").unwrap();
    assert_eq!((saved.grass[k].tall, saved.grass[k].stiff), ([0.3, 0.7], 1.4));
    assert!((0..FORMS.len()).filter(|j| *j != k).all(|j| saved.grass[j] == FORMS[j]), "the others the code's");
    let before = saved.clone();
    for (family, thing, name, v) in [
        ("grass", "lawn", "tall", vec![0.1, 0.2]),
        ("ferns", "hay meadow", "tall", vec![0.1, 0.2]),
        ("grass", "hay meadow", "height", vec![0.1, 0.2]),
        ("grass", "hay meadow", "tall", vec![0.1]),
        ("grass", "hay meadow", "tall", vec![0.4, 0.2]),
        ("grass", "hay meadow", "stiff", vec![f64::NAN]),
    ] {
        assert_eq!(saved.lay(family, thing, &[(name.into(), v)]).len(), 1, "{family} {thing} {name}: refused");
    }
    assert_eq!(saved, before, "nothing refused was laid");
    // (A thing's numbers read back as they are, saved or the code's.)
    let of = saved.of("grass", "hay meadow").unwrap();
    assert_eq!(of.iter().map(|(n, _)| *n).collect::<Vec<_>>(), Form::NUMBERS);
    assert_eq!(of[0].1, vec![0.3, 0.7]);
    assert!(saved.of("grass", "lawn").is_none());
}

/// A world's grass made from the code's forms is the same to the bit as before; with every form's blades saved taller, its kinds are taller.
#[test]
fn a_world_s_grass_is_made_from_its_forms() {
    let seed = 3000;
    let env = seeded_planet(seed);
    let system = star_system(&env, seed);
    let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit(&env, seed), None).0;
    let (covers, world) = (covers_of(&map), TreeWorld::of(&env, &system, &system.planet));
    let own = grass_of(&map, &covers, seed, &world).expect("world 3000's grass");
    let same = grass_with(&map, &covers, seed, &world, &FORMS).unwrap();
    assert_eq!(own.kinds, same.kinds);
    let mut saved = Saved::default();
    for (k, name) in NAMES.iter().enumerate() {
        let [lo, hi] = FORMS[k].tall;
        assert!(saved.lay("grass", name, &[("tall".into(), vec![1.5 * lo, 1.5 * hi])]).is_empty());
    }
    let taller = grass_with(&map, &covers, seed, &world, &saved.grass).unwrap();
    let (a, b): (f64, f64) = (own.kinds.iter().map(|g| g.tall).sum(), taller.kinds.iter().map(|g| g.tall).sum());
    println!("{} kinds, {a:.2} m of blades, {b:.2} with every form saved half again as tall", own.kinds.len());
    assert!(b > 1.1 * a, "{a} and {b}");
}
