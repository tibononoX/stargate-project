//! A world's clouds from high up behind the weather's switch (desk/src/clouded.rs, draw/src/clouds.rs): they come once switched on, with as much of them as its weather
//! has; switched off, the view is what it was and nothing of them is kept. In a turn that is a timing, what their pass costs.
mod common;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use base::jobs::Pool;
use desk::bench;
use desk::card::Card;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use draw::scene::Scene;
use world::worlds::Which;

const NOW: f64 = 1_765_000_000_000.0;

fn frames(card: &Card, pool: &Pool, flown: &mut Flown, scene: &mut Scene, n: usize) -> Vec<u8> {
    for _ in 0..n {
        flown.frame(card, pool, scene, 0.0).expect("a frame");
    }
    bench::next(card, scene).expect("read")
}
/// How far two pictures are apart, a pixel's colour on the mean, of 255.
fn apart(a: &[u8], b: &[u8]) -> f64 {
    a.iter().zip(b).map(|(a, b)| f64::from(a.abs_diff(*b))).sum::<f64>() / a.len() as f64 * 4.0 / 3.0
}

#[test]
fn they_come_with_the_switch_and_go_with_it() {
    let size = if bench::timing() { [2560, 1440] } else { [640, 360] };
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { place: [45.0, 0.0, 2.5e6, 0.0, 75.0], hour: Some(13.0), now: Some(NOW), ..From::default() };
    let (mut flown, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, (size, common::PLAIN), trust).expect("a world");
    flown.settled(&card, &pool, &mut scene).expect("settled");
    let bare = frames(&card, &pool, &mut flown, &mut scene, 4);
    let still = apart(&bare, &frames(&card, &pool, &mut flown, &mut scene, 4));
    assert!(!scene.clouds_has(), "off by itself, and nothing of them there");
    let before = bench::timing().then(|| bench::timed(&card, &mut scene, 300).expect("timed").told());

    flown.clouded.on = true;
    let began = Instant::now();
    // (Their map, their shapes and their pass's program made meanwhile; then come in over a second and a half.)
    while !scene.clouds_drawn() {
        flown.frame(&card, &pool, &mut scene, 0.02).expect("a frame");
        assert!(began.elapsed() < Duration::from_secs(120), "they do not come: {:?}", scene.clouds_failed());
        std::thread::sleep(Duration::from_millis(2));
    }
    println!("there after {:.1} s", began.elapsed().as_secs_f64());
    for _ in 0..100 {
        flown.frame(&card, &pool, &mut scene, 0.02).expect("a frame");
    }
    let clouded = frames(&card, &pool, &mut flown, &mut scene, 4);
    let more = apart(&bare, &clouded);
    if let Some(before) = before {
        println!("without them: {before}\nwith them: {}", bench::timed(&card, &mut scene, 300).expect("timed").told());
    }

    flown.clouded.on = false;
    let after = apart(&bare, &frames(&card, &pool, &mut flown, &mut scene, 4));
    println!("two views of the same {still:.2} apart; with its clouds {more:.2}; without them again {after:.2}");
    assert!(more > 2.0 && more > 4.0 * still, "its clouds are seen: {more} against {still}");
    assert!(after < 1.0 && after < 0.25 * more, "without them it is as it was: {after}");
    assert!(!scene.clouds_has(), "and nothing of them is kept");
}
