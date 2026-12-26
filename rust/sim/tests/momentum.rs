//! What the owner asked of its flight, 2026-12-24 (docs/rust-plan/16-flying-better/05-speed-read-and-the-arrival.md, steps 7 to 9): the faster it goes the less it
//! turns, its path a little behind its nose; hover and flight change over with no jolt; its engine off in space, it goes round as Newton has it.
#![allow(clippy::unwrap_used)]
mod by_hand;

use base::sums::length;
use by_hand::{Chart, UP, cross, dot, unit};
use sim::air::Air;
use sim::aloft::apses_of;
use sim::drive::{level_at, nose_of, path_of};
use sim::flying::{Beat, Flying, Here, Land, Sky, beat};
use sim::ship::{Ask, Body, FLIGHT, V3, World, flown};
use sim::space::{self, Which};
use sim::views::ways_in;

const DT: f64 = 1.0 / 120.0;
const EARTH: Here =
    Here { gravity: 9.81, radius: 6.371e6, sea: 0.0, air: Some(Air { sea: 1.225, hpa: 1013.25, scale: 8500.0, sound: 340.0 }), highest: 5000.0, spin: [0.0, 7e-5, 0.0] };

/// The throttle that takes it so fast, m/s, level so high over the land, m.
fn throttle_for(speed: f64, high: f64) -> f64 {
    let [least, most] = level_at(high, f64::INFINITY, &FLIGHT);
    ((speed - least) / (most - least)).clamp(0.0, 1.0)
}
/// At so fast, m/s, its stick held right over for three seconds, then let go: how fast it turns, degrees a second, how far its path is behind its nose then
/// and a second after, degrees.
fn turned(speed: f64) -> [f64; 3] {
    let ground = |_: f64, _: f64| -5000.0;
    // (What its drive carries it at, past its own engines' speed, as space mode has it: along its path.)
    let mut b = Body {
        v: [0.0, 0.0, speed.min(900.0)],
        flies: true,
        on: true,
        drive: 1.0,
        pods: sim::ship::Way { at: 1.0, speed: 0.0 },
        asleep: false,
        touching: false,
        ..Body::parked([0.0; 3], 0.0)
    };
    let mut out = [0.0; 3];
    for k in 0..480 {
        let path = path_of(b.q, b.lags);
        let world = World { drift: Some(path.map(|c| c * (speed - 900.0).max(0.0))), top: Some(1e5), ..World::plain(9.81, &ground) };
        let throttle = throttle_for(speed.min(900.0), 5000.0);
        b = flown(&b, &Ask { throttle, yaw: if k < 360 { 1.0 } else { 0.0 }, ..Ask::default() }, &world, DT, &FLIGHT);
        let nose = ways_in(b.q)[2];
        let behind = dot(unit(b.v), nose).clamp(-1.0, 1.0).acos().to_degrees();
        if k == 359 {
            (out[0], out[1]) = (length(b.w).to_degrees(), behind);
        }
        out[2] = behind;
    }
    out
}
#[test]
fn the_faster_it_goes_the_less_it_turns() {
    let [slow, fast, cruise] = [100.0, 1000.0, 3e9].map(turned);
    println!("turning, degrees a second; its path behind its nose, and a second after: at 100 m/s {slow:.1?}, at 1 km/s {fast:.1?}, at 10 c {cruise:.1?}");
    assert!(slow[0] > 53.0 && (36.0..46.0).contains(&fast[0]) && (29.0..32.0).contains(&cruise[0]));
    for [_, behind, after] in [slow, fast, cruise] {
        assert!((4.0..11.0).contains(&behind) && after < 2.0, "{behind} then {after}");
    }
    assert_eq!(path_of([1.0, 0.0, 0.0, 0.0], [0.0; 3]), nose_of([1.0, 0.0, 0.0, 0.0]));
}

