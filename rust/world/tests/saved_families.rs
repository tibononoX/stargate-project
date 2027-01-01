//! The bamboos', the mushrooms', the small plants', the bushes', the stones' and the climbers' numbers as the Ascended Editor saves them
//! (`world::numbers::family_rows`, laid by `world::saved`): each family's makers given them as values.
#![allow(clippy::unwrap_used)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use forms::climbers::{Climber, Climbers};
use forms::flora::culms::{BAMBOO_FORMS, whole_in};
use forms::flora::herbs::{Ground, Herb};
use forms::flora::year::LookNow;
use forms::flora::{fungi, herbs, shrubs};
use forms::mesh::STRIDE;
use forms::mesh::mat::{FROND, HEAD, WHORL};
use forms::place::TreeWorld;
use forms::rocks::kinds::{Place, Stone, Way};
use forms::rocks::whole::form_of;
use forms::species::{Sort, Want, Whole, whole_of};
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::{gate_orbit, globe_plan};
use world::map::crew::Crew;
use world::numbers::family_rows::{BUSH_NAMES, CLIMBER_NAMES, moot};
use world::numbers::trees::place_of;
use world::saved::{CODE, FAMILIES, Saved, rows_of};
use world::worlds::{Facts, Mapped, Which};

const SEED: u32 = 3000;
/// The Earth to what grows.
fn earth() -> TreeWorld {
    TreeWorld { gravity: 1.0, pressure: 1.0, mass: 29.0, oxygen: 0.21, co2: 400.0, star: 5772.0, sun: 1.0, harsh: 0.0 }
}
thread_local! {
    /// The trees climbers are tried on, by their seeds: each grown once a thread.
    static TREES: RefCell<HashMap<u32, Whole>> = RefCell::default();
}
/// What is seen of a thing of a family as `s` has it: its model and its year; and what is told of how much of it stands.
fn seen((family, k): (&str, usize), seed: u32, s: &Saved) -> (Vec<f32>, String) {
    let (w, warm) = (earth(), place_of(24.0, 3.0, 2.0, 0.2, 2.0, 0.2));
    match family {
        "bamboo" => {
            let whole = whole_in(seed, &warm, &w, Want::a(Sort::Culms), Some(BAMBOO_FORMS[k].1), &s.bamboos);
            let tree = forms::mesh::tree::made_in(&whole, 0, forms::age::AGES[2], 1.0).tree;
            (tree.full, format!("{:?} {:?}", tree.bark, tree.barks))
        }
        "mushrooms" => {
            let m = fungi::Mushroom::of_in(fungi::FORMS[k].1, seed, &place_of(10.0, 8.0, 0.9, 0.14, 0.9, 0.25), &w, &s.fungi[k]);
            (m.made().full, format!("{:?} {}", m.season, m.steady))
        }
        "small-plants" => {
            let h = Herb::of_in(herbs::FORMS[k].1, seed, &Ground { place: warm, area: 0.1, turf: None }, &w, &s.herbs[k]);
            let looks = [0.0, 0.2, 0.4, 0.6, 0.8].map(|p| h.look(p));
            let model = h.made();
            // (What its numbers cut and what its flowers do is told where it has such leaves, whorls, heads: its materials, its colour from afar.)
            let has = |m: f64| model.full.chunks_exact(STRIDE).any(|c| (f64::from(c[9]) - m).abs() < 0.5);
            let numbers = h.painted().0;
            let cut = (has(FROND).then(|| numbers[..6].to_vec()), has(WHORL).then(|| numbers[6]), has(HEAD).then(|| numbers[8..].to_vec()));
            // (Where its pictures hold its heads, what they are told by, not its leaves' colour.)
            let shows = |l: &LookNow| h.far(l) != h.far(&LookNow { bloom: [0.0; 4], fruit: [0.0; 4], ..*l }) || has(HEAD) && h.bloomed(l).0 < -1.0;
            let blooms = looks.map(|l| shows(&l).then_some((l.bloom, l.fruit)));
            let leaves = looks.map(|l| (l.tone_a, l.tone_b, l.leaves));
            (model.full, format!("{:?} {cut:?} {blooms:?} {leaves:?} {}", model.bark, h.ranges.stands))
        }
        "bushes" => {
            let b = shrubs::Shrub::of_in(shrubs::FORMS[k].1, seed, &warm, &w, &s.shrubs[k]);
            // (Its flowers' year and its fruit where it bears any.)
            let blooms = (b.ranges.flowers.many > 0).then(|| [0.0, 0.2, 0.4, 0.6, 0.8].map(|p| (b.look(p).bloom, b.look(p).fruit)));
            let model: Vec<f32> = b.made().plants.into_iter().flat_map(|p| p.full).collect();
            (model, format!("{:?} {blooms:?} {} {}", b.painted(), b.ranges.stands, b.ranges.shade))
        }
        "stones" => {
            let p = Place { mean: 10.0, half: 8.0, wets: 1.0, share: 0.1 };
            let of = |way| Stone::of_in(seed, (forms::rocks::families::FAMILIES[k].1, way), &p, (true, true), &s.rocks[k]);
            let ways = [Way::InPlace, Way::Fallen, Way::River, Way::Shore, Way::Ice, Way::Wind, Way::Frost, Way::Crater, Way::OldCrater, Way::Field, Way::Lava];
            let all = ways.map(of);
            (all.iter().flat_map(|k| form_of(k, 0).full.corners).collect(), format!("{:?}", all[1].paint))
        }
        "climbers" => {
            let mut tree = TREES.with_borrow_mut(|t| t.entry(seed).or_insert_with(|| whole_of(seed, &warm, &w, Want::a(Sort::Broad))).clone());
            let c = Climber::of_in(forms::climbers::FORMS[k], seed, &warm, &w, &s.climbers[k]);
            tree.matter.climbers = Some(Climbers { all: [Some(c), None, None] });
            // (An old one: shelves of fungus come late.)
            (forms::mesh::tree::made_in(&tree, 0, forms::age::AGES[3], 1.0).tree.full, format!("{:?}", s.climbers[k].load))
        }
        _ => unreachable!(),
    }
}
/// Nothing saved, the code's own tables, and a world's mushrooms, small plants, stones and bushes as the code alone makes them; saved half as tall
/// again (a stone's rock flatter), each of that form is made of the saved, the others as they were.
#[test]
fn a_world_s_little_things_are_made_from_their_forms() {
    use world::numbers::{Whose, bushes as its_bushes, fungi as its_fungi, herbs as its_herbs, stones as its_stones};
    assert!(CODE.bamboos == forms::flora::culms::FORMS && CODE.climbers == forms::climbers::RANGES && CODE.rocks == forms::rocks::families::RANGES);
    assert!(CODE.fungi == fungi::RANGES && CODE.herbs == herbs::RANGES && CODE.shrubs == shrubs::RANGES);
    assert_eq!(CLIMBER_NAMES, forms::climbers::FORMS.map(|f| f.name()));
    let seed = 66;
    let env = seeded_planet(seed);
    let system = star_system(&env, seed);
    let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit(&env, seed), None).0;
    let of = |saved: &Saved| {
        let whose = Whose { seed, env: &env, system: &system, body: &system.planet, saved };
        (its_fungi::of_map(&map, &whose), its_herbs::of_map(&map, &whose), its_stones::of_map(&map, &whose), its_bushes::of_map(&map, &whose))
    };
    let (caps, plants, stones, bushes) = of(&CODE);
    println!("world {seed}: {} mushrooms, {} small plants, {} stones, {} bushes", caps.len(), plants.len(), stones.len(), bushes.len());
    assert!(!caps.is_empty() && plants.len() > 5 && stones.len() > 2 && bushes.len() > 2);
    let mut s = Saved::default();
    let (cap, plant, rock, bush) = (caps[0].form, plants[0].1.form, stones[0].family, bushes[0].form);
    let half_again = |[a, b]: [f64; 2]| vec![1.5 * a, 1.5 * b];
    assert!(s.lay("mushrooms", fungi::FORMS[cap as usize].0, &[("high".into(), half_again(fungi::RANGES[cap as usize].high))]).is_empty());
    assert!(s.lay("small-plants", plant.name(), &[("tall".into(), half_again(plant.ranges().tall))]).is_empty());
    assert!(s.lay("stones", forms::rocks::families::FAMILIES[rock as usize].0, &[("thick".into(), vec![0.1, 0.1])]).is_empty());
    assert!(s.lay("bushes", bush.name(), &[("tall".into(), half_again(bush.ranges().tall))]).is_empty());
    let (caps2, plants2, stones2, bushes2) = of(&s);
    assert!(caps2.len() == caps.len() && plants2.len() == plants.len() && stones2.len() == stones.len() && bushes2.len() == bushes.len());
    for (a, b) in bushes.iter().zip(&bushes2) {
        assert!(if a.form == bush { b.tall > 1.2 * a.tall } else { a == b }, "{}: {} m, {}", a.name(), a.tall, b.tall);
    }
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

