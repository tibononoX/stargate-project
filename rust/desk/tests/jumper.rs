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

/// A hand that steers its nose at a way (the land's frame), wings level if asked: what it asks of the jumper's turns.
fn steered(f: &Flown, to: [f64; 3], level: bool) -> [f64; 3] {
    let fl = &f.ship.as_ref().unwrap().flying;
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let (q, d, up) = match fl.aloft {
        Some(a) => (a.q, to, a.p),
        None => {
            let frame = f.over.under.chart.frame(f.over.under.chart.way([fl.ship.at[0], fl.ship.at[2]], f.over.radius()));
            (fl.ship.q, [dot(frame[0], to), dot(frame[1], to), dot(frame[2], to)], [0.0, 1.0, 0.0])
        }
    };
    let (r, long) = (sim::ship::matrix_of(q), dot(up, up).sqrt());
    let (d, up) = (sim::ship::into(&r, d), sim::ship::into(&r, up.map(|c| c / long)));
    [(-2.0 * d[0].atan2(d[2])).clamp(-1.0, 1.0), (2.0 * d[1].atan2(d[0].hypot(d[2]))).clamp(-1.0, 1.0), if level { (-2.0 * up[0]).clamp(-1.0, 1.0) } else { 0.0 }]
}

/// The phase's measure, in the program: from the gate's world up into space, to its biggest moon, whose own world is made ahead as it is
/// neared; its frame takes the jumper, which comes down and lands on it.
#[test]
fn it_flies_to_a_moon_and_lands_on_it() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(10.0), now: Some(0.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    let sat = Asked { walks: true, ..Asked::default() };
    f.step(&sat);
    f.sit();
    f.step(&Asked { does: POWER, ..sat });
    let (began, mut landed, mut said) = (std::time::Instant::now(), None, Vec::new());
    for k in 0..90_000usize {
        let s = f.ship.as_ref().unwrap();
        let (b, fl, r) = (s.flying.ship, &s.flying, f.over.radius());
        let at = fl.aloft.map_or_else(|| f.over.under.chart.way([b.at[0], b.at[2]], r).map(|c| c * (r + b.at[1])), |a| a.p);
        let high = (at[0] * at[0] + at[1] * at[1] + at[2] * at[2]).sqrt() - r;
        let up = at.map(|c| c / (r + high));
        let over = s.high;
        let kept = if fl.far.is_some() { "among the stars" } else if fl.aloft.is_some() { "from its middle" } else { "on the chart" };
        let mut a = sat;
        if f.others.gone == 0 {
            // (Up, into flight mode, then at its biggest moon.)
            let moon = s.bodies().iter().filter(|o| matches!(o.key, sim::space::Which::Moon(_))).max_by(|x, y| x.radius.total_cmp(&y.radius)).copied();
            match moon.filter(|_| b.flies) {
                Some(m) => {
                    // (Straight up till clear of its world, then at the moon.)
                    let to = if high < 1.5 * r { up } else { [m.at[0] - at[0], m.at[1] - at[1], m.at[2] - at[2]] };
                    let [yaw, pitch, roll] = steered(&f, to, false);
                    (a.fly, a.throttle) = ([0.0, 0.0, 0.0, yaw, pitch, roll], 1.0);
                }
                None => (a.fly[2], a.does) = (1.0, if high > 12.0 && !b.flies { MODE } else { 0 }),
            }
        } else if b.flies && s.high.is_none_or(|h| h > 150.0) {
            // (Down at its middle; from three kilometres, along its ground and sinking, wings level.)
            let ahead = [up[1] * 0.9 - up[2] * 0.1, up[2] * 0.3 - up[0] * 0.9, up[0] * 0.1 - up[1] * 0.3];
            let far = s.high.is_none_or(|h| h > 3000.0);
            let to = if far { up.map(|c| -c) } else { [0, 1, 2].map(|i| ahead[i] - 0.4 * up[i]) };
            let [yaw, pitch, roll] = steered(&f, to, !far);
            (a.fly, a.throttle) = ([0.0, 0.0, 0.0, yaw, pitch, roll], if far { 1.0 } else { 0.0 });
        } else {
            let ahead = [up[1] * 0.9 - up[2] * 0.1, up[2] * 0.3 - up[0] * 0.9, up[0] * 0.1 - up[1] * 0.3];
            let [yaw, pitch, roll] = steered(&f, ahead, true);
            (a.fly, a.does) = ([0.0, 0.0, -1.0, yaw, pitch, roll], if b.flies { MODE } else { 0 });
            if b.touching && b.on {
                landed = Some(k);
                break;
            }
        }
        f.step(&a);
        if k % 8 == 0 {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            if f.beat(&card, &pool, &mut scene, &mut encoder, 8.0 / 120.0).expect("a beat") {
                scene.draw(&card.queue, &mut encoder, None, None);
            }
            card.queue.submit([encoder.finish()]);
            scene.sent(&mut f.over.back);
            card.device.poll(wgpu::PollType::Poll).expect("drawn");
        }
        if k % 6000 == 0 {
            said.push(format!("{:4.0} s: {:.3e} m up ({:.0?} over the ground), on {:?}, {}", k as f64 / 120.0, high, over, f.over.place().mapped.facts.which.body, kept));
        }
    }
    println!("{}\nin {:.0} s of the clock", said.join("\n"), began.elapsed().as_secs_f64());
    let b = f.ship.as_ref().unwrap().flying.ship;
    assert_eq!(f.others.gone, 1, "its moon's frame took it once");
    assert!(matches!(f.over.place().mapped.facts.which.body, world::other_world::Body::Moon(_)), "on its moon");
    assert!(landed.is_some() && b.touching, "landed: {b:?}");
}
