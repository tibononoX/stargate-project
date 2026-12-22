//! The sea's colour by its depth and what lies under it (9b, t; the owner, 2026-12-22: "Yes, make sea look realistic too"): its floor seen
//! through clear water, near as from afar (`world/rules/seaDepth.wgsl`).
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::Flown;
use desk::start::From;
use desk::told::By;
use desk::{bench, open};
use world::worlds::Which;

/// How light each pixel of a picture is ((2 R + 5 G + B) / 8, of 255), sorted.
fn lightness(picture: &[u8]) -> Vec<f64> {
    let mut all: Vec<f64> = picture.chunks_exact(4).map(|p| (2.0 * f64::from(p[0]) + 5.0 * f64::from(p[1]) + f64::from(p[2])) / 8.0).collect();
    all.sort_by(f64::total_cmp);
    all
}

/// From 2 km straight down over a bank on world 3000's warm shelf (1.62 N, 50.77 W, its sea's coldest month some 29 °C), its land before its
/// air: its floor shows, pale sand a metre or two down, coral and sea grass on it, its edge falling into blue water, where today's sea was one
/// flat green whatever its depth. Measured on 2026-12-22, from the tenth darkest pixels to the tenth lightest: 36 to 134 of 255 (98 apart);
/// today's look over the same floor 47 to 76 (29 apart). (112 and 22 before its map's levels were one land, rust-plan/13, step 1: the bank moved a little.)
#[test]
fn a_warm_bank_shows_its_floor() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { place: [0.0, 0.0, 2000.0, 0.0, 90.0], on: Some([1.62, -50.77]), hour: Some(20.0), now: Some(1.765e12), clear: true, ..From::default() };
    let (mut flown, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    flown.before_air = true;
    let mut spread = |on: bool| {
        flown.look_from_high(on, &card, &scene);
        flown.settled(&card, &pool, &mut scene).expect("settled");
        let all = lightness(&bench::picture(&card, &mut scene).expect("a picture"));
        let (dark, light) = (all[all.len() / 10], all[all.len() * 9 / 10]);
        println!("{}: from {dark:.0} to {light:.0} of 255", if on { "its floor" } else { "today's" });
        (dark, light)
    };
    let (dark, light) = spread(true);
    let (was_dark, was_light) = spread(false);
    assert!(light - dark > 60.0 && light > 110.0, "its floor: {dark:.0} to {light:.0}");
    assert!(light - dark > 3.0 * (was_light - was_dark), "today's {was_dark:.0} to {was_light:.0}, its floor's {dark:.0} to {light:.0}");
}