/// From hover to flight and back, at so high, m, and so fast, m/s: the hardest it pushes, g, and the most that changes in a tenth of a second, g.
fn changes(f: &sim::ship::Flight, (high, speed): (f64, f64), flies: bool) -> [f64; 2] {
    let ground = |_: f64, _: f64| 0.0;
    let air = |_: f64| 700.0;
    let world = World { air: Some(&air), ..World::plain(9.81, &ground) };
    let mut b = Body {
        v: [0.0, 0.0, speed],
        flies,
        on: true,
        drive: 1.0,
        pods: sim::ship::Way { at: f64::from(u8::from(flies)), speed: 0.0 },
        asleep: high <= 0.0,
        touching: high <= 0.0,
        ..Body::parked([0.0, high, 0.0], 0.0)
    };
    let (mut most, mut jolt, mut was) = (0f64, 0f64, vec![[0.0; 3]; 12]);
    for k in 0..900 {
        if k == 60 {
            b = b.flight_mode(!flies);
        }
        let throttle = if b.flies { if flies { throttle_for(speed, high) } else { 0.75 } } else { 0.0 };
        b = flown(&b, &Ask { throttle, ..Ask::default() }, &world, DT, f);
        let push = b.drove.map(|c| c / 9.81);
        if k > 60 {
            most = most.max(length([push[0], push[1] - 1.0, push[2]]));
            jolt = jolt.max(length([0, 1, 2].map(|i| push[i] - was[k % 12][i])));
        }
        was[k % 12] = push;
    }
    [most, jolt]
}
#[test]
fn hover_and_flight_change_over_with_no_jolt() {
    for (from, flies) in [((30.0, 0.0), false), ((0.0, 0.0), false), ((2000.0, 60.0), false), ((2000.0, 600.0), true), ((60.0, 100.0), true)] {
        let ([was, jolted], [most, jolt]) = (changes(&FLIGHT.stiff(), from, flies), changes(&FLIGHT, from, flies));
        println!("{} from {from:?}: {most:.1} g at the most, {jolt:.2} g more in a tenth of a second (was {was:.1}, {jolted:.2})", if flies { "to hover" } else { "to flight" });
        assert!(jolt < 1.2, "{jolt}");
    }
}

/// Put in hover at so fast, it slows from that moment on, not as its pods are in: half a second on it is slower already, and it has a hover's speed soon.
#[test]
fn going_to_hover_it_slows_down_at_once() {
    let (ground, air) = (|_: f64, _: f64| 0.0, |_: f64| 700.0);
    let world = World { air: Some(&air), ..World::plain(9.81, &ground) };
    for speed in [100.0, 300.0, 600.0] {
        let out = sim::ship::Way { at: 1.0, speed: 0.0 };
        let mut b = Body { v: [0.0, 0.0, speed], flies: true, on: true, drive: 1.0, pods: out, asleep: false, touching: false, ..Body::parked([0.0, 1500.0, 0.0], 0.0) };
        b = b.flight_mode(false);
        let (mut half, mut inn, mut slow) = (0.0, None, None);
        for k in 1..3000 {
            b = flown(&b, &Ask::default(), &world, DT, &FLIGHT);
            half = if k == 60 { speed - b.v[2] } else { half };
            inn = inn.or((b.pods.at == 0.0).then_some(k));
            slow = slow.or((b.v[2] < 12.0).then_some(k));
        }
        let [inn, slow] = [inn, slow].map(|k| f64::from(k.unwrap()) * DT);
        println!("to hover from {speed} m/s: {half:.0} m/s less after half a second, its pods in after {inn:.1} s, under 12 m/s after {slow:.1} s");
        assert!(half > 8.0 && slow < 3.0 + speed / 110.0, "{half} {slow}");
    }
}
/// Its engine off in flight mode and on again, it flies on as it did; come to rest on the ground meanwhile, it hovers.
#[test]
fn its_engine_on_again_it_is_in_the_mode_it_had() {
    let ground = |_: f64, _: f64| 0.0;
    let world = World::plain(9.81, &ground);
    let up = Body { v: [0.0, 0.0, 60.0], asleep: false, touching: false, ..Body::parked([0.0, 900.0, 0.0], 0.0) }.running(true);
    for flies in [true, false] {
        let mut b = up.flight_mode(flies).running(false);
        for _ in 0..240 {
            b = flown(&b, &Ask::default(), &world, DT, &FLIGHT);
        }
        assert!(!b.on && b.floor.is_none() && b.running(true).flies == flies);
        for _ in 0..12_000 {
            b = flown(&b, &Ask::default(), &world, DT, &FLIGHT);
        }
        assert!(b.asleep && !b.running(true).flies, "{:?}", b.at);
    }
}
/// Nothing keeping it off the ground, it goes where it points: down to it, where it is stopped, and against a hillside, which it slides up along; it is never
/// left under it. With it on, it is never there at all.
#[test]
fn let_go_into_the_ground_it_is_stopped_by_it() {
    let (flat, hill) = (|_: f64, _: f64| 0.0, |_: f64, z: f64| (0.8 * (z - 300.0)).max(0.0));
    let grounds: [&dyn Fn(f64, f64) -> f64; 2] = [&flat, &hill];
    for (k, ground) in grounds.into_iter().enumerate() {
        for avoids in [false, true] {
            let (world, f) = (World::plain(9.81, ground), sim::ship::Flight { avoids, ..FLIGHT });
            let out = sim::ship::Way { at: 1.0, speed: 0.0 };
            // (Down at the flat ground; level at the hillside.)
            let v = if k == 0 { [0.0, -40.0, 150.0] } else { [0.0, 0.0, 200.0] };
            let mut b = Body { v, flies: true, on: true, drive: 1.0, pods: out, asleep: false, touching: false, ..Body::parked([0.0, 60.0, 0.0], 0.0) };
            let tips: f64 = if k == 0 { 0.13 } else { 0.0 };
            b.q = [tips.cos(), tips.sin(), 0.0, 0.0];
            let (mut low, mut hit) = (f64::INFINITY, 0f64);
            for _ in 0..720 {
                b = flown(&b, &Ask { throttle: 0.2, ..Ask::default() }, &world, DT, &f);
                let (on, struck) = sim::struck::grounded(&b, ground);
                (b, hit) = (on, hit.max(struck));
                low = low.min(b.height_over(ground));
            }
            println!("ground {k}, kept off {avoids}: {low:.1} m over it at the least, struck at {hit:.0} m/s, then at {:?} going {:?}", b.at.map(f64::round), b.v.map(f64::round));
            assert!(b.v.iter().all(|c| c.is_finite()) && low > -0.7, "{low}");
            assert!(if avoids { low > 3.0 && hit == 0.0 } else { low < 0.5 }, "{low} {hit}");
        }
    }
}

