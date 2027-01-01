#![allow(unsafe_code)]
mod common;
#[path = "common/told.rs"]
mod told;

use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;

use base::jobs::{Need, Pool};
use common::shared::on_3000;
use common::{card, scene, scene_soon};
use desk::flown::{Flown, Hands};
use desk::start::From;
use draw::times::Times;
use packet::Packet;
use sim::beat::Asked;
use told::{ASKED, HELD, ON, none_of_ours};
use world::worlds::{Eye, Worlds};

/// Once loaded, a frame asks for no memory: not where it looks, not where it draws. What wgpu asks for as it is spoken to is counted, and told.
#[test]
fn a_frame_asks_for_no_memory() {
    let pool = Pool::new(8);
    for card in [true, false].into_iter().filter_map(card) {
        // (By Vulkan no code is kept: the kinds of ground others stand in for are left out of it, minutes to make, and no frame of theirs asks otherwise.)
        let mut s = if card.name.contains("Vulkan") { scene_soon(&card, &pool, Default::default()) } else { scene(&card, &pool) };
        let mut times = Times::new(&card.device, &card.queue);
        let mut eye = s.first_eye();
        let mut asked = Vec::new();
        for k in 0..20 {
            draw::eye::go(&mut eye, 1.0, 0.5, 1.0);
            ON.set(k >= 15);
            s.look(&card.queue, &Packet { eye });
            let mut encoder = card.device.create_command_encoder(&Default::default());
            s.draw(&card.queue, &mut encoder, None, times.as_mut());
            card.queue.submit([encoder.finish()]);
            times.as_mut().map(Times::sent);
            ON.set(false);
            card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
            asked.push(ASKED.replace(0));
        }
        println!("{}: wgpu asked {:?} times in the last five frames", card.name, &asked[15..]);
        none_of_ours("a frame of ours");
    }
}

/// Two worlds there, one flown over low: a beat asks for no memory, though squares are wanted, made and let go. How much each world holds is told.
#[test]
fn a_beat_of_worlds_asks_for_no_memory() {
    let pool = Pool::new(4);
    let mut worlds = Worlds::new(4, 64, 4);
    let mut was = HELD.load(Relaxed);
    let ids = [3000, 114].map(|seed| {
        let id = worlds.ask(world::worlds::Which::gate(seed), Need::Ahead, &pool).expect("room for it");
        while !worlds.get(id).is_some_and(|w| w.ready()) {
            worlds.beat(&[], &pool);
            std::thread::sleep(Duration::from_millis(2));
        }
        let now = HELD.load(Relaxed);
        println!("seed {seed}: {:.1} MB", (now - was) as f64 / 1e6);
        was = now;
        id
    });
    let mut gone = 0;
    for k in 0..1500 {
        let a = f64::from(k) * 0.002;
        // (Its rooms first filled, and its first squares let go.)
        ON.set(k > 750);
        worlds.beat(&[(ids[0], Eye { at: [a.cos(), 0.0, a.sin()], high: 300.0, reach: 0.5 })], &pool);
        ON.set(false);
        std::thread::sleep(Duration::from_millis(2));
        gone = worlds.get(ids[0]).expect("there").squares.told().let_go;
    }
    println!("{gone} squares let go; {} asked in all; {:.1} MB more", ASKED.replace(0), (HELD.load(Relaxed) as f64 - was as f64) / 1e6);
    assert!(gone > 100, "{gone} let go");
    none_of_ours("a beat of worlds");
}

