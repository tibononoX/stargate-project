//! A crown's boughs sag under their weight on the Rust game's path (`grow::sag`, docs/seeded-trees-plan/10): a broad crown's longest level bough sinks its
//! tip 0.5 to 1.5 m by 1 g (the middle one of 40, and half of them), more by 2 g, less by 0.5 g; an upright one barely; its trunk stands as it grew; a
//! spire, a palm and a tree fern are as they were; the same seed, the same tree. Today's own path (`grown`) is left as today's grows it.
#![allow(clippy::unwrap_used)]
use forms::age::{AGES, Age};
use forms::grow::Skeleton;
use forms::grow::one::{grown, grown_in};
use forms::place::{TreePlace, TreeWorld};
use forms::species::{Build, Form, Sort, Want, Whole, whole_of};

fn earth() -> TreeWorld {
    TreeWorld { gravity: 1.0, pressure: 1.0, mass: 28.97, oxygen: 0.21, co2: 420.0, star: 5772.0, sun: 1.0, harsh: 0.0 }
}
/// A mild, wet place, half open.
fn mild() -> TreePlace {
    TreePlace { warmth: [18.0, 10.0, 2.0, 10.0], rain: [0.9; 4], drying: 0.6, wind: 3.0, open: 0.5 }
}
fn species(sort: Sort, seed: u32) -> Whole {
    whole_of(seed, &mild(), &earth(), Want::a(sort))
}
/// Broad crowns of so many seeds.
fn broad(many: usize) -> Vec<Whole> {
    (1..200u32).map(|s| species(Sort::Broad, 1000 + 37 * s)).filter(|w| matches!(w.build, Build::Crown) && w.form == Form::Broad).take(many).collect()
}