/// A form's numbers each moved to either end of its row, alone: its maker still makes it, whole, in finite figures, none past 100,000 triangles; what
/// is wrong: one that changes nothing seen and has a row under that form, or changes it and has none (`moot`). One that has a row and changes nothing of
/// one seed is tried on others: a bush of a single stem has no outer ones to lean.
fn moved((family, thing): (&str, &str), k: usize) -> Vec<String> {
    let (code, form) = (seen((family, k), SEED, &CODE), (family, k));
    let (mut wrong, mut most) = (Vec::new(), (0usize, ""));
    // (As the code has it on the other seeds, each made once.)
    let mut others = HashMap::new();
    for row in rows_of(family) {
        let at = |end: f64| {
            let mut s = Saved::default();
            assert!(s.lay(family, thing, &[(row.key.into(), vec![end; 1 + usize::from(row.range)])]).is_empty());
            s
        };
        let mut moves = false;
        for end in row.ends {
            let m = seen(form, SEED, &at(end));
            assert!(!m.0.is_empty() && m.0.iter().all(|v| v.is_finite()), "{family} {thing}: {} at {end}", row.key);
            moves |= m != code;
            most = most.max((m.0.len(), row.key));
        }
        // (Its middle too: a time of the year is the same at both ends.)
        let ends = [row.ends[0], row.ends[1], 0.5 * (row.ends[0] + row.ends[1])];
        let left_out = moot(family, k, row.key);
        let asked = !WHERE.contains(&row.key);
        let moves = moves || asked && !left_out && (SEED..SEED + OTHERS).any(|seed| {
            let theirs = others.entry(seed).or_insert_with(|| seen(form, seed, &CODE));
            ends.iter().any(|end| seen(form, seed, &at(*end)) != *theirs)
        });
        if moves == left_out && asked {
            wrong.push(format!("{family} {thing}: {} {}", row.key, if moves { "changes it, and is left out" } else { "does nothing" }));
        }
    }
    println!("{family} {thing}: {} numbers, {} at most with its {}", code.0.len(), most.0, most.1);
    assert!(most.0 / (3 * STRIDE) < 100_000, "{family} {thing}: {} numbers with its {}", most.0, most.1);
    wrong
}
/// How many seeds what moves nothing is tried on.
const OTHERS: u32 = 6;

