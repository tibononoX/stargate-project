//! The puddle jumper in the program: parked by the gate of a world made from its seed, sat in, powered, lifted, flown; what is asked of it kept
//! and played again; up through the air into space.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use sim::beat::{Asked, MODE, POWER, USE};
use world::worlds::Which;

fn begun(card: &desk::card::Card, pool: &Pool) -> Flown {
    let from = From { hour: Some(10.0), now: Some(0.0), ..From::default() };
    let trust = open::trust(card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(card, pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(card, pool, &mut scene).expect("settled");
    f
}

/// Walked to from the gate, sat in by its use key, powered, lifted, put in flight mode and flown up and round: it climbs, banks, and the eye
/// goes with it from its seat; left, one stands behind its ramp. All of it kept and played again ends at the same place to the bit.
#[test]
fn the_jumper_is_sat_in_flown_and_left() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let mut f = begun(&card, &pool);
    f.keep();
    let on_foot = Asked { walks: true, pace: 1, ..Asked::default() };
    // (To the gate's right, where it is parked: the eye turned to it, then ahead.)
    let ([x, z], _) = desk::piloting::SPOT;
    f.step(&on_foot);
    let ship = f.ship.as_ref().expect("it is parked by the gate").flying.ship;
    assert!(ship.asleep && !ship.on && (ship.at[0] - x).abs() < 1e-9 && ship.at[1].abs() < 30.0, "{ship:?}");
    let mut yaw = 0.0;
    for _ in 0..1200 {
        let [ex, ez] = f.over.under.chart.flat(f.at.up, f.over.radius());
        if (x - ex).hypot(z - ez) < 6.0 {
            break;
        }
        yaw = (ex - x).atan2(ez - z);
        f.step(&Asked { yaw, foot: [0.0, -1.0], ..on_foot });
    }
    f.step(&Asked { yaw, does: USE, ..on_foot });
    assert!(f.seated, "sat in from beside it, {:.1} m from its middle", f.ship.as_ref().map_or(0.0, |s| s.off(f.over.under.chart.flat(f.at.up, f.over.radius()))));
    let sat = Asked { walks: true, ..Asked::default() };
    f.step(&Asked { does: POWER, ..sat });
    for k in 0..900 {
        f.step(&Asked { fly: [0.0, 0.0, 1.0, 0.0, 0.0, 0.0], does: if k == 800 { MODE } else { 0 }, ..sat });
    }
    let b = f.ship.as_ref().unwrap().flying.ship;
    assert!(b.on && b.flies && !b.touching && b.at[1] - ship.at[1] > 7.0, "powered, lifted, in flight mode: {b:?}");
    for k in 0..3600 {
        f.step(&Asked { fly: [0.0, 0.0, 0.0, if k < 1800 { 0.3 } else { 0.0 }, if k < 600 { 0.6 } else { 0.0 }, if (1200..1500).contains(&k) { 0.5 } else { 0.0 }], throttle: 0.5, head: [0.2, -0.1], ..sat });
    }
    let (b, eye) = (f.ship.as_ref().unwrap().flying.ship, f.at);
    println!("after half a minute: {:.0} m up, {:.0} m/s, the eye rolled {:.2}", b.at[1], (b.v[0] * b.v[0] + b.v[1] * b.v[1] + b.v[2] * b.v[2]).sqrt(), eye.roll);
    assert!(b.at[1] > 500.0 && (eye.y - b.at[1]).abs() < 3.0 && eye.roll.abs() > 0.01, "it climbed, the eye with it, banked: {b:?} {eye:?}");
    f.step(&Asked { does: sim::beat::LEAVE, ..sat });
    assert!(!f.seated && f.walks && f.at.roll == 0.0);
    let (kept, first) = (f.kept(), (f.ship.as_ref().unwrap().flying.ship, f.at));
    let mut again = begun(&card, &pool);
    again.play(&kept);
    let b = again.ship.as_ref().unwrap().flying.ship;
    assert_eq!((b.at.map(f64::to_bits), b.q.map(f64::to_bits), again.at.up.map(f64::to_bits)), (first.0.at.map(f64::to_bits), first.0.q.map(f64::to_bits), first.1.up.map(f64::to_bits)), "played again, it ends elsewhere");
}

/// Nose up at full throttle: through the air, kept from the planet's middle where space begins, in space mode by itself, out past thirty radii
/// among the stars; its sky's bodies told as play meets them.
#[test]
fn it_flies_up_into_space() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let mut f = begun(&card, &pool);
    let sat = Asked { walks: true, ..Asked::default() };
    f.step(&sat);
    f.sit();
    f.step(&Asked { does: POWER, ..sat });
    for k in 0..900 {
        f.step(&Asked { fly: [0.0, 0.0, 1.0, 0.0, 0.0, 0.0], does: if k == 800 { MODE } else { 0 }, ..sat });
    }
    let (mut stages, mut most) = ([None; 3], 0f64);
    for k in 0..30_000 {
        f.step(&Asked { fly: [0.0, 0.0, 0.0, 0.0, if k < 700 { 1.0 } else { 0.0 }, 0.0], throttle: 1.0, ..sat });
        let s = f.ship.as_ref().unwrap();
        let fl = &s.flying;
        most = most.max(fl.drive);
        for (stage, there) in stages.iter_mut().zip([fl.aloft.is_some(), fl.space.is_some(), fl.far.is_some()]) {
            *stage = stage.or(there.then_some(k));
        }
        assert!(f.at.y.is_finite() && f.at.up.iter().all(|c| c.is_finite()), "beat {k}: {:?}", f.at);
        if fl.far.is_some() {
            break;
        }
    }
    let s = f.ship.as_ref().unwrap();
    let said: Vec<String> = s.bodies().iter().map(|b| format!("{:?} {:.3e} m off, {:.0} km across", b.key, (b.at[0] * b.at[0] + b.at[1] * b.at[1] + b.at[2] * b.at[2]).sqrt(), b.radius / 500.0)).collect();
    println!("kept from its middle at beat {:?}, space mode at {:?}, among the stars at {:?}; its drive {:.2e} m/s at the most; {:.3e} m up\n{}", stages[0], stages[1], stages[2], most, f.at.y, said.join("\n"));
    assert!(stages.iter().all(Option::is_some) && most > 1e5, "{stages:?}");
    assert!(f.at.y > 29.0 * f.over.radius(), "the eye went with it");
}
