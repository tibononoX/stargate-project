//! Every ship one of its own, by its ID: a gate's jumper flown through it stands on the world there beside that gate's own, and no other is by the gate it left; there again once it is
//! come back to. (The owner, 2026-12-28: "if I fly a jumper on planet A, cross the gate to planet B, I should find another one, unique next to the gate".)
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use sim::beat::{Asked, ENGINE, LEAVE};
use sim::craft::{Craft, ShipId};
use sim::flown_through::{ends, is_out, is_through, middle};
use sim::ship::{Body, matrix_of, round_up};
use world::worlds::Which;

fn ids(f: &Flown) -> Vec<String> {
    let mut all: Vec<String> = f.vessels().map(|v| v.0.id.to_string()).collect();
    all.sort();
    all
}

#[test]
fn a_jumper_flown_through_the_gate_stands_beside_the_one_there() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), dialled: Some(20_000.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    f.step(&Asked { walks: true, ..Asked::default() });
    assert_eq!(ids(&f), ["3000-jumper-1", "3000-teltak-1"]);
    let flown = sandy(&mut f);
    // (A world picked in the address book, let go of, picked again: gone to each time it is.)
    let to = f.gated.as_ref().unwrap().dialled.as_ref().and_then(|d| d.leads()).map_or(12, |l| l.seed);
    for goes in [true, false, true, false] {
        f.goes_to_system(to);
        for _ in 0..3 {
            f.step(&Asked { walks: true, ..Asked::default() });
            f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
        }
        assert_eq!(f.gated.as_ref().unwrap().dialled.as_ref().unwrap().goes().is_some(), goes, "the world of seed {to} picked");
    }
    f.sit();
    let sat = Asked { walks: true, ..Asked::default() };
    f.step(&Asked { does: ENGINE, ..sat });
    // (Before the gate, its nose to it, its hull's middle at the ring's, hovering.)
    let centre = f.gated.as_ref().unwrap().middle();
    let b = &mut f.ship.as_mut().unwrap().flying.ship;
    (b.q, b.at, b.v) = (round_up(core::f64::consts::PI), [0.0, 0.0, 25.0], [0.0; 3]);
    // (Its engine up already: it would fall before it holds it.)
    (b.asleep, b.touching, b.drive) = (false, false, 1.0);
    b.at[1] = centre - sim::flown_through::middle(b)[1];
    let set = sim::aboard::groups::Set { dims: false, levels: [0.5; sim::aboard::groups::GROUPS], ..Default::default() };
    f.ship.as_mut().unwrap().switches = set.into();
    let (mut beats, mut went, mut wet, mut left) = (0, None, None::<u32>, None);
    while f.trip.gone == 0 && (f.trip.going() || beats < 3000) && beats < 40_000 {
        f.step(&Asked { fly: [0.4, 0.0, 0.0, 0.0, 0.0, 0.0], ..sat });
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
        // (Half through, he gets up a moment: it is still in the water, and he is not taken for one who came in on foot by its back.)
        if left.is_none() && middle(&f.ship.as_ref().unwrap().flying.ship)[2] < 0.0 {
            f.step(&Asked { does: LEAVE, ..sat });
            for _ in 0..30 {
                f.step(&sat);
                f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
            }
            assert!(!f.seated && f.walking.is_aboard() && !f.trip.going(), "on his feet aboard");
            left = Some(beats);
            f.sit();
        }
        if wet.is_none() && ends(&f.ship.as_ref().unwrap().flying.ship)[0] <= 0.0 {
            wet = Some(beats);
        }
        if f.trip.going() && went.is_none() {
            // (Not as its pilot goes through: once its tail has.)
            let b = f.ship.as_ref().unwrap().flying.ship;
            println!("taken after {beats} beats, {:?}, in the water since {wet:?}", b.at);
            assert!(is_through(&b) && wet.is_some_and(|w| beats > w + 30), "taken with its tail out: {:?}", ends(&b));
            went = Some(beats);
        }
        if f.trip.going() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        beats += 1;
    }
    let there = f.which().seed;
    let b = f.ship.as_ref().unwrap().flying.ship;
    println!("on the world of seed {there} after {beats} beats: at {:?}, going {:?}", b.at, b.v);
    assert!(f.trip.gone == 1 && there != 3000 && f.seated && left.is_some(), "aboard still, on the world there");
    assert_eq!(f.ship.as_ref().unwrap().switches.set, set, "its lights as they were set");
    // (All of it in that gate's water, out of it nose first by itself, whatever is asked of it, its pilot's again once its tail is clear.)
    let nose = |b: &Body| matrix_of(b.q)[8];
    assert!(b.on && ends(&b)[1] < 0.0 && b.at[0].abs() < 3.0 && b.v[2] > 0.0 && nose(&b) > 0.99, "in the water, its nose to come out: {:?}", ends(&b));
    let (mut n, mut far) = (0, ends(&b)[1]);
    while !is_out(&f.ship.as_ref().unwrap().flying.ship) && n < 2000 {
        f.step(&Asked { fly: [-1.0, 1.0, 0.0, 0.0, 0.0, 0.5], ..sat });
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
        let b = f.ship.as_ref().unwrap().flying.ship;
        assert!(ends(&b)[1] >= far && nose(&b) > 0.99 && b.at[0].abs() < 3.0, "carried out");
        (n, far) = (n + 1, ends(&b)[1]);
    }
    println!("out of it in {n} beats");
    assert!(n > 60 && n < 1000, "out in {n} beats");
    // (It comes to rest by itself; that gate's own two are parked by it.)
    for _ in 0..900 {
        f.step(&sat);
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    }
    let want = with_its_own(&f, there);
    assert_eq!(f.ship.as_ref().unwrap().id, ShipId::own(3000, Craft::Jumper), "the one flown is the one at hand");
    sandy_still(&f, flown, ShipId::own(there, Craft::Jumper));
    let rest = f.ship.as_ref().unwrap().flying.ship.at;
    println!("it rests at {rest:?}");
    // (Out of its seat, its engine off: it stands there.)
    f.step(&Asked { does: ENGINE, ..sat });
    (0..900).for_each(|_| f.step(&sat));
    f.step(&Asked { does: LEAVE, ..sat });
    let stood = f.ship.as_ref().unwrap().flying.ship;
    assert!(stood.touching, "{stood:?}");
    left_there((&card, &pool), (&mut f, &mut scene), (there, &want, stood));
    begun_again((&card, &pool), (&mut f, &mut scene), &from);
    card_lost((&card, &pool), (f, scene));
}

