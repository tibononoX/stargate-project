//! The bamboos', the mushrooms', the small plants', the stones' and the climbers' numbers as the Ascended Editor saves them
//! (`world::numbers::family_rows`, laid by `world::saved`): each family's makers given them as values.
#![allow(clippy::unwrap_used)]

use forms::climbers::{Climber, Climbers};
use forms::flora::culms::{BAMBOO_FORMS, whole_in};
use forms::flora::herbs::{Ground, Herb};
use forms::flora::year::LookNow;
use forms::flora::{fungi, herbs};
use forms::mesh::STRIDE;
use forms::mesh::mat::{FROND, HEAD, WHORL};
use forms::place::TreeWorld;
use forms::rocks::kinds::{Place, Stone, Way};
use forms::rocks::whole::form_of;
use forms::species::{Sort, Want, whole_of};
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::{gate_orbit, globe_plan};
use world::numbers::family_rows::{CLIMBER_NAMES, moot};
use world::numbers::trees::place_of;
use world::saved::{CODE, FAMILIES, Saved, rows_of};

const SEED: u32 = 3000;
/// The Earth to what grows.
fn earth() -> TreeWorld {
    TreeWorld { gravity: 1.0, pressure: 1.0, mass: 29.0, oxygen: 0.21, co2: 400.0, star: 5772.0, sun: 1.0, harsh: 0.0 }
}
/// What is seen of a thing of a family as `s` has it: its model and its year; and what is told of how much of it stands.
fn seen(family: &str, k: usize, s: &Saved) -> (Vec<f32>, String) {
    let (w, warm) = (earth(), place_of(24.0, 3.0, 2.0, 0.2, 2.0, 0.2));
    match family {
        "bamboo" => {
            let whole = whole_in(SEED, &warm, &w, Want::a(Sort::Culms), Some(BAMBOO_FORMS[k].1), &s.bamboos);
            let tree = forms::mesh::tree::made_in(&whole, 0, forms::age::AGES[2], 1.0).tree;
            (tree.full, format!("{:?} {:?}", tree.bark, tree.barks))
        }
        "mushrooms" => {
            let m = fungi::Mushroom::of_in(fungi::FORMS[k].1, SEED, &place_of(10.0, 8.0, 0.9, 0.14, 0.9, 0.25), &w, &s.fungi[k]);
            (m.made().full, format!("{:?} {}", m.season, m.steady))
        }
        "small-plants" => {
            let h = Herb::of_in(herbs::FORMS[k].1, SEED, &Ground { place: warm, area: 0.1, turf: None }, &w, &s.herbs[k]);
            let looks = [0.0, 0.2, 0.4, 0.6, 0.8].map(|p| h.look(p));
            let model = h.made();
            // (What its numbers cut and what its flowers do is told where it has such leaves, whorls, heads: its materials, its colour from afar.)
            let has = |m: f64| model.full.chunks_exact(STRIDE).any(|c| (f64::from(c[9]) - m).abs() < 0.5);
            let numbers = h.painted().0;
            let cut = (has(FROND).then(|| numbers[..6].to_vec()), has(WHORL).then(|| numbers[6]), has(HEAD).then(|| numbers[8..].to_vec()));
            let blooms = looks.map(|l| (h.far(&l) != h.far(&LookNow { bloom: [0.0; 4], fruit: [0.0; 4], ..l })).then_some((l.bloom, l.fruit)));
            let leaves = looks.map(|l| (l.tone_a, l.tone_b, l.leaves));
            (model.full, format!("{:?} {cut:?} {blooms:?} {leaves:?} {}", model.bark, h.ranges.stands))
        }
        "stones" => {
            let p = Place { mean: 10.0, half: 8.0, wets: 1.0, share: 0.1 };
            let of = |way| Stone::of_in(SEED, (forms::rocks::families::FAMILIES[k].1, way), &p, (true, true), &s.rocks[k]);
            let ways = [Way::InPlace, Way::Fallen, Way::River, Way::Shore, Way::Ice, Way::Wind, Way::Frost, Way::Crater, Way::OldCrater, Way::Field, Way::Lava];
            let all = ways.map(of);
            (all.iter().flat_map(|k| form_of(k, 0).full.corners).collect(), format!("{:?}", all[1].paint))
        }
        "climbers" => {
            let mut tree = whole_of(SEED, &warm, &w, Want::a(Sort::Broad));
            let c = Climber::of_in(forms::climbers::FORMS[k], SEED, &warm, &w, &s.climbers[k]);
            tree.matter.climbers = Some(Climbers { all: [Some(c), None, None] });
            // (An old one: shelves of fungus come late.)
            (forms::mesh::tree::made_in(&tree, 0, forms::age::AGES[3], 1.0).tree.full, format!("{:?}", s.climbers[k].load))
        }
        _ => unreachable!(),
    }
}
/// Nothing saved, the code's own tables, and a world's mushrooms, small plants and stones as the code alone makes them; saved half as tall again (a
/// stone's rock flatter), each of that form is made of the saved, the others as they were.
#[test]
fn a_world_s_little_things_are_made_from_their_forms() {
    use world::numbers::{Whose, fungi as its_fungi, herbs as its_herbs, stones as its_stones};
    assert!(CODE.bamboos == forms::flora::culms::FORMS && CODE.climbers == forms::climbers::RANGES && CODE.rocks == forms::rocks::families::RANGES);
    assert!(CODE.fungi == fungi::RANGES && CODE.herbs == herbs::RANGES);
    assert_eq!(CLIMBER_NAMES, forms::climbers::FORMS.map(|f| f.name()));
    let seed = 66;
    let env = seeded_planet(seed);
    let system = star_system(&env, seed);
    let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit(&env, seed), None).0;
    let of = |saved: &Saved| {
        let whose = Whose { seed, env: &env, system: &system, body: &system.planet, saved };
        (its_fungi::of_map(&map, &whose), its_herbs::of_map(&map, &whose), its_stones::of_map(&map, &whose))
    };
    let (caps, plants, stones) = of(&CODE);
    println!("world {seed}: {} mushrooms, {} small plants, {} stones", caps.len(), plants.len(), stones.len());
    assert!(!caps.is_empty() && plants.len() > 5 && stones.len() > 2);
    let mut s = Saved::default();
    let (cap, plant, rock) = (caps[0].form, plants[0].1.form, stones[0].family);
    let half_again = |[a, b]: [f64; 2]| vec![1.5 * a, 1.5 * b];
    assert!(s.lay("mushrooms", fungi::FORMS[cap as usize].0, &[("high".into(), half_again(fungi::RANGES[cap as usize].high))]).is_empty());
    assert!(s.lay("small-plants", plant.name(), &[("tall".into(), half_again(plant.ranges().tall))]).is_empty());
    assert!(s.lay("stones", forms::rocks::families::FAMILIES[rock as usize].0, &[("thick".into(), vec![0.1, 0.1])]).is_empty());
    let (caps2, plants2, stones2) = of(&s);
    assert!(caps2.len() == caps.len() && plants2.len() == plants.len() && stones2.len() == stones.len());
    for (a, b) in caps.iter().zip(&caps2) {
        assert!(if a.form == cap { b.tall > 1.2 * a.tall } else { a == b }, "{:?}", a.form);
    }
    for ((_, a), (_, b)) in plants.iter().zip(&plants2) {
        assert!(if a.form == plant { b.tall > 1.2 * a.tall } else { a == b }, "{}: {} m, {}", a.name(), a.tall, b.tall);
    }
    for (a, b) in stones.iter().zip(&stones2) {
        assert!(if a.family == rock { b.thick < a.thick } else { a == b }, "{:?}", a.family);
    }
}

