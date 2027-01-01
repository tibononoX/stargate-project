//! The jumper's HUD in the program (rust/docs/systems/the-jumpers-hud.md): sat in, powered, it shows on the glass in each of its modes; its engine off,
//! it says so; none away from its seat. Each mode's picture written for the eye (`out/hud-*.rgba`, its rows from the top, four bytes a pixel, 1584 by 861 as the second round's).
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::card::Card;
use desk::controls::Act;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use draw::scene::Scene;
use sim::beat::{Asked, ENGINE, LEAVE, MODE};
use world::worlds::Which;

const SIZE: [u32; 2] = [1584, 861];

/// A few frames drawn as the window would, the last read and written there; the longest the HUD took to lay in them and the middle one, told; the
/// hologram's pass on the card and its own (the grains of a cruise in it), where they are drawn and the card tells the time.
fn pictured(card: &Card, pool: &Pool, (f, s): (&mut Flown, &mut Scene), name: &str) -> usize {
    let mut took = [std::time::Duration::ZERO; 12];
    let mut times = draw::times::Times::new(&card.device, &card.queue);
    let mut passes = [("hologram", Vec::new()), ("hud", Vec::new())];
    // (From high up some of its land may still be waited for: drawn as it is.)
    if let Err(e) = f.settled(card, pool, s) {
        println!("{name}: {e}");
    }
    for t in &mut took {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        if f.beat(card, pool, s, &mut encoder, 1.0 / 60.0).expect("a beat") {
            s.draw(&card.queue, &mut encoder, None, times.as_mut());
        }
        card.queue.submit([encoder.finish()]);
        s.sent(&mut f.over.back);
        card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
        *t = f.hud_took();
        if let Some(times) = times.as_mut() {
            let read = times.read;
            times.sent();
            for (pass, took) in &mut passes {
                took.extend(times.last.iter().filter(|(n, _)| times.read > read && n == pass).map(|t| t.1));
            }
        }
    }
    for (pass, mut took) in passes {
        took.sort_by(f64::total_cmp);
        if let Some(ms) = took.get(took.len() / 2) {
            println!("{name}: its pass \"{pass}\" {ms:.3} ms on the card in the middle of {} frames", took.len());
        }
    }
    let each = took.map(|t| t.as_micros());
    took.sort();
    println!("{name}: the HUD laid in {:?} at the longest of its frames, {:?} in the middle; each, µs: {each:?}", took[11], took[6]);
    if let Some((trees, flat)) = f.hud_picture() {
        println!("{name}: its hologram's picture: {trees} trees by their pictures, {flat} corners of flat faces");
    }
    let picture = draw::pictures::read(&card.device, &card.queue, s.picture()).expect("read");
    // (Its rows from the top, as shown.)
    let row = SIZE[0] as usize * 4;
    let shown: Vec<u8> = picture.chunks_exact(row).rev().flatten().copied().collect();
    std::fs::create_dir_all("../out").ok();
    std::fs::write(format!("../out/hud-{name}.rgba"), &shown).expect("written");
    // (Whatever is out, no words of the HUD's run over others.)
    let crossed = f.hud_crossed(0.3);
    assert!(crossed.is_empty(), "{name}: {crossed:?}");
    f.hud_marks()
}

/// Lifted and hovering by the gate, then higher and down again: its relief read at each (`out/hud-hover.rgba`, `-hover-high`). How many marks it laid
/// low, and how long it took.
fn hovering(card: &Card, pool: &Pool, (f, s): (&mut Flown, &mut Scene), sat: &Asked) -> (usize, std::time::Duration) {
    let sat = *sat;
    for _ in 0..400 {
        f.step(&Asked { fly: [0.0, 0.0, 0.6, 0.0, 0.0, 0.0], ..sat });
    }
    let hover = pictured(card, pool, (f, s), "hover");
    let (hovered, relief, (kept, landing)) = (f.hud_took(), f.hud_relief(), f.hud_landing());
    let b = f.ship.as_ref().unwrap().flying.ship;
    println!("hovering {:.1} m up, its relief read at {relief} points, {kept} standing on it; landing {landing:?}", f.ship.as_ref().unwrap().high.unwrap_or(f64::NAN));
    assert!(!b.flies && relief > 200, "in hover, its relief read: {relief} points");
    assert!(landing.is_some(), "whether it may set down is known");
    println!("its world's places for the HUD: {}", f.hud_places());
    assert!(f.hud_places() > 0, "world 3000's places found");
    // (Higher, still hovering: the plate wider, more of the land on it.)
    let mut k = 0;
    while k < 3000 && f.ship.as_ref().unwrap().high.is_none_or(|h| h < 30.0) {
        f.step(&Asked { fly: [0.0, 0.0, 1.0, 0.0, 0.0, 0.0], ..sat });
        k += 1;
    }
    for _ in 0..120 {
        f.step(&sat);
    }
    pictured(card, pool, (f, s), "hover-high");
    let (kept, landing) = f.hud_landing();
    println!(
        "hovering {:.1} m up after {k} beats, its relief read at {} points, {kept} standing on it, landing {landing:?}; the HUD laid in {:?}",
        f.ship.as_ref().unwrap().high.unwrap_or(f64::NAN),
        f.hud_relief(),
        f.hud_took()
    );
    assert!(kept > 0, "what stands round shown from high");
    // (Down again where it was, for the flight as before.)
    let mut k = 0;
    while k < 3000 && f.ship.as_ref().unwrap().high.is_some_and(|h| h > 3.0) {
        f.step(&Asked { fly: [0.0, 0.0, -1.0, 0.0, 0.0, 0.0], ..sat });
        k += 1;
    }
    for _ in 0..120 {
        f.step(&sat);
    }
    (hover, hovered)
}

