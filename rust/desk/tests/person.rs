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

/// Up the jumper's ramp into its cockpit: from behind it, the use key on its ramp lowers it; walked up it and along, the use key on the pilot's
/// seat sets him down into it, then he flies it; up from it, he stands aboard. Along its cabin his body's feet are on its floor, not on the land
/// under it (the owner's play-through, 2026-12-21: "floor in slippery, player clipping through"). Seated, the view is from his eyes (the same:
/// "Sitting on pilot seat puts your view way too low"; the picture of it for whoever asks: PERSON_SHOTS).
#[test]
fn he_walks_aboard_and_sits_down() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [11.0, 12.0, 1.7, 0.0, 0.0], ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    let turned = |f: &mut Flown, scene: &mut draw::scene::Scene, foot: [f64; 2], (yaw, pitch): (f64, f64), does: u8| {
        f.step(&Asked { walks: true, foot, yaw, pitch, does, pace: 0, ..Asked::default() });
        f.frame(&card, &pool, scene, 1.0 / 60.0).expect("a frame");
    };
    to_its_ramp(&mut f, &mut scene, &turned);
    // (Up it and along, then the use key now and then on what is ahead and a little down, till he sits.)
    let (mut k, mut off, mut cabin) = (0, 0.0_f64, 0);
    while k < 1200 && !f.boarding.as_ref().is_some_and(|b| b.sitting.is_some()) {
        // (In its cabin, past the ramp's top: the ground his body's feet are put on against where he stands, which is its floor.)
        let z = chart_z(&f);
        if let (Some(feet), Some(on), true) = (f.walking.feet(), f.walking.person.as_ref().and_then(desk::personed::Personed::footing), z < 4.0 && z > 1.5) {
            off = off.max((on[0] - feet[1]).abs()).max((on[1] - feet[1]).abs());
            cabin += 1;
        }
        // (Inside, turned to the pilot's seat, the use key on it.)
        // (Down the middle to beside it, then turned to it.)
        let inside = chart_z(&f) < 0.85;
        let aim = if inside {
            let b = f.ship.as_ref().unwrap().flying.ship;
            let spot = sim::seated::places()[sim::seated::pilot()].spot;
            let seat = forms::jumper::told::out_of_ship(&desk::boarding::parked_of(&b), core::array::from_fn(|k| 0.5 * (spot.lo[k] + spot.hi[k])));
            let [x, z] = f.over.under.chart.flat(f.at.up, f.over.radius());
            let (dx, dz) = (seat[0] - x, seat[2] - z);
            ((-dx).atan2(-dz), (f.at.y - seat[1]).atan2(dx.hypot(dz)), dx.hypot(dz))
        } else {
            (0.0, 0.35, 9.0)
        };
        let by = aim.2 < 1.2;
        turned(&mut f, &mut scene, if by { [0.0; 2] } else { [0.0, -1.0] }, (aim.0, aim.1), if by && k % 10 == 0 { sim::beat::USE } else { 0 });
        k += 1;
    }
    let (b, ship) = (f.boarding.as_ref().expect("at its ramp"), f.ship.as_ref().expect("parked").flying.ship);
    println!("sitting down after {k} beats; he went up to {:.2} m over its foot; in its cabin {cabin} beats, his body's feet put on ground {off:.3} m from its floor at most", f.walking.feet().map_or(f64::NAN, |p| p[1] - sim::views::foot_of(&ship)[1]));
    assert!(cabin > 30 && off < 0.01, "his feet put on its floor along its cabin, not on the land under it: {off:.3} m from it at most, over {cabin} beats");
    assert!(b.sitting.is_some(), "sat down in its pilot's seat");
    for _ in 0..150 {
        turned(&mut f, &mut scene, [0.0; 2], (0.0, 0.0), 0);
    }
    assert!(f.seated, "its pilot once set down");
    // (The view from the seat is from his eyes as he sits there, as today's: it was far lower, the owner's play-through, 2026-12-21.)
    let eye = f.walking.person.as_ref().and_then(|p| p.head(sim::bob::EYES)).expect("his head");
    let [x, z] = f.over.under.chart.flat(f.at.up, f.over.radius());
    let off = ((x - eye[0]).powi(2) + (f.at.y - eye[1]).powi(2) + (z - eye[2]).powi(2)).sqrt();
    let floor = sim::views::foot_of(&ship)[1] + sim::ship::STANDS + forms::jumper::cabin::floor();
    let own = forms::jumper::told::into_ship(&desk::boarding::parked_of(&ship), eye, false);
    println!("seated, the view {off:.4} m from his eyes, {:.3} m over its floor; his eyes in its frame {own:?}", f.at.y - floor);
    if let Ok(to) = std::env::var("PERSON_SHOTS") {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        scene.draw(&card.queue, &mut encoder, None, None);
        card.queue.submit([encoder.finish()]);
        std::fs::write(format!("{to}/seated.rgba"), draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read")).expect("written");
    }
    assert!(off < 0.03, "the view from the seat {off:.3} m from his eyes");
    turned(&mut f, &mut scene, [0.0; 2], (0.0, 0.0), sim::beat::LEAVE);
    let [x, z] = f.over.under.chart.flat(f.at.up, f.over.radius());
    println!("up from it at {x:.2}, {z:.2}, eyes {:.2} m over its foot", f.at.y - sim::views::foot_of(&ship)[1]);
    assert!(!f.seated && f.walks && (x - 11.0).abs() < 1.5 && (z - 2.0).abs() < 3.0, "standing aboard");
}