/// Its longest level bough, from where it leaves the wood it grows on: the joints along it, its foot first.
fn longest_level(t: &Skeleton) -> Vec<usize> {
    let j = &t.joints;
    let mut best = (0.0, Vec::new());
    for (i, b) in j.iter().enumerate() {
        if b.order == 0 || b.parent < 0 || j[b.parent as usize].main == i as i32 {
            continue;
        }
        let mut line = vec![b.parent as usize, i];
        while j[*line.last().unwrap()].main >= 0 {
            line.push(j[*line.last().unwrap()].main as usize);
        }
        let (a, z) = (j[line[0]].p, j[*line.last().unwrap()].p);
        let out = ((z[0] - a[0]).powi(2) + (z[2] - a[2]).powi(2)).sqrt();
        // (Level: its tip no higher over its foot than half as far as it reaches out.)
        if z[1] - a[1] < 0.5 * out && out > best.0 {
            best = (out, line);
        }
    }
    best.1
}
/// How far its longest level bough's tip sinks by so much gravity, m.
fn sinks(w: &Whole, tree: u32, gravity: f64) -> f64 {
    let (was, now) = (grown(w, tree, Age::Grown).tree, grown_in(w, tree, Age::Grown, gravity).tree);
    let tip = *longest_level(&was).last().expect("a level bough");
    was.joints[tip].p[1] - now.joints[tip].p[1]
}
fn middle(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

#[test]
fn a_broad_crown_s_longest_level_bough_sinks_by_its_world_s_gravity() {
    let all: Vec<[f64; 3]> = broad(20).iter().flat_map(|w| (0..2).map(|tree| [sinks(w, tree, 0.5), sinks(w, tree, 1.0), sinks(w, tree, 2.0)])).collect();
    assert_eq!(all.len(), 40);
    let by = |g: usize| middle(all.iter().map(|s| s[g]).collect());
    let inside = all.iter().filter(|s| (0.5..=1.5).contains(&s[1])).count();
    let rising = all.iter().filter(|s| s[0] < s[1] && s[1] < s[2]).count();
    println!("the middle one sinks {:.2}, {:.2}, {:.2} m by 0.5, 1, 2 g; {inside} of 40 sink 0.5 to 1.5 m by 1 g, {rising} more by more", by(0), by(1), by(2));
    // (Each by its own wood: a thick bough sinks less, a long thin one more; the most a bough turns holds the longest.)
    assert!((0.5..=1.5).contains(&by(1)) && inside >= 18, "{:.2} m; {inside} of 40", by(1));
    assert!(all.iter().all(|s| s[1] > 0.0 && s[1] < 3.0), "{all:?}");
    assert!(by(0) < by(1) && by(1) < by(2) && rising >= 32, "{:.2}, {:.2}, {:.2}; {rising} of 40", by(0), by(1), by(2));
}

#[test]
fn an_upright_bough_barely_sinks() {
    let mut own = Vec::new();
    for w in broad(6) {
        let (was, now) = (grown(&w, 0, Age::Grown).tree, grown_in(&w, 0, Age::Grown, 1.0).tree);
        let j = &was.joints;
        for (i, b) in j.iter().enumerate() {
            if b.order == 0 || b.parent < 0 || j[b.parent as usize].main == i as i32 {
                continue;
            }
            let (foot, mut tip) = (b.parent as usize, i);
            while j[tip].main >= 0 {
                tip = j[tip].main as usize;
            }
            let (a, z) = (j[foot].p, j[tip].p);
            let out = ((z[0] - a[0]).powi(2) + (z[2] - a[2]).powi(2)).sqrt();
            // (Upright: its tip over its foot twice as high as it reaches out, and 2 m long at least.)
            if z[1] - a[1] > 2.0 * out && z[1] - a[1] > 2.0 {
                own.push((z[1] - now.joints[tip].p[1]) - (a[1] - now.joints[foot].p[1]));
            }
        }
    }
    println!("{} upright boughs sink {:.2} m in the middle, {:.2} at the most, past their foot", own.len(), middle(own.clone()), own.iter().fold(0f64, |s, x| s.max(*x)));
    assert!(own.len() >= 6 && middle(own.clone()) < 0.2, "{own:?}");
}

#[test]
fn its_trunk_stands_as_it_grew_and_its_joints_are_the_same() {
    for w in broad(6) {
        let (was, now) = (grown(&w, 0, Age::Grown).tree, grown_in(&w, 0, Age::Grown, 1.0).tree);
        assert_eq!(was.joints.len(), now.joints.len());
        let mut moved = 0;
        for (a, b) in was.joints.iter().zip(&now.joints) {
            assert_eq!((a.parent, a.main, &a.sides, a.order, a.r), (b.parent, b.main, &b.sides, b.order, b.r));
            if a.order == 0 {
                assert_eq!(a.p, b.p, "{}: its trunk moved", w.seed);
            } else if a.p != b.p {
                moved += 1;
            }
        }
        assert!(moved > now.joints.len() / 2, "{}: {moved} joints of {} moved", w.seed, now.joints.len());
    }
}

#[test]
fn a_spire_a_palm_and_a_tree_fern_are_as_they_were() {
    let mut seen = [false; 3];
    for s in 0..60u32 {
        for (k, sort) in [Sort::Spire, Sort::Palm, Sort::Fern].into_iter().enumerate() {
            let w = species(sort, 500 + 13 * s);
            let own = match w.build {
                Build::Spire { .. } => 0,
                Build::Plume { .. } if sort == Sort::Palm => 1,
                Build::Plume { .. } => 2,
                Build::Crown | Build::Ribbed { .. } | Build::Culms { .. } => continue,
            };
            seen[own] = true;
            assert_eq!(own, k, "{sort:?} of {}", w.seed);
            for age in [Age::Young, Age::Grown, Age::Dead] {
                assert_eq!(grown(&w, 1, age).tree, grown_in(&w, 1, age, 2.0).tree, "{sort:?} of {}", w.seed);
            }
        }
    }
    assert_eq!(seen, [true; 3]);
}

#[test]
fn the_same_seed_twice_the_same_tree_and_none_by_no_gravity() {
    let w = &broad(1)[0];
    for age in AGES {
        let a = grown_in(w, 3, age, 1.0).tree;
        assert_eq!(a, grown_in(w, 3, age, 1.0).tree, "{age:?}");
        assert_eq!(grown(w, 3, age).tree, grown_in(w, 3, age, 0.0).tree, "{age:?}");
    }
}

#[test]
fn old_dead_fallen_and_broken_trees_still_grow_and_mesh() {
    for w in &broad(3) {
        for age in AGES {
            for tree in 0..4 {
                let t = grown_in(w, tree, age, 1.0).tree;
                assert!(t.joints.iter().all(|j| j.p.iter().all(|v| v.is_finite())), "{} {age:?} {tree}", w.seed);
                let m = forms::mesh::tree::made_in(w, tree, age, 1.0);
                assert!(!m.tree.full.is_empty() && m.tree.radius.is_finite(), "{} {age:?} {tree}", w.seed);
            }
        }
    }
}
