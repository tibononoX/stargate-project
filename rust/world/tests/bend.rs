//! Each standing tree's bend (docs/seeded-trees-plan/10, "The rules"): toward the light, to the lee of its wind, a palm out over the sea.
#![allow(clippy::unwrap_used)]
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use world::bend::{Habit, Here, MOST, NEAR, Tree, bend, lasting, sun_side};
use world::worlds::{Which, Worlds};

const RAD: f64 = std::f64::consts::PI / 180.0;

fn lone(habit: Habit) -> Tree {
    Tree { at: [0.0; 2], slope: [0.0; 2], habit, chance: 0.5, thick: 0.0, over_sea: None, sun: [0.0; 2], lee: [1.0, 0.0], wind: 0.0 }
}
fn degrees(tan: f64) -> f64 {
    tan.atan() / RAD
}
/// A wood's trees every 4 m, those for which `keep` holds.
fn wood(keep: impl Fn(f64, f64) -> bool) -> Vec<[f64; 2]> {
    let mut all = Vec::new();
    for j in -6..=6 {
        for i in -6..=6 {
            let (x, z) = (f64::from(i) * 4.0, f64::from(j) * 4.0);
            if keep(x, z) {
                all.push([x, z]);
            }
        }
    }
    all
}

#[test]
fn at_a_woods_edge_a_tree_leans_out_to_the_open() {
    // (The wood to its west, x under 0; itself at its edge.)
    let near = wood(|x, _| x <= 0.0);
    let b = bend(&lone(Habit::Broad), near.iter().copied());
    assert!(b.way[0] > 0.95, "{b:?}");
    let d = degrees(b.tan);
    assert!(d > 2.0 && d < 5.0, "{d}");
    // (A conifer's leader holds it nearer upright; a palm leans most.)
    let conifer = degrees(bend(&lone(Habit::Conifer), near.iter().copied()).tan);
    let palm = degrees(bend(&lone(Habit::Palm), near.iter().copied()).tan);
    assert!(conifer < 2.0 && conifer > 0.5 && palm > d && palm < 8.0, "{conifer} {palm}");
}

#[test]
fn in_a_closed_wood_a_tree_barely_leans() {
    let near = wood(|_, _| true);
    let mut t = lone(Habit::Broad);
    t.sun = [0.0, 2.0 * (60.0 * RAD).sin()];
    let b = bend(&t, near.iter().copied());
    assert!(degrees(b.tan) < 0.3, "{b:?}");
    // (One a little off its middle, among them still.)
    t.at = [1.0, -0.5];
    assert!(degrees(bend(&t, near.iter().copied()).tan) < 1.0);
}

#[test]
fn a_lone_tree_leans_to_the_equator_by_its_latitude() {
    // (At 60° north: the equator to the south, along the ground.)
    let d = [0.0, (60.0 * RAD).sin(), (60.0 * RAD).cos()];
    let to = sun_side(d, None);
    let pull = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).sqrt();
    assert!((pull - 2.0 * (60.0 * RAD).sin()).abs() < 1e-9 && to[1] < 0.0 && to[2] > 0.0, "{to:?}");
    assert!(sun_side([1.0, 0.0, 0.0], None).iter().all(|c| c.abs() < 1e-12));
    assert!(sun_side([0.0, -0.5, 0.866], None)[1] > 0.0);
    let mut t = lone(Habit::Broad);
    t.sun = [0.0, pull];
    let b = bend(&t, std::iter::empty());
    assert!((degrees(b.tan) - pull).abs() < 0.01 && b.way[1] > 0.999, "{b:?}");
    // (On a world locked to its sun, toward the point under it, more the farther from it.)
    let s = [0.0, 0.0, 1.0];
    let near_day_edge = sun_side([1.0, 0.0, 0.1], Some(s));
    assert!(near_day_edge[2] > 3.9 && sun_side(s, Some(s)) == [0.0; 3], "{near_day_edge:?}");
}

#[test]
fn the_wind_bends_and_shears_as_it_grows() {
    let mut t = lone(Habit::Conifer);
    t.lee = [0.0, -1.0];
    for w in [0.0, 2.0, 2.99] {
        t.wind = w;
        let b = bend(&t, std::iter::empty());
        assert!(b.tan == 0.0 && b.shorn == 0.0, "{w} {b:?}");
    }
    t.wind = 9.0;
    let b = bend(&t, std::iter::empty());
    assert!((degrees(b.tan) - 25.0).abs() < 1e-6 && (b.shorn - 0.6).abs() < 1e-9 && b.way[1] < -0.999 && b.lee == [0.0, -1.0], "{b:?}");
    t.wind = 6.0;
    let half = bend(&t, std::iter::empty());
    assert!(degrees(half.tan) > 2.0 && degrees(half.tan) < 25.0 && half.shorn > 0.2 && half.shorn < 0.6, "{half:?}");
    // (Inside a thick wood, much less.)
    t.wind = 9.0;
    t.thick = 0.8;
    let sheltered = bend(&t, std::iter::empty());
    assert!(sheltered.tan == 0.0 && sheltered.shorn == 0.0, "{sheltered:?}");
    t.thick = 0.4;
    let some = bend(&t, std::iter::empty());
    assert!(degrees(some.tan) < 5.0 && some.shorn < 0.4, "{some:?}");
}

