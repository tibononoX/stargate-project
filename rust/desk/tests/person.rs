//! The person one plays, walking on world 3000 before its gate: seen from behind him once the view key has been pressed twice (near, then the
//! middle distance), the camera some metres behind and above his feet.
#![allow(clippy::unwrap_used)]
#[path = "person/aboard.rs"]
mod aboard;
#[path = "person/cost.rs"]
mod cost;
mod common;

use common::shared::on_3000;
use desk::flown::Flown;
use desk::start::From;
use sim::beat::{Asked, VIEW};
use sim::person::holds::Figure;

#[test]
fn he_is_seen_from_behind() {
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [0.0, 9.0, 1.7, 0.0, 0.0], ..From::default() };
    on_3000(from, [640, 360], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        for k in 0..240 {
            let does = if k == 10 || k == 20 { VIEW } else { 0 };
            let foot = if k < 150 { [0.3, -1.0] } else { [0.0; 2] };
            f.step(&Asked { walks: true, foot, yaw: f.at.yaw, pitch: f.at.pitch, does, ..Asked::default() });
            f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
        }
        let (chart, r) = (f.over.under.chart, f.over.radius());
        let [x, z] = chart.flat(f.at.up, r);
        let drawn = f.walking.drawn.expect("seen from behind him");
        let [ex, ez] = chart.flat(drawn.up, r);
        let (back, up) = (((ex - x).powi(2) + (ez - z).powi(2)).sqrt(), drawn.y - (f.at.y - desk::walking::EYES));
        assert_eq!(scene.person.shows(), draw::person::Shows::Whole, "all of him from behind");
        println!("the camera {back:.2} m back and {up:.2} m up from his feet; he went from 9 m before the gate to {x:.2}, {z:.2}");
        assert!(f.walking.view == sim::rig::View::Middle && (3.0..8.0).contains(&back) && (0.5..4.0).contains(&up), "{back}, {up}");
        if let Ok(to) = std::env::var("PERSON_SHOTS") {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            scene.draw(&card.queue, &mut encoder, None, None);
            card.queue.submit([encoder.finish()]);
            std::fs::write(format!("{to}/person.rgba"), draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read")).expect("written");
        }
    });
}

/// The jumper parked by the gate of world 3000, seen through his eyes from 11 m off: drawn (pictures for whoever asks: PERSON_SHOTS).
#[test]
fn the_jumper_is_drawn_by_the_gate() {
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [11.0, 13.0, 1.7, 0.0, 3.0], ..From::default() };
    on_3000(from, [640, 360], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        // (Its shape is made by a job beside the frames: waited for, half a minute at most. Thirty frames were too few on a busy computer.)
        let from = std::time::Instant::now();
        for k in 0.. {
            f.step(&Asked { walks: true, yaw: f.at.yaw, pitch: f.at.pitch, ..Asked::default() });
            f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
            if k >= 30 && (scene.ship_has() || from.elapsed().as_secs() > 30) {
                println!("the jumper there: {}, {k} frames, {:.1} s", f.ship.is_some(), from.elapsed().as_secs_f64());
                break;
            }
        }
        assert!(f.ship.is_some(), "parked");
        assert!(scene.ship_has(), "given to the scene");
        // (Sat in it, the view key: from outside it, behind it and over it.)
        f.sit();
        for k in 0..90 {
            f.step(&Asked { walks: true, does: if k == 1 { VIEW } else { 0 }, ..Asked::default() });
            f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
        }
        let (chart, r) = (f.over.under.chart, f.over.radius());
        let [ex, ez] = chart.flat(f.at.up, r);
        let b = f.ship.as_ref().expect("its body").flying.ship;
        let off = ((ex - b.at[0]).powi(2) + (ez - b.at[2]).powi(2)).sqrt();
        println!("seated, from outside: {off:.1} m off it, {:.1} m over it", f.at.y - b.at[1]);
        assert!((12.0..30.0).contains(&off) && f.at.y > b.at[1], "{off}");
        if let Ok(to) = std::env::var("PERSON_SHOTS") {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            scene.draw(&card.queue, &mut encoder, None, None);
            card.queue.submit([encoder.finish()]);
            std::fs::write(format!("{to}/jumper.rgba"), draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read")).expect("written");
        }
    });
}