/// The displays' own keys at the controls: where to go out of the pillar, its rows (`out/hud-flight-go.rgba`), a row picked, which puts it away; the ship's display, which puts
/// it away (`-ship`); put away by the one key, and back.
fn called(card: &Card, pool: &Pool, (f, s): (&mut Flown, &mut Scene)) {
    let out = |f: &Flown| f.hud_out().map(|v| v > 0.99);
    f.hud_act(Act::One(0));
    f.hud_hurry(1.0);
    pictured(card, pool, (f, s), "flight-go");
    let (rows, first, _) = f.hud_list();
    println!("in flight, where to go: {rows} rows, {first:?} in hand; laid in {:?}", f.hud_took());
    assert!(rows > 8 && first == Some("Stargate") && out(f) == [true, false, false], "the list, the gate first");
    f.hud_act(Act::Down);
    f.hud_act(Act::One(1));
    f.hud_hurry(1.0);
    pictured(card, pool, (f, s), "flight-ship");
    println!("the ship's display out: {:?}, laid in {:?}; {} m up, told: {}", f.hud_out(), f.hud_took(), f.ship.as_ref().unwrap().high.unwrap_or(f64::NAN), f.hud_said());
    assert_eq!(out(f), [false, true, false], "one side puts the other away");
    for there in [[false; 3], [false, true, false]] {
        // (Tapped: let go before the ring comes.)
        f.hud_act(Act::Key(true));
        f.hud_act(Act::Key(false));
        f.hud_hurry(1.0);
        pictured(card, pool, (f, s), "flight-ship");
        assert_eq!(out(f), there, "its key tapped");
    }
    f.hud_act(Act::One(0));
    f.hud_hurry(1.0);
    pictured(card, pool, (f, s), "flight-go");
    f.hud_act(Act::Do);
    f.hud_hurry(1.0);
    pictured(card, pool, (f, s), "flight");
    assert_eq!(out(f), [false; 3], "a place picked, the list gone by itself");
}

/// The ship's own screen, the second page of its display (`out/hud-flight-deck.rgba`): its list, its map drawn of its model; its cockpit put out and lit again, its door opened, its engine
/// asked for twice; out of a list and then to the first page by the back key; its settings, the third (`-set`).
fn own_screen(card: &Card, pool: &Pool, (f, s): (&mut Flown, &mut Scene)) {
    use desk::displays::deck::Row;
    f.hud_act(Act::One(1));
    // (Out first: as it comes it is at its first page.)
    f.hud_hurry(1.0);
    pictured(card, pool, (f, s), "flight-ship");
    f.hud_act(Act::Tab(1));
    for _ in 0..2 {
        f.hud_hurry(1.0);
        pictured(card, pool, (f, s), "flight-deck");
    }
    println!("its own screen: {:?}, laid in {:?}", f.hud_deck(), f.hud_took());
    let (out, drawn, row) = f.hud_deck();
    assert!(out > 0.99 && drawn && row == Row::Lights, "opened, its map drawn: {out} {drawn} {row:?}");
    let set = |f: &Flown| f.ship.as_ref().unwrap().switches.set;
    let mut does = |f: &mut Flown, acts: &[Act]| {
        acts.iter().for_each(|a| f.hud_act(*a));
        f.hud_hurry(0.2);
        pictured(card, pool, (f, s), "flight-deck-set");
    };
    does(f, &[Act::Down, Act::Down, Act::Do]);
    assert!(f.hud_deck().2 == Row::Group(0) && set(f).levels[0] == 0.0, "its cockpit put out: {:?}", set(f));
    does(f, &[Act::Do]);
    does(f, &[Act::Left]);
    assert!((set(f).levels[0] - 0.9).abs() < 1e-9 && f.hud_deck().1, "lit again, then a tenth less: {:?}", set(f));
    does(f, &[Act::Back]);
    assert_eq!(f.hud_deck().2, Row::Lights, "back to the list's own row");
    does(f, &[Act::Up, Act::Up, Act::Do]);
    assert!(f.hud_deck().2 == Row::Engine && f.ship.as_ref().unwrap().flying.ship.on, "off the ground, its engine is asked for twice");
    does(f, &[Act::Down, Act::Down, Act::Right, Act::Back]);
    does(f, &[Act::Tab(1), Act::Tab(1)]);
    assert!(f.hud_deck().0 < 0.99 && f.hud_out()[1] > 0.99, "its settings: {:?}", f.hud_deck());
    does(f, &[Act::Back, Act::Back]);
    f.hud_hurry(2.0);
    pictured(card, pool, (f, s), "flight");
    assert!(f.hud_deck().0 == 0.0 && !f.hud_deck().1 && f.hud_out() == [0.0; 3], "put away: {:?} {:?}", f.hud_deck(), f.hud_out());
}