#[test]
fn a_palm_by_the_sea_leans_out_over_it() {
    let (mut leaning, mut upright) = (0, 0);
    for k in 0..400 {
        let mut t = lone(Habit::Palm);
        // (Its ground falls to the east, to the water.)
        t.slope = [-0.15, 0.0];
        t.over_sea = Some(2.0);
        t.chance = (f64::from(k) + 0.5) / 400.0;
        let b = bend(&t, std::iter::empty());
        let d = degrees(b.tan);
        if d == 0.0 {
            upright += 1;
        } else {
            assert!((10.0..=30.0 + 1e-9).contains(&d) && b.way[0] > 0.999, "{d} {b:?}");
            leaning += 1;
        }
        // (Inland, or not a palm: none of it.)
        t.over_sea = Some(40.0);
        assert!(bend(&t, std::iter::empty()).tan == 0.0);
        t.over_sea = Some(2.0);
        t.habit = Habit::Broad;
        assert!(bend(&t, std::iter::empty()).tan == 0.0);
    }
    assert_eq!((upright, leaning), (100, 300));
}

#[test]
fn the_same_tree_bends_the_same_and_never_over_the_most() {
    let near = wood(|x, z| x + z < 0.0);
    let mut t = lone(Habit::Palm);
    t.slope = [-0.2, -0.3];
    t.over_sea = Some(0.5);
    t.chance = 0.999;
    t.sun = [3.0, 0.5];
    t.lee = [0.6, 0.8];
    t.wind = 40.0;
    let (a, b) = (bend(&t, near.iter().copied()), bend(&t, near.iter().copied()));
    assert_eq!(a, b);
    assert!(degrees(a.tan) <= MOST + 1e-9 && degrees(a.tan) > 30.0, "{a:?}");
    // (A cactus none at all; one as far as `NEAR` still shades it.)
    assert_eq!(bend(&Tree { habit: Habit::Stiff, ..t }, near.iter().copied()).tan, 0.0);
    let one = bend(&lone(Habit::Broad), [[NEAR, 0.0]]);
    assert!(one.tan > 0.0 && one.way[0] < -0.999);
}

/// The wind that bends a world's trees is the one wind's mean over its year: never more than it blows, that way where it blows one way all
/// year; and most of a world's trees feel so little of it that they stand nearly upright.
#[test]
fn trees_bend_by_the_one_wind() {
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(1, 64, pool.threads());
    let id = worlds.ask(Which::gate(3000), Need::Ahead, &pool).unwrap();
    let from = Instant::now();
    while !worlds.get(id).unwrap().ready() {
        assert!(from.elapsed() < Duration::from_secs(60), "it never came");
        worlds.beat(&[], &pool);
        std::thread::sleep(Duration::from_millis(1));
    }
    let p = worlds.get(id).unwrap().placed().unwrap().clone();
    let len = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let felt = Here::of(&p).felt;
    let mut all = Vec::new();
    for k in 0..4000 {
        let y = 1.0 - (2.0 * f64::from(k) + 1.0) / 4000.0;
        let (r, a) = ((1.0f64 - y * y).sqrt(), f64::from(k) * 2.399_963);
        let d = [r * a.cos(), y, r * a.sin()];
        let (w, year) = (lasting(&p, d), [0.0, 1.0, 0.0, -1.0].map(|lean| p.wind(d, lean)));
        assert!((w[0] * d[0] + w[1] * d[1] + w[2] * d[2]).abs() < 1e-3, "along the ground");
        assert!(len(w) <= year.iter().map(|w| w.speed).sum::<f64>() / 4.0 + 1e-6);
        // (Where it blows one way all year, that way.)
        if year.iter().all(|y| (0..3).map(|k| y.to[k] * year[0].to[k]).sum::<f64>() > 0.95) {
            assert!((0..3).map(|k| w[k] * year[0].to[k]).sum::<f64>() > 0.9 * len(w), "{w:?} for {year:?}");
        }
        if p.mapped.plan.weather.land_at(d) > 0.9 {
            all.push(len(w) * felt);
        }
    }
    all.sort_by(f64::total_cmp);
    let at = |share: f64| all[((all.len() - 1) as f64 * share) as usize];
    println!("over {} places on land, what an open tree feels: {:.1}, {:.1}, {:.1}, {:.1}, {:.1} m/s", all.len(), at(0.0), at(0.25), at(0.5), at(0.75), at(1.0));
    assert!(at(0.0) < 2.0 && at(0.5) < 4.5 && at(1.0) > 3.5 && at(1.0) < 9.0, "no land's every tree is thrown");
}

#[test]
fn each_kind_bends_by_its_habit() {
    use world::numbers::kinds::Kind;
    let of = |k: Kind| Habit::of(k as usize * world::woods::AGES + 2);
    assert_eq!([of(Kind::Oak), of(Kind::Spruce), of(Kind::Palm), of(Kind::TreeFern), of(Kind::ColumnCactus)], [Habit::Broad, Habit::Conifer, Habit::Palm, Habit::Fern, Habit::Stiff]);
}