/// Up the jumper's ramp into its cockpit: from behind it, the use key on its ramp lowers it; walked up it and along, the use key on the pilot's
/// seat sets him down into it, then he flies it; up from it, he stands aboard. Along its cabin his body's feet are on its floor, not on the land
/// under it (the owner's play-through, 2026-12-21: "floor in slippery, player clipping through"). Seated, the view is from his eyes (the same:
/// "Sitting on pilot seat puts your view way too low"; the picture of it for whoever asks: PERSON_SHOTS).
#[test]
fn he_walks_aboard_and_sits_down() {
    aboard_and_sat(Figure::Man);
}
/// So does she, the view from her own eyes.
#[test]
fn she_walks_aboard_and_sits_down() {
    aboard_and_sat(Figure::Woman);
}
fn aboard_and_sat(who: Figure) {
    let from = From { who, hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [11.0, 12.0, 1.7, 0.0, 0.0], ..From::default() };
    on_3000(from, [320, 180], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        let turned = |f: &mut Flown, scene: &mut draw::scene::Scene, foot: [f64; 2], (yaw, pitch): (f64, f64), does: u8| {
            f.step(&Asked { walks: true, foot, yaw, pitch, does, pace: 0, ..Asked::default() });
            f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
        };
        to_its_ramp(f, scene, &turned);
        // (Up it and along, then the use key now and then on what is ahead and a little down, till he sits.)
        // (Both where he is reckoned, the ship level: it leans with the ground it rests on.)
        let (mut k, mut off, mut cabin, mut upright) = (0, 0.0_f64, 0, 0.0_f64);
        while k < 1200 && !f.boarding.as_ref().is_some_and(|b| b.sitting.is_some()) {
            // (In its cabin, past the ramp's top: the ground his body's feet are put on against where he stands, which is its floor.)
            let z = chart_z(f);
            if let (Some((feet, true)), Some(on), true) = (f.walking.reckoned(), f.walking.person.as_ref().and_then(desk::personed::Personed::footing), z < 4.0 && z > 1.5) {
                off = off.max((on[0] - feet[1]).abs()).max((on[1] - feet[1]).abs());
                upright = upright.max(f.walking.feet().map_or(0.0, |p| (on[0] - p[1]).abs()));
                cabin += 1;
            }
            // (Inside, turned to the pilot's seat, the use key on it.)
            // (Down the middle to beside it, then turned to it.)
            let inside = chart_z(f) < 0.85;
            let aim = if inside {
                let b = f.ship.as_ref().unwrap().flying.ship;
                let spot = sim::craft::Craft::Jumper.seats()[sim::seated::pilot_of(sim::craft::Craft::Jumper)].spot;
                let seat = forms::jumper::told::out_of_ship(&desk::boarding::parked_of(&b), core::array::from_fn(|k| 0.5 * (spot.lo[k] + spot.hi[k])));
                let [x, z] = f.over.under.chart.flat(f.at.up, f.over.radius());
                let (dx, dz) = (seat[0] - x, seat[2] - z);
                ((-dx).atan2(-dz), (f.at.y - seat[1]).atan2(dx.hypot(dz)), dx.hypot(dz))
            } else {
                (0.0, 0.35, 9.0)
            };
            let by = aim.2 < 1.2;
            turned(f, scene, if by { [0.0; 2] } else { [0.0, -1.0] }, (aim.0, aim.1), if by && k % 10 == 0 { sim::beat::USE } else { 0 });
            k += 1;
        }
        let (b, ship) = (f.boarding.as_ref().expect("at its ramp"), f.ship.as_ref().expect("parked").flying.ship);
        println!("sitting down after {k} beats; he went up to {:.2} m over its foot; in its cabin {cabin} beats, his body's feet put on ground {off:.3} m from its floor at most", f.walking.feet().map_or(f64::NAN, |p| p[1] - sim::views::foot_of(&ship)[1]));
        println!("against the world's upright {upright:.3} m");
        assert!(cabin > 30 && off < 0.01, "his feet put on its floor along its cabin, not on the land under it: {off:.3} m from it at most, over {cabin} beats");
        assert!(b.sitting.is_some(), "sat down in its pilot's seat");
        for _ in 0..150 {
            turned(f, scene, [0.0; 2], (0.0, 0.0), 0);
        }
        assert!(f.seated, "its pilot once set down");
        assert_eq!(scene.person.shows(), draw::person::Shows::OwnEyes, "he sees himself sat there");
        assert!(scene.ship_shades_him(), "shaded by the walls he sits within, not another ship's");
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
        turned(f, scene, [0.0; 2], (0.0, 0.0), sim::beat::LEAVE);
        let [x, z] = f.over.under.chart.flat(f.at.up, f.over.radius());
        println!("up from it at {x:.2}, {z:.2}, eyes {:.2} m over its foot", f.at.y - sim::views::foot_of(&ship)[1]);
        assert!(!f.seated && f.walks && (x - 11.0).abs() < 1.5 && (z - 2.0).abs() < 3.0, "standing aboard");
    });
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
    let from = From { hour: Some(3.0), now: Some(1_765_000_000_000.0), place: [11.0, 12.0, 1.7, 0.0, 0.0], ..From::default() };
    on_3000(from, [320, 180], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        let turned = |f: &mut Flown, scene: &mut draw::scene::Scene, foot: [f64; 2], (yaw, pitch): (f64, f64), does: u8| {
            f.step(&Asked { walks: true, foot, yaw, pitch, does, pace: 0, ..Asked::default() });
            f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
        };
        to_its_ramp(f, scene, &turned);
        let outside = f.over.light.open()[0];
        // (Up it and along to the middle of its cabin, then three seconds there looking along it.)
        let mut k = 0;
        while k < 900 && chart_z(f) > 2.5 {
            turned(f, scene, [0.0, -1.0], (0.0, 0.1), 0);
            k += 1;
        }
        for _ in 0..180 {
            turned(f, scene, [0.0; 2], (0.0, 0.1), 0);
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
        println!("in its cabin at night after {k} beats, {:.2} m along: its room {:.2} of the view, {:.1} lux; the eye open {:.1} (outside {outside:.1}); the picture's mean {mean:.3}, {:.1} % white", chart_z(f), room.map_or(0.0, |r| r.share), room.map_or(0.0, |r| r.lux), f.over.light.open()[0], 100.0 * white);
        assert!(white < 0.05 && mean < 0.6, "its cabin seen, not blown white: the picture's mean {mean:.3}, {:.1} % white", 100.0 * white);
        assert!(room.is_some_and(|r| r.share > 0.5 && r.lux > 0.0), "the eye metered by its cabin, its lamps lit");
    });
}