/// Seen from outside in flight (`out/hud-outside.rgba`, `-outside-go` with the places to go to): the window's HUD, no words of it over others; none by its
/// key, and back by it; then from one's eyes again, the windshield's.
fn outside(card: &Card, pool: &Pool, (f, s): (&mut Flown, &mut Scene), sat: &Asked) {
    let goes = |f: &mut Flown, does: u8| {
        // (The middle one of them: the longest are the land's jobs taking the processor.)
        let mut took = [std::time::Duration::ZERO; 360];
        for (k, took) in took.iter_mut().enumerate() {
            let nose = sim::views::ways_in(f.ship.as_ref().unwrap().flying.ship.q)[2][1];
            let from = std::time::Instant::now();
            f.step(&Asked { fly: [0.0, 0.0, 0.0, 0.0, (-4.0 * nose).clamp(-1.0, 1.0), 0.0], does: if k == 0 { does } else { 0 }, throttle: 0.5, ..*sat });
            *took = from.elapsed();
        }
        took.sort_unstable();
        took[180]
    };
    let a_beat = goes(f, sim::beat::VIEW);
    let laid = pictured(card, pool, (f, s), "outside");
    println!("from outside: {laid} marks, laid in {:?}", f.hud_took());
    assert!(laid > 60, "from outside, its HUD: {laid} marks");
    f.hud_act(Act::One(0));
    f.hud_hurry(1.0);
    pictured(card, pool, (f, s), "outside-go");
    assert!(f.hud_list().0 > 8, "the places to go to, from outside");
    f.hud_act(Act::One(0));
    f.hud_hurry(1.0);
    pictured(card, pool, (f, s), "outside");
    for on in [false, true] {
        f.hud_act(Act::Outside);
        assert_eq!(pictured(card, pool, (f, s), "outside-off") > 60, on, "by its key");
    }
    println!("a beat from outside {a_beat:?}, from its seat {:?}", goes(f, sim::beat::VIEW));
    assert!(!f.outside_wheel(0.0), "from one's eyes again");
}

/// Out of flight mode in space it is in orbit mode, its orbit shown over the sill; and back.
fn orbited(card: &Card, pool: &Pool, (f, s): (&mut Flown, &mut Scene), sat: &Asked) {
    f.step(&Asked { does: MODE, ..*sat });
    for _ in 0..360 {
        f.step(sat);
    }
    let p = &f.ship.as_ref().unwrap().flying;
    assert!(p.orbits && !p.ship.flies && p.ship.pods.at < 0.1, "in orbit mode, its pods in");
    let laid = pictured(card, pool, (f, s), "orbit");
    println!("in orbit mode {laid} marks, laid in {:?}", f.hud_took());
    assert!(laid > 150, "its orbit laid: {laid}");
    f.step(&Asked { does: MODE, ..*sat });
    assert!(f.ship.as_ref().unwrap().flying.ship.flies);
}
/// In space: leaving for good, then slowed onto a path that falls back, warned of. How many marks it laid.
fn fallen(card: &Card, pool: &Pool, (f, s): (&mut Flown, &mut Scene), sat: &Asked) -> usize {
    // (Up at full throttle it leaves for good, its drive helping it since low in the air: no ground met, none warned of.)
    pictured(card, pool, (f, s), "space-away");
    let (meets, apses) = f.hud_path().expect("its path in space");
    println!("in space, its drive at {:.0} m/s: its path meets the ground in {meets:?} s, its highest and lowest {apses:?} m", f.ship.as_ref().unwrap().flying.drive);
    assert!(meets.is_none() && apses[0].is_infinite(), "leaving for good, no ground is met");
    // (Its throttle closed, its drive lets go of it: too slow to stay up.)
    let mut slowed = 0;
    while slowed < 6000 && f.ship.as_ref().unwrap().flying.drive > 1000.0 {
        f.step(sat);
        slowed += 1;
    }
    assert!(f.ship.as_ref().unwrap().flying.space.is_some(), "still in space, slowed for {slowed} beats");
    let space = pictured(card, pool, (f, s), "space");
    // (On a path that falls back: where it meets the ground known, ahead of it, while it is still high.)
    let (meets, apses) = f.hud_path().expect("its path in space");
    let high = f.ship.as_ref().unwrap().flying.ship.at[1];
    println!("in space at {high:.0} m: its path meets the ground in {meets:?} s, its highest and lowest {apses:?} m");
    assert!(meets.is_some_and(|t| t > 0.0) && apses[1] < 0.0 && high > 0.0, "a path into the ground marked before it gets there");
    space
}

