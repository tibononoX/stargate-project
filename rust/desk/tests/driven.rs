//! A world driven by orders (`desk::driven`), with no window: what stands round one told in words, by the gate of world 3000 and its jumper.
#![cfg(feature = "watch")]
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::driven::round::{states, use_key};
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use sim::beat::{Asked, USE};
use world::worlds::Which;

/// What the use key would do, told from too far behind the jumper, from near its ramp, turned away from it, then with it down; and what it changed.
#[test]
fn what_the_use_key_would_do_is_told_as_it_is() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [11.0, 12.0, 1.7, 0.0, 0.0], ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    let mut on = |f: &mut Flown, foot: f64, (yaw, pitch): (f64, f64), does: u8| {
        f.step(&Asked { walks: true, foot: [0.0, -foot], yaw, pitch, does, ..Asked::default() });
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    };
    let does = |f: &Flown| use_key(f).map_or("on foot, no use key".into(), |k| k.1);
    // (Where one's feet are is known a beat after one is on foot.)
    (0..4).for_each(|_| on(&mut f, 0.0, (0.0, 0.1), 0));
    assert!(does(&f).starts_with("nothing: the ramp is too far, 2 m at the most"), "from 12 m: {}", does(&f));
    for _ in 0..900 {
        if f.over.under.chart.flat(f.at.up, f.over.radius())[1] < 7.2 {
            break;
        }
        on(&mut f, 1.0, (0.0, 0.5), 0);
    }
    (0..30).for_each(|_| on(&mut f, 0.0, (0.0, 0.5), 0));
    assert_eq!(does(&f), "lower the ramp", "near it, up");
    on(&mut f, 0.0, (3.0, 0.1), 0);
    assert_eq!(does(&f), "nothing in reach", "turned from it");
    let was = states(&f);
    on(&mut f, 0.0, (0.0, 0.5), 0);
    on(&mut f, 0.0, (0.0, 0.5), USE);
    (0..10).for_each(|_| on(&mut f, 0.0, (0.0, 0.5), 0));
    let changed = desk::driven::round::changed(&was, &states(&f));
    assert_eq!(changed, "F: raise the ramp; the ramp: going down");
    for _ in 0..600 {
        on(&mut f, 0.0, (0.0, 0.5), 0);
    }
    assert!(states(&f).contains(&("the ramp".into(), "down".into())), "{:?}", states(&f));
    assert!(desk::driven::round::told(&f, true).contains("behind it"), "{}", desk::driven::round::told(&f, true));
}
