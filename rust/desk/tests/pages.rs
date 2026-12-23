//! The land baked for afar as it comes in, drawn on the card.
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use world::worlds::Which;

/// The land straight down from 100 km (world 3000, 22.7 N, 40.9 W), where its pages baked for afar begin to come in at the view's rim: the same whichever
/// tiles of eight pixels its pixels fall in (ticket 87: tiles that read no page beside tiles that did cut the rim into squares, up to 54 of 255 apart).
/// Drawn twice, the second 8 pixels narrower with every way through a pixel the same: each pixel lies 4 further in its tile.
#[test]
fn the_pages_come_in_by_pixels_not_by_tiles() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    // (The hour is its gate's, some 150 degrees round: noon there.)
    let picture = |across: u32| {
        let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
        let wide = Some(f64::from(across) / 1280.0);
        let from = From { place: [0.0, 0.0, 100_000.0, 0.0, 90.0], on: Some([22.7, -40.9]), hour: Some(22.0), now: Some(1.765e12), clear: true, wide, ..From::default() };
        let (mut flown, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([across, 720], common::PLAIN), trust).expect("a world");
        flown.look_from_high(true, &card, &scene);
        flown.settled(&card, &pool, &mut scene).expect("settled");
        desk::bench::picture(&card, &mut scene).expect("a picture")
    };
    let (one, other) = (picture(1280), picture(1272));
    let light = |p: &[u8]| p.chunks_exact(4).map(|c| (c[0], c[1], c[2])).collect::<std::collections::HashSet<_>>().len();
    println!("{} colours, {} colours", light(&one), light(&other));
    if let Ok(to) = std::env::var("PAGES_TO") {
        std::fs::write(format!("{to}.1280.rgba"), &one).expect("written");
        std::fs::write(format!("{to}.1272.rgba"), &other).expect("written");
    }
    assert!(light(&one) > 1000, "its land is there");
    let (mut apart, mut most) = (0usize, 0u8);
    for y in 0..720usize {
        for x in 0..1272usize {
            let (a, b) = (4 * (1280 * y + x + 4), 4 * (1272 * y + x));
            let by = (0..3).map(|k| one[a + k].abs_diff(other[b + k])).max().unwrap_or(0);
            (apart, most) = (apart + usize::from(by > 8), most.max(by));
        }
    }
    println!("{apart} pixels over 8 of 255 apart, {most} at the most");
    assert!(apart < 60, "{apart} pixels change with the tile they fall in, by up to {most} of 255");
}
