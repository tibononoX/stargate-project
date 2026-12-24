//! What the Ascended Editor saved, laid over the code's numbers (docs/ascended-editor-plan/03-tabs.md §4, phase A5; `world::saved`): the grass's
//! forms as one table by name, given to its maker as a value.
#![allow(clippy::unwrap_used)]

use forms::place::TreeWorld;
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::{gate_orbit, globe_plan};
use world::numbers::covers::covers_of;
use world::numbers::grass::{FORMS, Form, NAMES, grass_of, grass_with};
use world::saved::{CODE, FAMILIES, Saved, rows_of};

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
    // (Each kind's form, as the Ascended Editor's Grass tab lists them: one of its family, its habit one the form has.)
    for (k, g) in own.kinds.iter().enumerate() {
        let f = own.form_of_kind(k, seed).unwrap_or_else(|| panic!("kind {k}: no form found"));
        assert!(FORMS[f].family == g.family && FORMS[f].habits.contains(&g.habit), "kind {k}: {} has no {:?} {:?}", NAMES[f], g.family, g.habit);
        println!("kind {k}: {}", NAMES[f]);
    }
    assert_eq!(own.form_of_kind(own.kinds.len(), seed), None);
}

/// A world's cacti made from the code's tables are the same as before; a column form's and the low forms' heights saved higher, its own column
/// and its low cacti are taller; a cactus number laid by name, refused where it is not one of its.
#[test]
fn a_world_s_cacti_are_made_from_their_forms() {
    use world::numbers::cacti_rows::{COLUMN_NAMES, LOW_NAMES};
    use world::numbers::trees::{trees_of, trees_of_in};
    assert_eq!((CODE.columns, CODE.lows), (forms::flora::ribbed::FORMS, forms::flora::cacti::RANGES));
    let seed = 66;
    let env = seeded_planet(seed);
    let system = star_system(&env, seed);
    let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit(&env, seed), None).0;
    let forms = world::numbers::own_forms::forms_of(seed);
    let own = trees_of(&map, forms, seed, &env, &system, &system.planet).expect("world 66's trees");
    let same = trees_of_in(&map, forms, seed, (&env, &system, &system.planet), &CODE).unwrap();
    assert!(own.wholes == same.wholes && own.low == same.low, "the code's tables, the same world");
    let column = |t: &world::numbers::trees::WorldTrees| t.wholes.iter().find(|w| matches!(w.build, forms::species::Build::Ribbed { .. })).map(|w| w.genes.tall);
    let tall = column(&own).expect("world 66's own column");
    assert!(!own.low.is_empty(), "world 66's own low cacti");
    let mut saved = Saved::default();
    for name in COLUMN_NAMES {
        assert!(saved.lay("column-cacti", name, &[("tall".into(), vec![20.0, 24.0])]).is_empty());
    }
    for (k, name) in LOW_NAMES.iter().enumerate() {
        let [lo, hi] = forms::flora::cacti::RANGES[k].tall;
        assert!(saved.lay("low-cacti", name, &[("tall".into(), vec![1.5 * lo, 1.5 * hi])]).is_empty());
    }
    let taller = trees_of_in(&map, forms, seed, (&env, &system, &system.planet), &saved).unwrap();
    let low = |t: &world::numbers::trees::WorldTrees| t.low.iter().map(|k| k.tall).sum::<f64>();
    println!("its column {tall:.1} m, {:.1} saved taller; its low ones {:.2} m, {:.2}", column(&taller).unwrap_or(0.0), low(&own), low(&taller));
    assert!(column(&taller).is_some_and(|t| t > 1.5 * tall), "its column taller");
    // (Not by half: a way of growing holds a cholla's height too, a barrel's width its own.)
    assert!(low(&taller) > 1.05 * low(&own), "its low ones taller");
    // (Laid by name; refused where not one of its.)
    let mut s = Saved::default();
    assert!(s.lay("column-cacti", "cardon", &[("ribs".into(), vec![14.0]), ("stems".into(), vec![2.0, 6.0])]).is_empty());
    assert_eq!((s.columns[1].ribs.first, s.columns[1].stems), (14.0, [2, 6]));
    assert!(s.lay("low-cacti", "pads", &[("ribs".into(), vec![2.0, 1.0])]).len() == 1, "a range upside down");
    assert!(s.lay("low-cacti", "saguaro", &[("tall".into(), vec![1.0, 2.0])]).len() == 1, "not a low form");
    assert!(s.lay("column-cacti", "saguaro", &[("cold".into(), vec![1.0, 2.0])]).len() == 1, "not a column's number");
    assert_eq!(s.of("low-cacti", "pads").map(|n| n.len()), Some(11));
}

/// Each family's rows are its things' numbers, in order, the code's own within their ends and on their steps, a range's ends the right way up: a
/// thing Saved untouched writes the code's numbers as they are.
#[test]
fn each_family_s_rows_are_its_things_numbers() {
    let mut off = Vec::new();
    for (family, things) in FAMILIES {
        let rows = rows_of(family);
        for thing in things {
            let numbers = CODE.of(family, thing).unwrap();
            assert_eq!(numbers.iter().map(|(n, _)| *n).collect::<Vec<_>>(), rows.iter().map(|r| r.key).collect::<Vec<_>>(), "{family} {thing}");
            for (row, (_, v)) in rows.iter().zip(&numbers) {
                if !row.holds(v) {
                    off.push(format!("{family} {thing}: {} {v:?} not within {:?} on {}", row.key, row.ends, row.step));
                }
            }
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
    let r = rows_of("grass")[0];
    assert_eq!((r.snapped(0.1 + 0.2), r.snapped(-1.0), r.snapped(9.0)), (0.3, r.ends[0], r.ends[1]));
    assert!(!r.holds(&[0.3]) && !r.holds(&[0.5, 0.3]) && !r.holds(&[0.3, 0.3001]));
}
