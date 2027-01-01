//! Through the gate to the world dialled: on foot into its open event horizon, and one stands before the gate there.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::card::Card;
use desk::beats::BEAT;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use draw::scene::Scene;
use sim::beat::Asked;
use sim::passing::STEPS_OUT;
use world::worlds::Which;

/// What a world still waits for before all it shows is in.
fn waits(f: &Flown) -> Vec<&'static str> {
    f.waited().into_iter().filter(|w| w.0).map(|w| w.1).collect()
}
/// A frame of the ride: how long it took, ms; which; its parts over 8 ms.
type Frame = (f64, i32, Vec<(&'static str, f64)>);
/// Put in order, the slowest last, and those told.
fn slowest(frames: &mut [Frame]) {
    frames.sort_by(|a, b| a.0.total_cmp(&b.0));
    for f in frames.iter().rev().take(8) {
        println!("frame {}: {:.1} ms, its parts over 8 ms: {:.1?}", f.1, f.0, f.2);
    }
}

/// The view as it is drawn now, put in a file of that name for whoever asks (TRIP_SHOTS, the folder it goes to).
fn seen(card: &Card, scene: &mut Scene, name: &str) -> Vec<u8> {
    let mut encoder = card.device.create_command_encoder(&Default::default());
    scene.draw(&card.queue, &mut encoder, None, None);
    card.queue.submit([encoder.finish()]);
    let seen = draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read");
    if let Ok(to) = std::env::var("TRIP_SHOTS") {
        std::fs::write(format!("{to}/trip-{name}.rgba"), &seen).expect("written");
    }
    seen
}
/// How much of a view is all white, 0 to 1.
fn white(seen: &[u8]) -> f64 {
    seen.chunks_exact(4).filter(|p| p[..3].iter().all(|v| *v >= 250)).count() as f64 / (seen.len() / 4) as f64
}

/// The gate of world 3000, its first address dialled 20 s ago: walked into 0.4 m right of its middle, its water touched, but not gone through by all of one's body, one may step back out, in that
/// world still. Gone on further in, one is in the world of that address once it is made, 0.4 m to one's right of its gate's middle still, and walks out
/// through its water by oneself to right outside it. The tunnel's white is all one sees as one arrives, and is gone 2.5 s later (ticket 89: it stayed for
/// good).
#[test]
fn one_steps_through_the_gate_to_the_world_dialled() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [0.4, 3.0, 1.7, 0.0, 0.0], dialled: Some(20_000.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([640, 360], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    // (All the way the player asks to run on, to jump and to turn: none of it is heard from the step in to the end of the flash.)
    let walking = Asked { walks: true, foot: [0.0, -1.0], ..Asked::default() };
    let wild = Asked { yaw: 1.0, pitch: 0.5, pace: 2, jump: true, ..walking };
    // (Half through its water, then back out of it: nothing has taken one.)
    let back = Asked { foot: [0.0, 1.0], ..walking };
    let mut beats = 0;
    for (way, till) in [(&walking, -0.3), (&back, 0.6)] {
        while (f.by_the_gate().expect("by the gate")[1] - till) * way.foot[1] < 0.0 && beats < 1200 {
            f.step(way);
            f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
            beats += 1;
        }
        let z = f.by_the_gate().expect("by the gate")[1];
        assert!((z - till).abs() < 0.2 && !f.trip.going() && f.crossing.within == (till < 0.0), "{z:.2} m before it, in {beats} beats");
        if till < 0.0 {
            seen(&card, &mut scene, "within");
        }
    }
    let (began, mut going) = (std::time::Instant::now(), 0);
    // (The world there held back till one has ridden 20 s: the ride goes on as long, and ends only once all that world shows is in, 9c v.)
    f.trip.holds = true;
    let (mut arrived, mut frames, mut let_go, mut ended, mut lately) = (None, Vec::new(), began, began, Vec::new());
    while f.trip.gone == 0 && began.elapsed().as_secs() < 180 {
        f.step(if f.trip.covers() { &wild } else { &walking });
        let from = std::time::Instant::now();
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
        if f.trip.going() {
            frames.push((from.elapsed().as_secs_f64() * 1000.0, going, f.parts.iter().map(|p| (*p.0, p.2.as_secs_f64() * 1000.0)).filter(|p| p.1 > 8.0).collect::<Vec<_>>()));
        }
        if arrived.is_none() && f.over.place().mapped.facts.which.seed != 3000 {
            assert!(f.trip.going(), "gone over to under the tunnel");
            arrived = Some(going);
        }
        f.parts.clear();
        // (Stood before the gate there from the next frames on, one's back to it, whichever way one turns: what is made is made round that place.)
        if arrived.is_some_and(|a| going > a + 5) && f.trip.going() {
            assert!(f.at.y.abs() < 50.0 && (f.at.yaw - std::f64::consts::PI).abs() < 1e-9, "{} m up, turned {}", f.at.y, f.at.yaw);
        }
        // (All hands at it, for as long as that world is waited for.)
        assert!(!f.trip.going() || !f.trip.holds || going < 5 || pool.at_work() == pool.hands(), "{} of {} threads at frame {going}", pool.at_work(), pool.hands());
        f.trip.holds = going < 1200;
        // (From when it may end to when it does, in seconds: the jobs that make what is there take as many whatever the frames take.)
        let now = std::time::Instant::now();
        (let_go, ended) = (if f.trip.holds { now } else { let_go }, if f.trip.going() { now } else { ended });
        if !f.trip.holds && f.trip.going() && lately.last().is_none_or(|l: &(f64, Vec<&str>)| l.1 != waits(&f)) {
            lately.push((now.saturating_duration_since(let_go).as_secs_f64(), waits(&f)));
        }
        if f.trip.going() {
            std::thread::sleep(std::time::Duration::from_millis(2));
            going += 1;
        }
        // (Pictures of the tunnel for whoever asks.)
        if std::env::var("TRIP_SHOTS").is_ok() && [30, 120, 240, 400, 520, 640].contains(&going) {
            seen(&card, &mut scene, &going.to_string());
        }
    }
    let which = f.over.place().mapped.facts.which;
    let there = f.gated.as_ref().and_then(|g| g.dialled.as_ref()).and_then(|d| d.machine.seed_of(d.here));
    assert_eq!((f.trip.gone, Some(which.seed), which.seed == 3000), (1, there, false), "there in {:.1} s", began.elapsed().as_secs_f64());
    let after = ended.saturating_duration_since(let_go).as_secs_f64();
    // (Its far trees' tiles are made on the jobs' threads: 5 to 22 s of it beside other sessions' work, the same code, 2026-12-29.)
    assert!(going > 1200 && after < 45.0, "it ended once let go of, not before: {going} frames, {after:.1} s after; it waited for {lately:.1?}");
    assert!(waits(&f).is_empty(), "all of it in as one comes out: {:?}", waits(&f));
    slowest(&mut frames);
    println!("there in {:.1} s, {after:.1} after let go of ({lately:.1?}); gone over to at frame {arrived:?} of {going}; a frame of the ride {:.1} ms at the half, {:.1} at 99 in 100, {:.1} at most", began.elapsed().as_secs_f64(), frames[frames.len() / 2].0, frames[frames.len() * 99 / 100].0, frames[frames.len() - 1].0);
    f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    assert_eq!(pool.at_work(), pool.threads(), "those that always work, once it is there");
    let arrived = white(&seen(&card, &mut scene, "there-0"));
    assert!(arrived > 0.99, "all white as one arrives: {arrived:.3}");
    // (One's back to it: the view as the arrival left it.)
    let still = Asked { walks: true, yaw: f.at.yaw, ..Asked::default() };
    let (mut flash, mut foretold, mut through) = (0, Vec::new(), None);
    // (The white gone, then the way out of the water walked, right to where one stops.)
    for k in 1..=260 {
        flash += u32::from(f.trip.covers());
        f.step(if f.trip.covers() { &wild } else { &still });
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
        foretold.extend(f.out_in().filter(|s| *s < 0.3).map(|s| f64::from(k) + s / BEAT));
        if !f.crossing.within {
            through.get_or_insert(k);
        }
        if std::env::var("TRIP_SHOTS").is_ok() && [30, 45, 60, 75, 90].contains(&k) {
            seen(&card, &mut scene, &format!("there-{k}"));
        }
    }
    // (One beat a picture here, whatever the picture is told. Its sound is begun by when one will be through: `Behind::set`.)
    let through = f64::from(through.expect("out through the water"));
    let off = foretold.iter().map(|k| (k - through + 0.5) * BEAT).fold([0.0f64; 2], |[a, b], v| [a.min(v), b.max(v)]);
    println!("through the water at frame {through}; foretold over the last 0.3 s to {off:+.3?} s, {} times", foretold.len());
    assert!(foretold.len() > 10 && off[0] > -0.03 && off[1] < 0.03, "{off:?}");
    let left = white(&seen(&card, &mut scene, "there-260"));
    println!("white: {arrived:.3} of the view as one arrives, {left:.3} of it 4.3 s later");
    assert!((30..110).contains(&flash), "locked out to the end of the flash, and no longer: {flash} frames of it");
    assert!(left < 0.5, "the white is gone from over the world there: {left:.3} of the view still is");
    let [x, z] = f.over.under.chart.flat(f.at.up, f.over.radius());
    assert!((x + 0.4).abs() < 0.05 && (STEPS_OUT.stops..STEPS_OUT.stops + 0.4).contains(&z), "out of it by oneself, right in front: {x:.2}, {z:.2}");
    assert!(f.gated.as_ref().and_then(|g| g.dialled.as_ref()).is_some_and(|d| d.here == 2 && d.moves.is_some_and(|m| m.wormhole.is_some())), "the gate there is the wormhole's other end, open");
}

/// How long a ride takes, and its frames, one each 60th of a second as in play: with the jobs' threads that always work, then with all of them (`Flown::all_at_it`), twice,
/// nothing kept of any world. The world is dialled as one stands before its gate, and walked into at once.
#[test]
#[ignore = "a timing: by itself, in a turn of --timing"]
fn what_a_ride_takes() {
    let Some(card) = common::card(false) else { return };
    for few in [true, false, true, false] {
        let pool = Pool::for_this_computer();
        let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
        let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [0.4, 3.0, 1.7, 0.0, 0.0], dialled: Some(20_000.0), ..From::default() };
        let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([1920, 1080], common::PLAIN), trust).expect("a world");
        f.settled(&card, &pool, &mut scene).expect("settled");
        f.trip.few = few;
        let (began, mut frames) = (std::time::Instant::now(), Vec::new());
        while f.trip.gone == 0 && began.elapsed().as_secs() < 180 {
            let from = std::time::Instant::now();
            f.step(&Asked { walks: true, foot: [0.0, -1.0], ..Asked::default() });
            f.parts.clear();
            f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
            let took = from.elapsed();
            if f.trip.going() {
                frames.push((took.as_secs_f64() * 1000.0, frames.len() as i32, f.parts.iter().map(|p| (*p.0, p.2.as_secs_f64() * 1000.0)).filter(|p| p.1 > 8.0).collect::<Vec<_>>()));
            }
            std::thread::sleep(std::time::Duration::from_micros(16_667).saturating_sub(took));
        }
        assert_eq!(f.trip.gone, 1, "there in time");
        let [whole, made, all] = f.trip.rode.expect("its ride");
        slowest(&mut frames);
        let (at, over) = (|q: f64| frames[((frames.len() - 1) as f64 * q) as usize].0, |ms: f64| frames.iter().filter(|f| f.0 > ms).count());
        println!("RIDE {}: {whole:.1} s, its world made {made:.1} s after the step in, all it shows in {all:.1} s later; {} frames: {:.1} ms at the half, {:.1} at 99 in 100, {:.1} at most; {} over 16.7 ms, {} over 33", if few { "few" } else { "all hands" }, frames.len(), at(0.5), at(0.99), at(1.0), over(16.7), over(33.3));
    }
}