/// Beats of play, one standing still, till the ships here (parked by the first of them) were drawn at each of their levels.
fn ships_had(card: &desk::card::Card, pool: &Pool, f: &mut Flown, s: &mut draw::scene::Scene) {
    let began = std::time::Instant::now();
    let mut beats = 0;
    while !f.ships_had() || beats < 5 {
        assert!(began.elapsed().as_secs() < 90, "its ships' levels do not come");
        beats += 1;
        f.go(&Hands { go: [0.0; 3], fast: 1.0 }, 0.0, 1.0 / 60.0);
        f.frame(card, pool, s, 1.0 / 60.0).expect("a frame");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// A whole world flown over, low and fast, then higher: a beat of it, all it is told and drawn by, asks for no memory once it has had what it needs.
#[test]
fn a_beat_of_a_whole_world_asks_for_no_memory() {
    on_3000(From { hour: Some(10.0), now: Some(1.797e12), ..From::default() }, [640, 360], |card, pool, f, s| {
        f.settled(card, pool, s).expect("settled");
        // (Its ship had at each of its levels first: one comes as the eye goes off from it, in whichever frame the jobs are done with it.)
        ships_had(card, pool, f, s);
        for k in 0..600 {
            ON.set(k > 200 && k % 13 == 0);
            f.go(&Hands { go: [0.3, if k < 400 { 0.0 } else { 1.0 }, 1.0], fast: 1.0 }, 2.0, 1.0 / 60.0);
            let mut encoder = card.device.create_command_encoder(&Default::default());
            let there = f.beat(card, pool, s, &mut encoder, 1.0 / 60.0).expect("a beat");
            if there {
                s.draw(&card.queue, &mut encoder, None, None);
            }
            card.queue.submit([encoder.finish()]);
            s.sent(&mut f.over.back);
            ON.set(false);
            card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
            std::thread::sleep(Duration::from_millis(2));
        }
        println!("{:.1} km up at its end; asked {} times, wgpu's included", f.high() / 1000.0, ASKED.replace(0));
        none_of_ours("a beat of ours");
    });
}

/// On foot by the parked jumper, its ramp lowered, up it and aboard; sat down on a bench of its cabin and seated a while (its power asked for in
/// vain: it is flown from the cockpit's front seats only); up again, and back out down its ramp. All of it twice, the second time told: a beat of
/// it asks for no memory once it has had what it needs (sixteen beats a frame drawn, the beats alone told: the frames are `a_beat_of_a_whole_world_asks_for_no_memory`'s), the
/// person's body with it (`sim::person`: refilled each beat, made anew where he stands up in the body he had).
#[test]
fn a_beat_at_the_jumper_asks_for_no_memory() {
    on_3000(From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [11.0, 12.0, 1.7, 0.0, 0.0], ..From::default() }, [640, 360], |card, pool, f, s| {
        f.settled(card, pool, s).expect("settled");
        let beat = |f: &mut Flown, s: &mut draw::scene::Scene, a: &Asked, told: bool| {
            ON.set(told);
            for _ in 0..16 {
                f.step(a);
            }
            ON.set(false);
            let mut encoder = card.device.create_command_encoder(&Default::default());
            if f.beat(card, pool, s, &mut encoder, 16.0 / 60.0).expect("a beat") {
                s.draw(&card.queue, &mut encoder, None, None);
            }
            card.queue.submit([encoder.finish()]);
            s.sent(&mut f.over.back);
            ON.set(false);
            card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
        };
        let on_foot = Asked { walks: true, pace: 1, ..Asked::default() };
        // (Its ramp lowered, as the use key on it does: `person.rs`.)
        beat(f, s, &on_foot, false);
        let b = f.ship.as_ref().expect("parked by the gate").flying.ship;
        f.boarding.as_mut().expect("parked by the gate").ramp(&b);
        for _ in 0..20 {
            beat(f, s, &on_foot, false);
        }
        let chart_z = |f: &Flown| f.over.under.chart.flat(f.at.up, f.over.radius())[1];
        for told in [false, true] {
            let mut k = 0;
            while k < 80 && chart_z(f) > 0.85 {
                beat(f, s, &Asked { foot: [0.0, -1.0], ..on_foot }, told);
                k += 1;
            }
            let ship = f.ship.as_ref().expect("parked").flying.ship;
            let up = f.walking.feet().map_or(f64::NAN, |p| p[1] - sim::views::foot_of(&ship)[1]);
            println!("aboard after {k} frames, {up:.2} m over its foot; asked {} times", ASKED.replace(0));
            assert!(k < 80 && up > 0.3, "walked aboard");
            // (Set down on the port bench's middle place, as the use key on it does.)
            let place = 5;
            let seat = sim::seated::seat_of(&ship.craft.seats()[place], &desk::boarding::parked_of(&ship), sim::ship::STANDS, 1.0, [0.0; 2]);
            let from = f.walking.stood_at().expect("standing");
            f.boarding.as_mut().expect("aboard").sitting = Some(desk::boarding::Sitting { t: 0.0, from, seat, place, eye: None, heads: None });
            for k in 0..15 {
                beat(f, s, &Asked { does: if k == 8 { sim::beat::ENGINE } else { 0 }, ..on_foot }, told);
            }
            println!("seated; asked {} times", ASKED.replace(0));
            assert!(f.seated && !f.pilots() && !f.ship.as_ref().expect("parked").flying.ship.on, "seated on its bench, not its pilot");
            beat(f, s, &Asked { does: sim::beat::LEAVE, ..on_foot }, told);
            assert!(!f.seated && f.walks, "up again");
            let mut k = 0;
            while k < 80 && chart_z(f) < 12.0 {
                beat(f, s, &Asked { foot: if k < 3 { [0.0; 2] } else { [0.0, 1.0] }, ..on_foot }, told);
                k += 1;
            }
            println!("out again after {k} frames; asked {} times", ASKED.replace(0));
            assert!(k < 80, "walked out");
        }
        none_of_ours("a beat at the jumper");
    });
}

/// Sat at the jumper's controls, powered, hovering, then flown in flight mode over a whole world: a frame of it, its HUD laid and drawn on the glass
/// (hovering, its relief under it read and laid; in flight its horizon, and its track on the land, the land's heights read there: flown low toward hills,
/// its lines are hidden, but read; then seen from outside, what stands round it looked at), asks for no memory once it has had what it needs (the HUD's letters and its reader of the land made with its first).
#[test]
fn a_frame_at_the_jumper_s_controls_asks_for_no_memory() {
    on_3000(From { hour: Some(10.0), now: Some(1.797e12), ..From::default() }, [640, 360], |card, pool, f, s| {
        // (What is still waited for comes in the frames before those told.)
        if let Err(e) = f.settled(card, pool, s) {
            println!("{e}");
        }
        let sat = Asked { walks: true, ..Asked::default() };
        f.step(&sat);
        f.frame(card, pool, s, 1.0 / 60.0).expect("a frame");
        ships_had(card, pool, f, s);
        f.sit();
        f.step(&Asked { does: sim::beat::ENGINE, ..sat });
        let framed = |f: &mut Flown, s: &mut draw::scene::Scene, on: bool| {
            ON.set(on);
            let mut encoder = card.device.create_command_encoder(&Default::default());
            if f.beat(card, pool, s, &mut encoder, 1.0 / 60.0).expect("a beat") {
                s.draw(&card.queue, &mut encoder, None, None);
            }
            card.queue.submit([encoder.finish()]);
            s.sent(&mut f.over.back);
            ON.set(false);
            card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
        };
        // (Lifted, hovering: its relief read, the frames after told.)
        for _ in 0..400 {
            f.step(&Asked { fly: [0.0, 0.0, 0.6, 0.0, 0.0, 0.0], ..sat });
        }
        // (Two of its displays out all the while: what is under it, the jumper; in flight, where to go in the jumper's place: one side puts the other away.)
        use desk::controls::Act;
        let mut relief = 0;
        for k in 0..200 {
            f.step(&sat);
            if k == 40 || k == 60 {
                f.hud_act(Act::One(if k == 40 { 2 } else { 1 }));
            }
            framed(f, s, k > 120 && k % 7 == 0);
            if k > 120 {
                relief = relief.max(f.hud_relief());
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        println!("hovering, its relief read at {relief} points; asked {} times, wgpu's included", ASKED.replace(0));
        assert!(relief > 200, "its relief under it, read, in the frames told");
        for k in 0..900 {
            f.step(&Asked { fly: [0.0, 0.0, 1.0, 0.0, 0.0, 0.0], does: if k == 800 { sim::beat::MODE } else { 0 }, throttle: 0.5, ..sat });
        }
        let (mut laid, mut out) = (0, [0.0; 3]);
        for k in 0..420 {
            // (From outside from the 300th on; its first frames there not told.)
            for j in 0..2 {
                f.step(&Asked { throttle: 0.5, does: if (k, j) == (300, 0) { sim::beat::VIEW } else { 0 }, ..sat });
            }
            // (The list called for the frames told, gone through; what is under it put away, a place picked, the list gone by itself: a run of this test keeps none.)
            match k {
                100 => f.hud_act(Act::One(0)),
                160..=230 if k % 5 == 0 => f.hud_act(if k % 10 == 0 { Act::Down } else { Act::Right }),
                240 => {
                    out = f.hud_out();
                    f.hud_act(Act::One(2));
                }
                250 => f.hud_act(Act::Do),
                _ => {}
            }
            framed(f, s, k > 150 && !(300..360).contains(&k) && k % 7 == 0);
            laid = laid.max(f.hud_marks());
            std::thread::sleep(Duration::from_millis(2));
        }
        let b = f.ship.as_ref().expect("its jumper").flying.ship;
        println!("{:.0} m up, {} marks laid at the most; asked {} times, wgpu's included", b.at[1], laid, ASKED.replace(0));
        assert!(b.on && b.flies && laid > 100, "flown, its HUD laid: on {}, flies {}, {laid} marks", b.on, b.flies);
        assert!(out[0] > 0.9 && out[1] < 0.1 && out[2] > 0.9, "two displays out in the frames told, the jumper's put away: {out:?}");
        // (The ship's display called, its settings, then its systems: their map drawn, its lights gone through and set, its door opened, in the frames told.)
        for k in 0..300 {
            f.step(&Asked { throttle: 0.5, ..sat });
            match k {
                0 => f.hud_act(Act::One(1)),
                30 | 35 => f.hud_act(Act::Tab(1)),
                60..=90 if k % 10 == 0 => f.hud_act([Act::Down, Act::Right][k / 10 % 2]),
                100 => f.hud_act(Act::Tab(-1)),
                160..=260 if k % 10 == 0 => f.hud_act([Act::Down, Act::Left, Act::Down, Act::Do][k / 10 % 4]),
                _ => {}
            }
            framed(f, s, (k > 150 || (50..100).contains(&k)) && k % 7 == 0);
            std::thread::sleep(Duration::from_millis(2));
        }
        println!("its own screen {:?}; asked {} times, wgpu's included", f.hud_deck(), ASKED.replace(0));
        assert!(f.hud_deck().0 > 0.99 && f.hud_deck().1, "its own screen open, its map drawn: {:?}", f.hud_deck());
        none_of_ours("a frame at the jumper's controls");
    });
}