/// Its engine cut in space, over its planet at some speed, its drive carrying it along the ground there: an orbit, the same after a turn round it; cut as it
/// stands still, it falls; cut far out, it goes round its sun.
#[test]
fn its_engine_off_it_drifts_in_orbit() {
    let bodies = [
        space::Body { key: Which::Home, id: Some(0), at: [0.0; 3], radius: EARTH.radius, mass: 1.0, sphere: 1e9 },
        space::Body { key: Which::Sun, id: None, at: [0.0, 1.5e11, 1e10], radius: 7e8, mass: 333_000.0, sphere: f64::INFINITY },
    ];
    let sky = Sky { bodies: &bodies, axes: [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]], grounds: &[] };
    let flat = |_: f64, _: f64| 0.0;
    let mu = EARTH.gravity * EARTH.radius * EARTH.radius;
    for (high, drive, orbits) in [(4e5, 5_000.0, true), (4e5, 4e5, true), (4e5, 0.0, false), (4e8, 3e9, true)] {
        let chart = Chart { at: UP, radius: EARTH.radius };
        let (way_to, flat_at, frame_at) = (|p: [f64; 2]| chart.way_to(p), |w: V3| chart.flat_at(w), |w: V3| chart.frame_at(w));
        let land = Land { ground: &flat, radio: &flat, stands: None, way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at };
        let mut f = Flying::new(Body::parked([0.0, high, 0.0], 0.0).running(true).flight_mode(true));
        let go = |f: &mut Flying, seconds: f64, dt: f64| {
            for _ in 0..(seconds / dt) as usize {
                beat(f, &Beat { ask: Ask::default(), throttle: 0.0, here: &EARTH, land: &land, sky: &sky, step: dt, flight: &FLIGHT });
            }
        };
        go(&mut f, 0.5, DT);
        if drive > 0.0 {
            f.ship.v[2] = 3_000.0;
            if let Some(a) = &mut f.aloft {
                a.v = nose_of(a.q).map(|c| c * 3_000.0);
            }
            f.drive = drive;
        }
        let stars = |f: &Flying| f.far.map_or_else(|| f.aloft.map(|a| (a.p, [0, 1, 2].map(|k| a.v[k] + cross(EARTH.spin, a.p)[k]))).unwrap(), |far| (far.a.p, far.a.v));
        let before = length(f.goes(EARTH.spin).unwrap());
        f.ship = f.ship.running(false);
        go(&mut f, DT, DT);
        let (p, v) = stars(&f);
        let after = length(f.goes(EARTH.spin).unwrap());
        let far = f.far.is_some();
        let [top, low] = apses_of(p, v, EARTH.gravity, EARTH.radius);
        println!(
            "cut at {before:.0} m/s, {:.0} km up: {after:.0} m/s, {:.0} m/s as the stars see it; from {:.0} km to {:.0} km up",
            (length(p) - EARTH.radius) / 1e3,
            length(v),
            low / 1e3,
            top / 1e3
        );
        if far {
            // (From its planet's middle still, held by it there.)
            assert!(length(v) < (2.0 * mu / length(p)).sqrt() && length(v) > 0.9 * (2.0 * mu / length(p)).sqrt());
            continue;
        }
        if !orbits {
            assert!(low < 0.0, "stood still, it falls");
            let was = length(p);
            go(&mut f, 60.0, DT);
            let fell = was - length(stars(&f).0);
            println!("  a minute later {:.1} km lower", fell / 1e3);
            assert!((fell - 0.5 * 8.7 * 3600.0).abs() < 1_500.0, "{fell}");
            continue;
        }
        assert!(low > 3.9e5 && top.is_finite() && (before > 1.1e4 || (after - before).abs() < 1.0), "{low} to {top}");
        // A quarter of an hour on: the same orbit, and as fast as its height has it.
        go(&mut f, 900.0, DT);
        let (p, v) = stars(&f);
        let [now, still] = apses_of(p, v, EARTH.gravity, EARTH.radius);
        println!("  a quarter of an hour later {:.0} km up at {:.0} m/s: from {:.1} km to {:.1} km up", (length(p) - EARTH.radius) / 1e3, length(v), still / 1e3, now / 1e3);
        assert!((still - low).abs() < 2_000.0 && (now / top - 1.0).abs() < 0.02);
    }
}