/// How far he is along the chart's z, toward the gate's plane, m.
fn chart_z(f: &Flown) -> f64 {
    f.over.under.chart.flat(f.at.up, f.over.radius())[1]
}
/// From behind the jumper to its ramp's end, then the use key on it, looking down at it, till it is down.
fn to_its_ramp(f: &mut Flown, scene: &mut draw::scene::Scene, turned: &dyn Fn(&mut Flown, &mut draw::scene::Scene, [f64; 2], (f64, f64), u8)) {
    let (mut k, mut lowered, mut pressed) = (0, false, 0);
    while k < 900 && !lowered {
        let near = chart_z(f) < 7.2;
        // (Pressed again only if a second went by and nothing moved: what is looked at may be missed.)
        let press = near && k >= pressed;
        if press {
            pressed = k + 150;
        }
        turned(f, scene, if near { [0.0; 2] } else { [0.0, -1.0] }, (0.0, 0.5), if press { sim::beat::USE } else { 0 });
        lowered = f.boarding.as_ref().is_some_and(|b| b.look(&f.ship.as_ref().unwrap().flying.ship).turn > 0.1);
        k += 1;
    }
    assert!(lowered, "its ramp lowered, {:.2} m from the gate's plane", chart_z(f));
    for _ in 0..400 {
        turned(f, scene, [0.0; 2], (0.0, 0.0), 0);
    }
}