/// Sat in its pilot's seat: powered and lifted, in hover; in flight mode, climbing ahead, then level, fast, slow and turning gently (its horizon
/// laid: `out/hud-flight.rgba`, `-slow`, `-turn`); nose up into space: the HUD is laid in each, more than its rail alone; its engine off, there still; up from the seat, none.
/// How long the HUD takes to lay in flight is told.
#[test]
fn it_shows_from_the_pilot_s_seat_in_each_mode() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut s) = Flown::new(&card, &pool, Which::gate(3000), &from, (SIZE, common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut s).expect("settled");
    let sat = Asked { walks: true, ..Asked::default() };
    f.step(&sat);
    f.sit();
    f.step(&Asked { does: ENGINE, ..sat });
    let (hover, hovered) = hovering(&card, &pool, (&mut f, &mut s), &sat);
    for k in 0..600 {
        f.step(&Asked { fly: [0.0, 0.0, 1.0, 0.0, 0.0, 0.0], does: if k == 300 { MODE } else { 0 }, throttle: 0.5, ..sat });
    }
    // (Its nose held up a while, then level: a hand on its stick; high enough that no hill ahead is warned of, whose display its key would bring first.)
    for k in 0..2400 {
        let nose = sim::views::ways_in(f.ship.as_ref().unwrap().flying.ship.q)[2];
        let held = if k < 2000 { 0.2 } else { 0.0 };
        f.step(&Asked { fly: [0.0, 0.0, 0.0, 0.0, (-4.0 * (nose[1] - held)).clamp(-1.0, 1.0), 0.0], throttle: 0.5, ..sat });
    }
    let b = f.ship.as_ref().unwrap().flying.ship;
    assert!(b.flies, "in flight mode");
    let flight = pictured(&card, &pool, (&mut f, &mut s), "flight");
    let fast = f.hud_took();
    called(&card, &pool, (&mut f, &mut s));
    own_screen(&card, &pool, (&mut f, &mut s));
    let level = |f: &Flown| (-4.0 * sim::views::ways_in(f.ship.as_ref().unwrap().flying.ship.q)[2][1]).clamp(-1.0, 1.0);
    for _ in 0..1800 {
        let pitch = level(&f);
        f.step(&Asked { fly: [0.0, 0.0, 0.0, 0.0, pitch, 0.0], throttle: 0.02, ..sat });
    }
    let slow_speed = f.ship.as_ref().unwrap().flying.ship.v;
    pictured(&card, &pool, (&mut f, &mut s), "slow");
    let slow = f.hud_took();
    // (A gentle turn to its right, banked; then its wings levelled and on ahead.)
    for k in 0..240 {
        let pitch = level(&f);
        f.step(&Asked { fly: [0.0, 0.0, 0.0, 0.012, pitch, if k < 40 { -0.5 } else { 0.0 }], throttle: 0.5, ..sat });
    }
    let rate = sim::ship::out_of(&sim::ship::matrix_of(f.ship.as_ref().unwrap().flying.ship.q), f.ship.as_ref().unwrap().flying.ship.w)[1].to_degrees();
    let turn = pictured(&card, &pool, (&mut f, &mut s), "turn");
    let turning = f.hud_took();
    for k in 0..900 {
        let (pitch, b) = (level(&f), f.ship.as_ref().unwrap().flying.ship);
        let wing = sim::views::ways_in(b.q)[0][1];
        f.step(&Asked { fly: [0.0, 0.0, 0.0, 0.0, pitch, if k < 600 { (-4.0 * wing).clamp(-1.0, 1.0) } else { 0.0 }], throttle: 0.5, ..sat });
    }
    outside(&card, &pool, (&mut f, &mut s), &sat);
    println!(
        "the HUD laid in {hovered:?} hovering; in flight, fast {fast:?}, at {:.1} m/s {slow:?}, turning {rate:.2}°/s {turning:?}; {turn} marks laid turning",
        slow_speed[0].hypot(slow_speed[2])
    );
    // (Up into space: its nose held some 37° up, its wings level, whatever it was doing.)
    let mut k = 0;
    while k < 30_000 && f.ship.as_ref().unwrap().flying.space.is_none() {
        let ways = sim::views::ways_in(f.ship.as_ref().unwrap().flying.ship.q);
        let (pitch, roll) = ((-4.0 * (ways[2][1] - 0.6)).clamp(-1.0, 1.0), (-4.0 * ways[0][1]).clamp(-1.0, 1.0));
        f.step(&Asked { fly: [0.0, 0.0, 0.0, 0.0, pitch, roll], throttle: 1.0, ..sat });
        k += 1;
    }
    for _ in 0..240 {
        f.step(&Asked { fly: [0.0, 0.0, 0.0, 0.0, -0.6, 0.0], throttle: 0.2, ..sat });
    }
    assert!(f.ship.as_ref().unwrap().flying.space.is_some(), "in space mode after {k} beats");
    let space = fallen(&card, &pool, (&mut f, &mut s), &sat);
    // (Its path coming down is warned of; no display comes out by itself: its key brings it. The list has the sky's bodies.)
    assert_eq!(f.hud_out(), [0.0; 3], "none by itself");
    f.hud_act(Act::One(0));
    f.hud_hurry(1.0);
    pictured(&card, &pool, (&mut f, &mut s), "space-go");
    println!("in space, where to go: {:?}, laid in {:?}", f.hud_list(), f.hud_took());
    f.hud_act(Act::One(0));
    orbited(&card, &pool, (&mut f, &mut s), &sat);
    println!("marks laid: hover {hover}, flight {flight}, space {space} (space mode after {k} beats)");
    // (Away at full throttle, its nose where it is but well over the level: a cruise, its grains gone by.)
    for _ in 0..6000 {
        let nose = sim::views::ways_in(f.ship.as_ref().unwrap().flying.ship.q)[2][1];
        f.step(&Asked { fly: [0.0, 0.0, 0.0, 0.0, (-4.0 * (nose - 0.6)).clamp(-1.0, 1.0), 0.0], throttle: 1.0, ..sat });
    }
    pictured(&card, &pool, (&mut f, &mut s), "cruise");
    assert!(hover > 100 && flight > 100 && space > 100, "laid: {hover} {flight} {space}");
    f.step(&Asked { does: ENGINE, ..sat });
    for _ in 0..600 {
        f.step(&sat);
    }
    // (Its engine off, one still at its controls: its power stays up, and its HUD, which says so; up from the seat, nothing of it.)
    let off = pictured(&card, &pool, (&mut f, &mut s), "off");
    assert!(off > 60 && f.power.on && !f.ship.as_ref().unwrap().flying.ship.on, "its engine off, the HUD up: {off} marks");
    f.seated = false;
    let gone = pictured(&card, &pool, (&mut f, &mut s), "up");
    assert_eq!(gone, 0, "up from its seat, nothing of it");
    left((&card, &pool), (&mut f, &mut s), &sat);
}

/// Sat at its controls, its engine off: its engine on again and its seat left for a walk in it.
fn left((card, pool): (&Card, &Pool), (f, s): (&mut Flown, &mut Scene), sat: &Asked) {
    let sat = *sat;
    // (Lit still, at its place on the glass, its keys nobody's; its engine off then, it goes out.)
    f.seated = true;
    f.step(&Asked { does: ENGINE, ..sat });
    for _ in 0..200 {
        f.step(&sat);
    }
    let walks = Asked { walks: true, ..Asked::default() };
    f.step(&Asked { does: LEAVE, ..walks });
    let left = pictured(card, pool, (f, s), "left");
    assert!(!f.seated && left > 60 && f.hud_takes() == [false; 3], "its seat left, its engine on: {left} marks, {:?}", f.hud_takes());
    f.ship.as_mut().unwrap().flying.ship.on = false;
    for _ in 0..600 {
        f.step(&walks);
    }
    assert_eq!(pictured(card, pool, (f, s), "left-off"), 0, "its engine off, nobody at it: nothing of it");
}
