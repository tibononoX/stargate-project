//! Through the gate to the world dialled: on foot into its open event horizon, and one stands before the gate there.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use sim::beat::Asked;
use sim::passing::STEPS_OUT;
use world::worlds::Which;

/// The gate of world 3000, its first address dialled 20 s ago: walked into 0.4 m right of its middle, one is in the world of that address once
/// it is made, 0.4 m to one's right of its gate's middle still, and steps out by oneself to right in front of it.
#[test]
fn one_steps_through_the_gate_to_the_world_dialled() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [0.4, 3.0, 1.7, 0.0, 0.0], dialled: Some(20_000.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([640, 360], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    let walking = Asked { walks: true, foot: [0.0, -1.0], ..Asked::default() };
    let (began, mut going) = (std::time::Instant::now(), 0);
    while f.trip.gone == 0 && began.elapsed().as_secs() < 120 {
        f.step(&walking);
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
        if f.trip.going() {
            std::thread::sleep(std::time::Duration::from_millis(2));
            going += 1;
        }
        // (Pictures of the tunnel for whoever asks: TRIP_SHOTS, the folder they go to.)
        if let (Ok(to), true) = (std::env::var("TRIP_SHOTS"), [30, 120, 240, 400, 520, 640].contains(&going)) {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            scene.draw(&card.queue, &mut encoder, None, None);
            card.queue.submit([encoder.finish()]);
            std::fs::write(format!("{to}/trip-{going}.rgba"), draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read")).expect("written");
        }
    }
    let which = f.over.place().mapped.facts.which;
    let there = f.gated.as_ref().and_then(|g| g.dialled.as_ref()).and_then(|d| d.machine.seed_of(d.here));
    assert_eq!((f.trip.gone, Some(which.seed), which.seed == 3000), (1, there, false), "there in {:.1} s", began.elapsed().as_secs_f64());
    println!("there in {:.1} s", began.elapsed().as_secs_f64());
    // (One's back to it: the view as the arrival left it.)
    let still = Asked { walks: true, yaw: f.at.yaw, ..Asked::default() };
    for _ in 0..150 {
        f.step(&still);
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    }
    let [x, z] = f.over.under.chart.flat(f.at.up, f.over.radius());
    assert!((x + 0.4).abs() < 0.05 && (STEPS_OUT.stops..STEPS_OUT.stops + 0.4).contains(&z), "out of it by oneself, right in front: {x:.2}, {z:.2}");
    assert!(f.gated.as_ref().and_then(|g| g.dialled.as_ref()).is_some_and(|d| d.here == 2 && d.moves.is_some_and(|m| m.wormhole.is_some())), "the gate there is the wormhole's other end, open");
}