/// Into the jumper's cabin at night, its lamps lit: seen as a lit room, not white; its lamps dimmed by the dark outside and the eye metered by
/// them, as today's (the owner, 2026-12-22: "jumper light is overly bright"; video 4, 0:08 to 0:31; the picture for whoever asks:
/// PERSON_SHOTS).
#[test]
fn its_cabin_at_night_is_seen_not_white() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(3.0), now: Some(1_765_000_000_000.0), place: [11.0, 12.0, 1.7, 0.0, 0.0], ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    let turned = |f: &mut Flown, scene: &mut draw::scene::Scene, foot: [f64; 2], (yaw, pitch): (f64, f64), does: u8| {
        f.step(&Asked { walks: true, foot, yaw, pitch, does, pace: 0, ..Asked::default() });
        f.frame(&card, &pool, scene, 1.0 / 60.0).expect("a frame");
    };
    to_its_ramp(&mut f, &mut scene, &turned);
    let outside = f.over.light.open()[0];
    // (Up it and along to the middle of its cabin, then three seconds there looking along it.)
    let mut k = 0;
    while k < 900 && chart_z(&f) > 2.5 {
        turned(&mut f, &mut scene, [0.0, -1.0], (0.0, 0.1), 0);
        k += 1;
    }
    for _ in 0..180 {
        turned(&mut f, &mut scene, [0.0; 2], (0.0, 0.1), 0);
    }
    let room = f.over.light.room;
    let mut encoder = card.device.create_command_encoder(&Default::default());
    scene.draw(&card.queue, &mut encoder, None, None);
    card.queue.submit([encoder.finish()]);
    let picture = draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read");
    if let Ok(to) = std::env::var("PERSON_SHOTS") {
        std::fs::write(format!("{to}/cabin_night.rgba"), &picture).expect("written");
    }
    let pixels = picture.len() / 4;
    let mean = picture.chunks(4).map(|p| (f64::from(p[0]) + f64::from(p[1]) + f64::from(p[2])) / (3.0 * 255.0)).sum::<f64>() / pixels as f64;
    let white = picture.chunks(4).filter(|p| p[0] > 245 && p[1] > 245 && p[2] > 235).count() as f64 / pixels as f64;
    println!("in its cabin at night after {k} beats, {:.2} m along: its room {:.2} of the view, {:.1} lux; the eye open {:.1} (outside {outside:.1}); the picture's mean {mean:.3}, {:.1} % white", chart_z(&f), room.map_or(0.0, |r| r.share), room.map_or(0.0, |r| r.lux), f.over.light.open()[0], 100.0 * white);
    assert!(white < 0.05 && mean < 0.6, "its cabin seen, not blown white: the picture's mean {mean:.3}, {:.1} % white", 100.0 * white);
    assert!(room.is_some_and(|r| r.share > 0.5 && r.lux > 0.0), "the eye metered by its cabin, its lamps lit");
}