/// Which form a world has, not what it is as: a bamboo's coldest season, its warmest year, its rain, its odds.
const WHERE: [&str; 4] = ["cold", "warm", "wet", "odds"];

/// Each number of each form moved to either end of its row, alone: its maker still makes it, whole, in finite figures, none past 100,000
/// triangles; and it is seen to change, or its row is left out under that form (`moot`), and no other is.
#[test]
fn each_number_at_its_ends_makes_a_form_and_changes_it() {
    let mut wrong = Vec::new();
    for (family, things) in &FAMILIES[3..] {
        for (k, thing) in things.iter().enumerate() {
            let own = seen(family, k, &CODE);
            let mut most = (0usize, "");
            for row in rows_of(family) {
                let mut moves = false;
                for end in row.ends {
                    let mut s = Saved::default();
                    assert!(s.lay(family, thing, &[(row.key.into(), vec![end; 1 + usize::from(row.range)])]).is_empty());
                    let m = seen(family, k, &s);
                    assert!(!m.0.is_empty() && m.0.iter().all(|v| v.is_finite()), "{family} {thing}: {} at {end}", row.key);
                    moves |= m != own;
                    most = most.max((m.0.len(), row.key));
                }
                if moves == moot(family, k, row.key) && !WHERE.contains(&row.key) {
                    wrong.push(format!("{family} {thing}: {} {}", row.key, if moves { "changes it, and is left out" } else { "does nothing" }));
                }
            }
            println!("{family} {thing}: {} numbers, {} at most with its {}", own.0.len(), most.0, most.1);
            assert!(most.0 / (3 * STRIDE) < 100_000, "{family} {thing}: {} numbers with its {}", most.0, most.1);
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
