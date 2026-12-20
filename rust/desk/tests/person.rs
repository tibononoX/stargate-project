//! The person one plays, walking on world 3000 before its gate: seen from behind him once the view key has been pressed twice (near, then the
//! middle distance), the camera some metres behind and above his feet.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use sim::beat::{Asked, VIEW};
use world::worlds::Which;

#[test]
fn he_is_seen_from_behind() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [0.0, 9.0, 1.7, 0.0, 0.0], ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([640, 360], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    for k in 0..240 {
        let does = if k == 10 || k == 20 { VIEW } else { 0 };
        let foot = if k < 150 { [0.3, -1.0] } else { [0.0; 2] };
        f.step(&Asked { walks: true, foot, yaw: f.at.yaw, pitch: f.at.pitch, does, ..Asked::default() });
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    }
    let (chart, r) = (f.over.under.chart, f.over.radius());
    let [x, z] = chart.flat(f.at.up, r);
    let drawn = f.walking.drawn.expect("seen from behind him");
    let [ex, ez] = chart.flat(drawn.up, r);
    let (back, up) = (((ex - x).powi(2) + (ez - z).powi(2)).sqrt(), drawn.y - (f.at.y - desk::walking::EYES));
    println!("the camera {back:.2} m back and {up:.2} m up from his feet; he went from 9 m before the gate to {x:.2}, {z:.2}");
    assert!(f.walking.view == sim::rig::View::Middle && (3.0..8.0).contains(&back) && (0.5..4.0).contains(&up), "{back}, {up}");
    if let Ok(to) = std::env::var("PERSON_SHOTS") {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        scene.draw(&card.queue, &mut encoder, None, None);
        card.queue.submit([encoder.finish()]);
        std::fs::write(format!("{to}/person.rgba"), draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read")).expect("written");
    }
}

/// The jumper parked by the gate of world 3000, seen through his eyes from 11 m off: drawn (pictures for whoever asks: PERSON_SHOTS).
#[test]
fn the_jumper_is_drawn_by_the_gate() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [11.0, 13.0, 1.7, 0.0, 3.0], ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([640, 360], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    for _ in 0..30 {
        f.step(&Asked { walks: true, yaw: f.at.yaw, pitch: f.at.pitch, ..Asked::default() });
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    }
    assert!(f.ship.is_some() && scene.ship_has(), "parked and given to the scene");
    // (Sat in it, the view key: from outside it, behind it and over it.)
    f.sit();
    for k in 0..90 {
        f.step(&Asked { walks: true, does: if k == 1 { VIEW } else { 0 }, ..Asked::default() });
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    }
    let (chart, r) = (f.over.under.chart, f.over.radius());
    let [ex, ez] = chart.flat(f.at.up, r);
    let b = f.ship.as_ref().expect("its body").flying.ship;
    let off = ((ex - b.at[0]).powi(2) + (ez - b.at[2]).powi(2)).sqrt();
    println!("seated, from outside: {off:.1} m off it, {:.1} m over it", f.at.y - b.at[1]);
    assert!((15.0..30.0).contains(&off) && f.at.y > b.at[1], "{off}");
    if let Ok(to) = std::env::var("PERSON_SHOTS") {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        scene.draw(&card.queue, &mut encoder, None, None);
        card.queue.submit([encoder.finish()]);
        std::fs::write(format!("{to}/jumper.rgba"), draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read")).expect("written");
    }
}