/// The jumper lying on hillsides of some 5 and 15 degrees, its nose across the slope: up its ramp, along its cabin to its cockpit and out again, his
/// feet on its floor all along, no wall of it let through (ticket 131: it had neither floor nor walls there). Then flown at 100 m/s and turning, got up
/// from its seat, to its back and to the seat again: he goes with it, only his own steps move him in it (ticket 133: it slid away under him); and sat
/// in it banked and pitched 45 degrees he is as he sits in it level (ticket 132). Pictures for whoever asks: PERSON_SHOTS.
#[test]
fn he_walks_in_it_on_a_slope_and_as_it_flies() {
    use forms::jumper::told::{into_ship, out_of_ship};
    use sim::ship::{STANDS, matrix_of, round_up, times};
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [11.0, 12.0, 1.7, 0.0, 0.0], ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([640, 360], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    f.step(&Asked { walks: true, ..Asked::default() });
    let r = f.over.radius();
    let floor = |_: f64| forms::jumper::cabin::floor();
    let own = |f: &Flown| {
        let b = f.ship.as_ref().unwrap().flying.ship;
        f.walking.feet().map(|p| into_ship(&desk::boarding::parked_of(&b), p, false))
    };
    // (Turned to a place of the ship's own frame, a step that way; how far off it, level.)
    let goes = |f: &mut Flown, to: [f64; 2], walks: bool, does: u8, throttle: f64| {
        let p = desk::boarding::parked_of(&f.ship.as_ref().unwrap().flying.ship);
        let feet = f.walking.feet().unwrap();
        let at = out_of_ship(&p, [to[0], into_ship(&p, feet, false)[1], to[1]]);
        let d = f.walking.own_way([at[0] - feet[0], at[1] - feet[1], at[2] - feet[2]]);
        f.step(&Asked { walks: true, foot: [0.0, if walks { -1.0 } else { 0.0 }], yaw: (-d[0]).atan2(-d[2]), pitch: 0.15, does, pace: 0, throttle, ..Asked::default() });
        d[0].hypot(d[2])
    };
    let shot = |f: &mut Flown, scene: &mut draw::scene::Scene, name: &str| {
        let Ok(to) = std::env::var("PERSON_SHOTS") else { return };
        for _ in 0..4 {
            f.frame(&card, &pool, scene, 1.0 / 60.0).expect("a frame");
        }
        let mut encoder = card.device.create_command_encoder(&Default::default());
        scene.draw(&card.queue, &mut encoder, None, None);
        card.queue.submit([encoder.finish()]);
        std::fs::write(format!("{to}/{name}.rgba"), draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read")).expect("written");
    };
    for wanted in [5.0_f64, 15.0] {
        // (A hillside so steep and even under all of it, the nearest to the gate.)
        let chart = f.over.under.chart;
        let land = |f: &mut Flown, x: f64, z: f64| f.land_at([x, z]).unwrap_or(f64::NAN);
        // (How far off what is asked it is there, and its slope each way.)
        let slope = |f: &mut Flown, x: f64, z: f64| {
            let h = [[7.0, 0.0], [-7.0, 0.0], [0.0, 7.0], [0.0, -7.0], [0.0, 0.0], [4.0, 4.0], [-4.0, -4.0]].map(|d: [f64; 2]| land(f, x + d[0], z + d[1]));
            let (gx, gz) = ((h[0] - h[1]) / 14.0, (h[2] - h[3]) / 14.0);
            let uneven = (h[0] + h[1] - 2.0 * h[4]).abs() + (h[2] + h[3] - 2.0 * h[4]).abs() + (h[5] - h[4] - 4.0 * (gx + gz)).abs() + (h[6] - h[4] + 4.0 * (gx + gz)).abs();
            ((gx.hypot(gz).atan().to_degrees() - wanted).abs() + 3.0 * uneven, gx, gz)
        };
        let mut best = (f64::INFINITY, [0.0; 2]);
        for k in 0..3000 {
            let (far, a) = (30.0 + 0.09 * f64::from(k), f64::from(k) * 2.399);
            let (x, z) = (far * a.cos(), far * a.sin());
            let off = slope(&mut f, x, z).0;
            if off < best.0 {
                best = (off, [x, z]);
            }
        }
        // (Its land there made as finely as one stands on it, then measured again.)
        let [x, z] = best.1;
        f.at = world::moment::At { up: chart.way([x, z], r), y: land(&mut f, x, z) + desk::walking::EYES, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        f.walking.stood();
        f.settled(&card, &pool, &mut scene).expect("settled there");
        let (_, gx, gz) = slope(&mut f, x, z);
        let steep = gx.hypot(gz).atan();
        // (Its nose halfway between up the slope and along it, so that it is pitched and rolled; laid on it, asleep, its belly just clear.)
        let yaw = gx.atan2(gz) + 0.8;
        let l = gx.hypot(gz).max(1e-9);
        let s = (steep / 2.0).sin();
        let q = times([(steep / 2.0).cos(), -gz / l * s, 0.0, gx / l * s], round_up(yaw));
        let m = matrix_of(q);
        let up = [m[3], m[4], m[5]];
        let ground = land(&mut f, x, z) + 0.12;
        let b = &mut f.ship.as_mut().unwrap().flying.ship;
        *b = sim::ship::Body::parked([x, ground, z], 0.0);
        (b.at, b.q) = ([x + up[0] * STANDS, ground + up[1] * STANDS, z + up[2] * STANDS], q);
        println!("{wanted} degrees asked: {:.1} at {x:.0}, {z:.0}, its up {up:?} against the land's {:?}", steep.to_degrees(), [-gx, 1.0, -gz]);
        assert!(((-gx * up[0] - gz * up[2] + up[1]) / (1.0 + gx * gx + gz * gz).sqrt()) > 0.999, "laid as the land lies");
        // (He, behind it, looking at it.)
        let p = desk::boarding::parked_of(b);
        let [hx, _, hz] = out_of_ship(&p, [0.0, 0.0, -sim::ship::LONG / 2.0 - 5.0]);
        let there = land(&mut f, hx, hz);
        f.at = world::moment::At { up: chart.way([hx, hz], r), y: there + desk::walking::EYES, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        f.walking.stood();
        f.step(&Asked { walks: true, ..Asked::default() });
        // (Its ramp down, anew where it was: it rests on the ground it is let down on.)
        for _ in 0..if wanted == 5.0 { 1 } else { 2 } {
            f.boarding.as_mut().unwrap().ramp();
            for _ in 0..450 {
                goes(&mut f, [0.0, 0.0], false, 0, 0.0);
            }
        }
        // (In to the cockpit, back out.)
        let (mut off, mut aside, mut inside, mut most, mut leapt) = (0.0_f64, 0.0_f64, 0, f64::NEG_INFINITY, 0.0_f64);
        let mut last = own(&f).unwrap();
        for (to, beats) in [([0.0, 1.0], 1400), ([0.9, -1.0], 300), ([-1.4, -1.4], 300), ([0.0, -2.4], 300), ([0.0, -9.5], 1400)] {
            for _ in 0..beats {
                if goes(&mut f, to, true, 0, 0.0) < 0.1 {
                    break;
                }
                let at = own(&f).unwrap();
                let by = sim_length([at[0] - last[0], at[1] - last[1], at[2] - last[2]]);
                if by > leapt.max(0.05) {
                    println!("  {by:.3} m in a beat, from {last:?} to {at:?}");
                }
                leapt = leapt.max(by);
                (last, most) = (at, most.max(at[2]));
                if (-2.6..1.0).contains(&at[2]) && f.walking.is_aboard() {
                    inside += 1;
                    off = off.max((at[1] - STANDS - floor(at[2])).abs());
                    aside = aside.max(at[0].abs());
                }
            }
            if to == [0.0, 1.0] {
                shot(&mut f, &mut scene, &format!("slope_{wanted}_cockpit"));
            }
        }
        let feet = f.walking.feet().unwrap();
        let over = feet[1] - land(&mut f, feet[0], feet[2]);
        println!("  in it {inside} beats, as far as {most:.2} m along it, his feet {off:.3} m off its floor at most, {aside:.2} m from its middle at most, {leapt:.3} m in a beat at most; out again {over:.3} m over the land, aboard {}", f.walking.is_aboard());
        assert!(inside > 300 && most > 0.8, "all along its cabin: {inside} beats, to {most:.2} m");
        assert!(off < 0.05, "his feet on its floor: {off:.3} m off it");
        assert!(aside < 1.2, "its walls hold him: {aside:.2} m from its middle");
        assert!(leapt < 0.35, "nothing of him jumps: {leapt:.3} m in a beat");
        assert!(!f.walking.is_aboard() && over.abs() < 0.3, "out on the land again: {over:.3} m over it, {last:?}");
    }
    // In flight: sat in it high up, at 100 m/s.
    let b = &mut f.ship.as_mut().unwrap().flying.ship;
    let yaw = 0.4_f64;
    *b = sim::ship::Body { on: true, flies: true, drive: 1.0, asleep: false, touching: false, v: [100.0 * yaw.sin(), 0.0, 100.0 * yaw.cos()], ..sim::ship::Body::parked([0.0, b.at[1] + 700.0, 0.0], yaw) };
    f.sit();
    let sits = |f: &mut Flown, throttle: f64, fly: [f64; 6]| f.step(&Asked { walks: true, fly, throttle, ..Asked::default() });
    for _ in 0..240 {
        sits(&mut f, 0.35, [0.0; 6]);
    }
    f.step(&Asked { walks: true, throttle: 0.35, does: sim::beat::LEAVE, ..Asked::default() });
    let speed = |f: &Flown| sim_length(f.ship.as_ref().unwrap().flying.ship.v);
    let mut last = own(&f).unwrap();
    println!("up from its seat at {:.0} m/s, {last:?} in it", speed(&f));
    let (mut leapt, mut off, mut turned) = (0.0_f64, 0.0_f64, 0.0_f64);
    let mut sat = false;
    for (to, beats) in [([0.0, -2.0], 700), ([0.0, 1.0], 700)] {
        for _ in 0..beats {
            // (Turned and rolled meanwhile, by whatever hand.)
            f.ship.as_mut().unwrap().flying.ship.w = [0.1, 0.35, 0.25];
            let left = goes(&mut f, to, true, 0, 0.35);
            let at = own(&f).unwrap();
            leapt = leapt.max(sim_length([at[0] - last[0], at[1] - last[1], at[2] - last[2]]));
            off = off.max((at[1] - STANDS - floor(at[2])).abs());
            last = at;
            turned = turned.max(1.0 - matrix_of(f.ship.as_ref().unwrap().flying.ship.q)[4]);
            if left < 0.1 {
                break;
            }
        }
        shot(&mut f, &mut scene, if to[1] < 0.0 { "flown_back" } else { "flown_front" });
        println!("  at {:.0} m/s, {last:?} in it", speed(&f));
        assert!((last[2] - to[1]).abs() < 0.3 && last[0].abs() < 0.6, "walked there in it: {last:?}");
    }
    println!("flown: {leapt:.4} m in it in a beat at most, {off:.3} m off its floor, its up's own up down to {:.2}", 1.0 - turned);
    assert!(leapt < 0.05 && off < 0.05 && turned > 0.3, "only his steps move him in it");
    // (The use key on the pilot's seat, till he is set down into it.)
    let spot = sim::seated::places()[sim::seated::pilot()].spot;
    let seat: [f64; 3] = core::array::from_fn(|k| 0.5 * (spot.lo[k] + spot.hi[k]));
    let head_in = |f: &Flown| {
        let b = f.ship.as_ref().unwrap().flying.ship;
        into_ship(&desk::boarding::parked_of(&b), f.walking.person.as_ref().unwrap().head(sim::bob::EYES).unwrap(), false)
    };
    for k in 0..600 {
        if sat {
            break;
        }
        let p = desk::boarding::parked_of(&f.ship.as_ref().unwrap().flying.ship);
        let [x, z] = f.over.under.chart.flat(f.at.up, r);
        let at = out_of_ship(&p, seat);
        let d = f.walking.own_way([at[0] - x, at[1] - f.at.y, at[2] - z]);
        let far = d[0].hypot(d[2]);
        f.step(&Asked { walks: true, foot: [0.0, if far > 1.0 { -1.0 } else { 0.0 }], yaw: (-d[0]).atan2(-d[2]), pitch: (-d[1]).atan2(far), does: if k % 20 == 10 { sim::beat::USE } else { 0 }, pace: 0, throttle: 0.35, ..Asked::default() });
        sat = f.boarding.as_ref().unwrap().sitting.is_some();
    }
    assert!(sat, "sits down in it as it flies");
    for _ in 0..120 {
        sits(&mut f, 0.35, [0.0; 6]);
    }
    assert!(f.seated);
    // (Level, then banked, pitched: where his head is in it.)
    let mut heads = Vec::new();
    for (name, turn) in [("level", [0.0, 0.0]), ("banked", [0.0, 45f64]), ("pitched", [-45.0, 0.0]), ("both", [30.0, -45.0])] {
        let [a, c] = turn.map(|d| d.to_radians() / 2.0);
        for _ in 0..3 {
            let b = &mut f.ship.as_mut().unwrap().flying.ship;
            (b.q, b.w) = (times(times(round_up(0.4), [a.cos(), a.sin(), 0.0, 0.0]), [c.cos(), 0.0, 0.0, c.sin()]), [0.0; 3]);
            sits(&mut f, 0.35, [0.0; 6]);
        }
        let eye = f.walking.person.as_ref().unwrap().head(sim::bob::EYES).unwrap();
        let [x, z] = f.over.under.chart.flat(f.at.up, r);
        heads.push(head_in(&f));
        println!("{name}: his eyes {:?} in it, the view {:.3} m from them", heads.last().unwrap(), sim_length([x - eye[0], f.at.y - eye[1], z - eye[2]]));
        assert!(sim_length([x - eye[0], f.at.y - eye[1], z - eye[2]]) < 0.05, "{name}: the view from his eyes");
        shot(&mut f, &mut scene, &format!("sat_{name}"));
    }
    assert!(heads.iter().all(|h| sim_length([h[0] - heads[0][0], h[1] - heads[0][1], h[2] - heads[0][2]]) < 1e-3), "sat as he sits level: {heads:?}");
}
fn sim_length(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}
