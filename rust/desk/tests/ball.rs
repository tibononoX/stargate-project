//! A world seen from another, as its ball in the sky and as its own scene drawn beside: the two lit alike, by whichever side its sun lights it.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use sim::beat::Asked;
use sim::space::Which as Key;
use world::worlds::Which;

const SIZE: [u32; 2] = [1280, 720];

fn long(v: [f64; 3]) -> f64 {
    v.iter().map(|c| c * c).sum::<f64>().sqrt()
}
fn unit(v: [f64; 3]) -> [f64; 3] {
    v.map(|c| c / long(v))
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// The eye put at a place (m, from its world's middle, in its land's frame) looking along a way.
fn look_from(f: &mut Flown, p: [f64; 3], ahead: [f64; 3]) {
    let up = unit(p);
    let frame = f.over.under.chart.frame(up);
    let local = |v: [f64; 3]| [0, 1, 2].map(|k| (0..3).map(|i| v[i] * frame[k][i]).sum::<f64>());
    let [yaw, pitch, roll] = sim::views::eye_turn(local(unit(ahead)), local(unit(cross(ahead, up))));
    (f.at.up, f.at.y, f.at.yaw, f.at.pitch, f.at.roll) = (up, long(p) - f.over.radius(), yaw, pitch, roll);
}
/// How light a picture's pixel is, of 255.
fn light(p: &[u8]) -> f64 {
    0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2])
}

/// (Ticket 24: seed 107's planet, with air, as a thin crescent from its smallest moon: its ball's crescent was wider, an orange band inside it.)
#[test]
fn a_planet_s_ball_is_lit_as_its_own_scene() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let home = Which::named(3000, &std::env::var("HOME_MOON").unwrap_or("planet-3000-3-moon-3".into())).expect("its moon");
    let (mut f, mut scene) = Flown::new(&card, &pool, home, &From { now: Some(27.15e6), ..From::default() }, (SIZE, common::PLAIN), trust).expect("a world");
    f.bare = true;
    f.settled(&card, &pool, &mut scene).expect("settled");
    f.step(&Asked { walks: true, ..Asked::default() });
    f.stays_by_its_world();
    let mut sky = desk::skyward::Skyward::default();
    // (So many beats from so far, in its radii, its sun so far aside of the eye from it, degrees: how many had its land laid in, and the last one's picture.)
    let mut seen = |f: &mut Flown, beats: usize, radii: f64, phase: f64| {
        let mut laid = 0;
        for _ in 0..beats {
            f.step(&Asked::default());
            let bodies = f.ship.as_ref().unwrap().bodies();
            let airy = |id: u32| f.over.light.hour.planets.iter().any(|p| p.reach > 1.0 && p.body == Some(id as usize));
            let m = *bodies.iter().filter(|o| o.id.is_some_and(airy)).min_by(|a, b| long(a.at).total_cmp(&long(b.at))).expect("one with air");
            let sun = bodies.iter().find(|o| o.key == Key::Sun).expect("its sun").at;
            let to = unit([0, 1, 2].map(|i| sun[i] - m.at[i]));
            let aside = unit(cross(to, [0.0, 1.0, 0.0]));
            let (s, c) = phase.to_radians().sin_cos();
            let out = [0, 1, 2].map(|i| c * to[i] + s * aside[i]);
            look_from(f, [0, 1, 2].map(|i| m.at[i] + out[i] * m.radius * radii), out.map(|c| -c));
            let mut encoder = card.device.create_command_encoder(&Default::default());
            sky.tell(f);
            let there = f.beat(&card, &pool, &mut scene, &mut encoder, 8.0 / 120.0).expect("a beat");
            sky.beat((&card.device, &card.queue, &mut encoder), &pool, &mut scene, f, SIZE[0]).expect("the grounds");
            if there {
                scene.draw(&card.queue, &mut encoder, None, None);
            }
            card.queue.submit([encoder.finish()]);
            f.sent(&mut scene);
            card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
            laid += usize::from(f.laid_beside().next().is_some());
        }
        (laid, draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read"))
    };
    // (Its programs are made meanwhile, another kind of world's than its moon's: some minutes the first time after a shader has changed, seconds from then on. By a count of
    // beats, 200 times 32, it gave up on them: ticket 196.)
    let since = std::time::Instant::now();
    while seen(&mut f, 32, 2.4, 30.0).0 < 32 {
        assert!(since.elapsed().as_secs() < 420, "the land of the planet before one was never laid beside its moon's");
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    println!("its land laid beside after {:.0} s", since.elapsed().as_secs_f64());
    // (Its ground baked once by the program that bakes, itself still being made at first: long looked at as a ball.)
    f.others.balls_only = true;
    let since = std::time::Instant::now();
    while !f.over.light.hour.planets.iter().any(|p| p.near.is_some()) && since.elapsed().as_secs() < 60 {
        seen(&mut f, 4, 2.4, 60.0);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    println!("its ground there after {:.1} s", since.elapsed().as_secs_f64());
    assert!(f.over.light.hour.planets.iter().any(|p| p.near.is_some()), "the ground of the planet before one never came");
    // (So far apart at the most, of 255, over what is lit: 47.5, 40.5, 14.6 and 4.0 as a pale ball in haze and clouds, 21.6, 29.9, 7.3 and 1.8 since.)
    // (At 155 its sun stands at its edge. 2.7 while that sun's halo lay over its dark side too, whose pixels, hardly apart, were counted; behind it since 2026-12-31, 3.5 over a third
    // fewer of them: apart by less on the whole, 133 thousand for 151.)
    for (phase, most) in [(30.0, 26.0), (90.0, 34.0), (130.0, 10.0), (155.0, 4.0)] {
        f.others.balls_only = false;
        let (laid, own) = seen(&mut f, 60, 2.4, phase);
        f.others.balls_only = true;
        // (Its ground baked meanwhile: made beside, however long that takes.)
        for _ in 0..100 {
            seen(&mut f, 4, 2.4, phase);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let (none, ball) = seen(&mut f, 60, 2.4, phase);
        assert!(laid == 60 && none < 3, "{phase}: laid in {laid} beats, then {none}");
        for (name, picture) in [("own", &own), ("ball", &ball)] {
            let _ = std::fs::write(format!("../out/ball-{phase}-{name}.rgba"), picture);
        }
        let all = |p: &[u8]| p.chunks(4).map(light).sum::<f64>() / (p.len() / 4) as f64;
        let apart: Vec<f64> = own.chunks(4).zip(ball.chunks(4)).filter(|(a, b)| light(a).max(light(b)) > 12.0).map(|(a, b)| (light(a) - light(b)).abs()).collect();
        let mean = apart.iter().sum::<f64>() / apart.len().max(1) as f64;
        println!("{phase} degrees: {} pixels lit, {:.1} of 255 apart on the mean; all their light {:.2} its own scene's, {:.2} its ball's", apart.len(), mean, all(&own), all(&ball));
        assert!(mean < most, "{phase}: {mean:.1} of 255 apart");
        // (Across its middle, from its dark side to its lit one, every sixteenth pixel.)
        let row = |p: &[u8]| (0..40).map(|k| { let c = 4 * ((SIZE[1] / 2) as usize * SIZE[0] as usize + 32 * k + 16); format!("{},{},{}", p[c], p[c + 1], p[c + 2]) }).collect::<Vec<_>>().join(" ");
        println!("  own  {}\n  ball {}", row(&own), row(&ball));
    }
}