/// The ships there: that gate's own two, and the jumper of world 3000.
fn with_its_own(f: &Flown, there: u32) -> Vec<String> {
    let mut want = vec!["3000-jumper-1".to_string(), ShipId::own(there, Craft::Jumper).to_string(), ShipId::own(there, Craft::Teltak).to_string()];
    want.sort();
    assert_eq!(ids(f), want);
    want
}
/// World 3000 opened again: its jumper is not there; back there, it is where it was left.
fn left_there((card, pool): (&desk::card::Card, &Pool), (f, scene): (&mut Flown, &mut draw::scene::Scene), (there, want, stood): (u32, &[String], Body)) {
    let mut goes = |f: &mut Flown, to: u32| {
        assert!(f.open(Which::gate(to), None, pool), "room for it");
        for _ in 0..20_000 {
            f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
            f.step(&Asked::default());
            if f.opening().is_none() && f.which().seed == to && f.squares().is_some() && f.vessels().count() > 0 {
                break;
            }
        }
        (0..60).for_each(|_| f.step(&Asked::default()));
    };
    goes(f, 3000);
    assert_eq!(ids(f), ["3000-teltak-1"], "it was flown away");
    goes(f, there);
    assert_eq!(ids(f), want);
    let at = f.vessels().find(|v| v.0.id == ShipId::own(3000, Craft::Jumper)).unwrap().0.flying.ship.at;
    assert!((0..3).all(|k| (at[k] - stood.at[k]).abs() < 0.3), "left at {:?}, found at {at:?}", stood.at);
}
/// The card lost with the ships in the view: drawn on the next, nothing of theirs left from the first.
#[test]
fn a_lost_card_has_its_ships_again() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    card_lost((&card, &pool), (f, scene));
}
fn card_lost((card, pool): (&desk::card::Card, &Pool), (mut f, scene): (Flown, draw::scene::Scene)) {
    let mut held = desk::memory::Memory::default();
    let mut told = |when: &str| {
        let gb = |v: Option<[u64; 2]>| v.map_or([0.0; 2], |v| v.map(|v| v as f64 / 1e9));
        let h = held.held(&card.name);
        println!("{when}: {:.2?} GB of the card, {:.2?} of the computer", gb(h.vram), gb(h.ram));
    };
    told("with its card");
    card.lose();
    told("lost");
    // (As the window does: let go of before another is made.)
    let size = scene.size();
    drop(scene);
    told("its scene let go of");
    let next = common::card(false).expect("the card again");
    let trust = open::trust(&next, By::default(), &PathBuf::from("../cache"));
    let mut scene = f.again(&next, pool, (size, common::PLAIN), trust).expect("all made again");
    told("another scene made");
    // DIAG
    let d = next.device.clone();
    next.device.set_device_lost_callback(move |why, said| {
        let r = unsafe { d.as_hal::<wgpu::hal::api::Dx12>().map(|d| d.raw_device().GetDeviceRemovedReason()) };
        println!("DIAG lost {why:?} {said}: {r:?}\n{}", std::backtrace::Backtrace::force_capture());
    });
    let name = next.name.clone();
    std::thread::spawn(move || {
        let (mut m, from) = (desk::memory::Memory::default(), std::time::Instant::now());
        for _ in 0..240 {
            let h = m.held(&name);
            println!("DIAG {:.2} s: {:.2} GB", from.elapsed().as_secs_f64(), h.vram.map_or(0.0, |v| v[0] as f64 / 1e9));
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    });
    f.settled(&next, pool, &mut scene).expect("settled");
    f.frame(&next, pool, &mut scene, 1.0 / 60.0).expect("a frame");
}

/// The jumper of world 3000 as if it had stood in sand for long: what it bears is to cross the gate with it.
fn sandy(f: &mut Flown) -> ShipId {
    let (flown, sand) = (ShipId::own(3000, Craft::Jumper), world::moment::ship_worn::SHOWN[1].1);
    (0..120).for_each(|_| f.step(&Asked { walks: true, ..Asked::default() }));
    assert!(f.fleet.worn(flown).is_some_and(|b| b.lain != sand), "what its own place lays on it");
    f.fleet.wears(flown, desk::ships_worn::Bears { lain: sand, podded: Default::default(), aged: world::moment::ship_aged::AGES[2].1, seen: desk::clocked::now_ms() });
    flown
}
fn sandy_still(f: &Flown, flown: ShipId, other: ShipId) {
    let [its, theirs] = [flown, other].map(|id| f.fleet.worn(id).unwrap().lain);
    println!("the one flown bears {its:?}, the one there {theirs:?}");
    assert!(its.dusty > 0.5 && its.dusty > theirs.dusty + 0.2, "sandy still, beside one that is not");
    let [old, new] = [flown, other].map(|id| f.fleet.worn(id).unwrap().aged);
    assert!(old.rubbed >= 0.7 && old.scratched >= 0.7 && new.rubbed < 0.5, "its own marks for good went with it");
}
/// Respawn: far from where the run began, and there.
fn begun_again((card, pool): (&desk::card::Card, &Pool), (f, scene): (&mut Flown, &mut draw::scene::Scene), from: &From) {
    // Respawn: the game begun again, on the world it began on, at its hour, on foot, every ship back by its gate, that one too.
    f.later(5.0);
    f.kit.put(sim::kit::Thing::Flashlight, true);
    f.seated = true;
    f.respawn();
    let mut beats = 0;
    while beats == 0 || f.loading().is_some() {
        f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
        f.step(&Asked { walks: f.walks, ..Asked::default() });
        beats += 1;
        assert!(beats < 20_000, "begun again within 20,000 beats");
    }
    println!("begun again in {beats} beats");
    assert!(f.which() == Which::gate(3000) && f.walks && !f.seated && !f.kit.on(sim::kit::Thing::Flashlight) && f.ship.is_some());
    let day = &f.over.place().gate.env.day;
    assert!((f.now() - from.time(day)).abs() < 60_000.0, "its clock where it began: {} for {}", f.now(), from.time(day));
    assert_eq!(ids(f), ["3000-jumper-1", "3000-teltak-1"]);
    for (p, _) in f.vessels() {
        let ([x, z], _) = p.id.craft.numbers().spot;
        let at = p.flying.ship.at;
        assert!((at[0] - x).hypot(at[2] - z) < 0.5, "{} by its gate: {at:?}", p.id);
    }
    // Asked for again there: at once, that jumper back from wherever it is, the walker by the gate.
    f.ship.as_mut().unwrap().flying.ship.at[0] += 200.0;
    f.stand([300.0, 0.0, 2.0, 0.0, 0.0]);
    f.respawn();
    for _ in 0..600 {
        f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
        f.step(&Asked { walks: f.walks, ..Asked::default() });
    }
    let ([x, z], _) = Craft::Jumper.numbers().spot;
    let at = f.vessel(Craft::Jumper).unwrap().0.flying.ship.at;
    assert!((at[0] - x).hypot(at[2] - z) < 0.5 && f.by_the_gate().is_some_and(|[x, z]| x.hypot(z) < 30.0), "{at:?}, {:?}", f.by_the_gate());
}