/// Turned about as fast as it can in a cruise, 0.3 of the Earth's distance from its sun: what it may go changes five times over, and its speed with it;
/// what its seat feels of that swells over seconds, never a jolt (a throttle opened in a cruise is felt far sooner).
#[test]
fn turned_about_in_a_cruise_its_speed_changes_with_no_lurch() {
    let sun = space::Body { key: Which::Sun, id: None, at: [0.0; 3], radius: 7e8, mass: 333_000.0, sphere: f64::INFINITY };
    let at = [0.0, 0.0, 0.3 * 1.5e11];
    // (Its nose turned by so much, from straight away from the sun or straight at it; as `turned` has it at ten times the speed of light.)
    let felt = |turns: f64, from: f64, begins: f64| {
        let may = |k: f64| space::allowed_by(&sun, at, [0.0, (from + k).sin(), (from + k).cos()], 5.0);
        let (mut nose, mut rate, mut v) = (0f64, 0f64, begins * may(0.0));
        let (mut feels, mut pushes) = (sim::felt::Feeling::default(), Vec::new());
        for k in 0..1800 {
            rate += if k > 240 { (turns - rate).min(DT) } else { 0.0 };
            nose = (nose + rate * DT).min(core::f64::consts::PI);
            v = space::cruised(v, may(nose), DT);
            feels = feels.step(&sim::felt::Going { speed: v, ..Default::default() }, sim::felt::Mode::Space, None, DT);
            pushes.push(sim::felt::seat_push(&feels));
        }
        // (Not what its first beats feel of having come from nothing.)
        let seen = &pushes[240..];
        let most = seen.iter().fold(0f64, |m, v| m.max(v.abs()));
        (most / 9.81, seen.windows(13).map(|w| (w[12] - w[0]).abs()).fold(0.0, f64::max) / 9.81)
    };
    for (what, from) in [("away, turned to it", 0.0), ("to it, turned away", core::f64::consts::PI)] {
        let (most, jolt) = felt(0.52, from, 1.0);
        println!("{what}: {most:.1} g felt at the most, {jolt:.2} g more in a tenth of a second");
        assert!(jolt < 1.2, "{jolt}");
    }
}