/// Each number of each form does something to it, or has no row under it (`moved`): on five threads, the bushes first, whose four plants take the longest
/// to grow.
#[test]
fn each_number_at_its_ends_makes_a_form_and_changes_it() {
    let mut all: Vec<(&str, &str, usize)> =
        FAMILIES[3..].iter().flat_map(|(family, things)| things.iter().enumerate().map(move |(k, thing)| (*family, *thing, k))).collect();
    all.sort_by_key(|one| one.0 != "bushes");
    assert_eq!(all.iter().filter(|one| one.0 == "bushes").count(), shrubs::FORMS.len());
    let next = AtomicUsize::new(0);
    let some = || {
        let mut wrong = Vec::new();
        while let Some((family, thing, k)) = all.get(next.fetch_add(1, Ordering::Relaxed)) {
            wrong.extend(moved((family, thing), *k));
        }
        wrong
    };
    let wrong: Vec<String> = std::thread::scope(|t| {
        let threads = [0; 5].map(|_| t.spawn(some));
        threads.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A running copy makes a world again for what was saved only where something of it, its grass apart, grows by it: a bush it has made half as high
/// again, never one it has not; nothing saved, or its grass alone, never.
#[test]
fn a_world_tells_whether_it_would_grow_the_same() {
    let m = Mapped::sized(Arc::new(Facts::new(Which::gate(SEED)).unwrap()), 64, Crew(None));
    let higher = |family: &str, things: &[&str]| {
        let mut s = CODE.clone();
        for thing in things {
            let tall: Vec<f64> = s.of(family, thing).unwrap().into_iter().find(|n| n.0 == "tall").unwrap().1.iter().map(|v| 1.5 * v).collect();
            assert_eq!(s.lay(family, thing, &[("tall".into(), tall)]), Vec::<String>::new());
        }
        s
    };
    assert!(m.grows_the_same(&CODE), "nothing saved");
    assert!(m.grows_the_same(&higher("grass", &world::numbers::grass::NAMES)), "its grass is made again by itself");
    let its: Vec<_> = m.bushes().iter().map(|b| b.form).collect();
    let mut told = [0; 2];
    for (name, (_, form)) in BUSH_NAMES.iter().zip(shrubs::FORMS) {
        let grown = its.contains(&form);
        assert_eq!(m.grows_the_same(&higher("bushes", &[name])), !grown, "{name}, one of its own: {grown}");
        told[usize::from(grown)] += 1;
    }
    assert!(told[0] > 0 && told[1] > 0, "bushes it has and bushes it has not: {told:?}");
}
