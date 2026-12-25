//! Hot fast stars' ovals (`rules::oval`), held to the table of docs/rust-plan/19-the-suns/05-flares-and-ovals.md, itself held to measured stars.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use rules::environment::seeded_planet;
use rules::oval::{Oval, oval_of};
use rules::stars::{StarLayout, StellarKind};
use rules::system::star_system;

/// A star's warmth; its share; how much wider than tall, %; its pole's and its waist's warmth, K; how bright its waist beside its pole.
type Row = (f64, f64, f64, f64, f64, f64);
const TABLE: [Row; 9] = [
    (7800.0, 0.5, 9.0, 8220.0, 7560.0, 0.75),
    (7800.0, 0.9, 21.0, 8620.0, 7200.0, 0.54),
    (7800.0, 0.99, 35.0, 8960.0, 6660.0, 0.35),
    (9700.0, 0.5, 8.0, 10_180.0, 9420.0, 0.80),
    (9700.0, 0.9, 26.0, 10_900.0, 8730.0, 0.53),
    (9700.0, 0.99, 40.0, 11_270.0, 7890.0, 0.35),
    (17_000.0, 0.5, 8.0, 17_800.0, 16_540.0, 0.87),
    (17_000.0, 0.9, 25.0, 19_060.0, 15_360.0, 0.66),
    (17_000.0, 0.99, 38.0, 19_660.0, 14_140.0, 0.52),
];

#[test]
fn an_oval_is_as_the_table_says() {
    for (kelvin, u, wider, pole, waist, bright) in TABLE {
        let what = format!("{kelvin} K, {u}");
        let o = Oval::of_share(kelvin, u).expect("an oval");
        assert!((100.0 * o.wider() - wider).abs() < 1.0, "{what}: {} % wider, for {wider}", 100.0 * o.wider());
        assert!((o.pole_k / pole - 1.0).abs() < 0.005 && (o.waist_k / waist - 1.0).abs() < 0.005, "{what}: {o:?}");
        let [w, p] = o.bright(kelvin);
        assert!((w / p - bright).abs() < 0.015, "{what}: {} for {bright}", w / p);
        // (From its waist to its pole and no farther, warmer all the way.)
        assert!((o.warmth(0.0) - o.waist_k).abs() < 1e-9 && (o.warmth(1.0) - o.pole_k).abs() < 1e-9);
        assert!((0..20).all(|k| o.warmth(f64::from(k) / 20.0) < o.warmth(f64::from(k + 1) / 20.0)), "{what}");
        // (As big on the whole as the round star it was.)
        assert!((o.waist * o.waist * o.pole - 1.0).abs() < 0.12, "{what}: {o:?}");
    }
    assert!([3000.0, 5778.0, 6450.0].iter().all(|k| Oval::of_share(*k, 1.0).is_none()), "under it a star turns slowly");
}

/// On the game's own worlds: as many as the plan found; none held round by a mate near it; the same each time it is asked.
#[test]
fn one_hot_sun_in_four_is_a_tenth_wider_than_tall() {
    let (mut hot, mut tenth, mut fifth, mut held) = (0, 0, 0, 0);
    for seed in 0..6000 {
        let s = star_system(&seeded_planet(seed), seed);
        if s.star.kind != StellarKind::Main || s.star.temperature <= 6450.0 {
            continue;
        }
        let o = oval_of(&s, &s.star, seed);
        assert_eq!(o, oval_of(&s, &s.star, seed));
        let round = 365.25 * (s.separation.powi(3) / s.stars.iter().take(2).map(|x| x.mass).sum::<f64>()).sqrt();
        if s.layout != StarLayout::Single && s.layout.paired() && round < 10.0 {
            assert!(o.is_none(), "{seed}: {round} days");
            held += 1;
            continue;
        }
        let wider = o.map_or(0.0, |o| o.wider());
        assert!((0.0..=0.5).contains(&wider));
        hot += 1;
        tenth += u32::from(wider > 0.1);
        fifth += u32::from(wider > 0.2);
    }
    let of = |n: u32| f64::from(n) / f64::from(hot);
    println!("{hot} hot suns, {held} held round; {:.3} over a tenth, {:.3} over a fifth", of(tenth), of(fifth));
    assert!((0.18..0.32).contains(&of(tenth)) && (0.05..0.13).contains(&of(fifth)), "{} {}", of(tenth), of(fifth));
}
