//! The puddle jumper's body against today's (`shipFlown.jsonl`, `tools/today/answers/ship.ts`): over the same made-up hills, parked, powered,
//! lifted, flown about by the same asks by the same seeded chance, put in flight mode and back, powered off in the air and again once landed;
//! 9000 beats of 1/120 s, twice: a plain world with a sea and an air, then Newton's on the chart with another body about. Where today's answers
//! are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use base::stream::Stream;
use sim::ship::{Ask, Body, FLIGHT, HANG, Near, World, chart_field, flown};

/// The made-up flight (`run` 0 the plain world, 1 Newton's on the chart), so many beats: `each` told it after every one, with its world's pull.
fn fly(run: usize, beats: usize, mut each: impl FnMut(usize, &Body, f64)) {
    let hill = |u: f64| u / (1.0 + u * u);
    let ground = |x: f64, z: f64| 6.0 * hill(x * 0.02) + 4.0 * hill(z * 0.03 - 1.0) + 0.05 * x;
    let (air, radio, field) = (|altitude: f64| 300.0 + altitude * 0.5, |x: f64, z: f64| ground(x, z) + 1.0, chart_field(3.7, 3.4e6, [0.0, 7e-5, 1e-5]));
    let plain = World { sea: Some(-5.0), air: Some(&air), top: Some(100_000.0), fastest: Some(5000.0), ..World::plain(9.81, &ground) };
    let bodies = [Near { way: [0.0, 0.6, 0.8], height: 3000.0, goes: 2.0 }];
    let newton = World { radio: Some(&radio), field: Some(&field), bodies: &bodies, drift: Some([1.0, 0.5, 0.0]), closes: Some(40.0), still: Some([0.5, 0.0, 0.2]), ..World::plain(3.7, &ground) };
    let world = [plain, newton].into_iter().nth(run).unwrap();
    let mut random = Stream::new(5, 3 + run as u32);
    // (Its height summed as today's answers sum it.)
    let mut b = Body { at: [0.0, ground(0.0, 0.0) + HANG + 0.03, 0.0], ..Body::parked([0.0; 3], 0.4) };
    let mut ask = Ask::default();
    for beat in 0..beats {
        if beat == 60 || beat == 6500 {
            b = b.running(true);
        }
        if beat == 5000 {
            b = b.running(false);
        }
        // (Only as high as today's lets it: ours takes flight mode at any height, the owner, 2026-12-24.)
        if (beat == 1200 || beat == 7400) && b.height_over(&radio) >= FLIGHT.high[0] {
            b = b.flight_mode(true);
        }
        if beat == 4000 {
            b = b.flight_mode(false);
        }
        if beat % 60 == 0 {
            let mut r = || random.share() * 2.0 - 1.0;
            let (throttle, strafe) = (r(), r() * 0.5);
            let lift = if beat < 900 || (beat > 6500 && beat < 7200) { 1.0 } else { r() + 0.2 };
            ask = Ask { throttle, strafe, lift, yaw: r() * 0.6, pitch: r() * 0.6, roll: r() * 0.6 };
        }
        b = flown(&b, &ask, &world, 1.0 / 120.0, &FLIGHT.stiff());
        each(beat, &b, world.gravity);
    }
}
/// Put in flight mode set down, or a metre up: it leaves the ground by itself, never goes back to it, and is at the height flight keeps within a few seconds.
#[test]
fn flight_mode_is_entered_at_any_height() {
    let ground = |x: f64, _: f64| 0.05 * x;
    let world = World::plain(9.81, &ground);
    for up in [0.0, 1.0] {
        let mut b = Body::parked([0.0; 3], 0.0).running(true);
        for _ in 0..600 {
            let lift = if b.height_over(&ground) < up { 0.3 } else { 0.0 };
            b = flown(&b, &Ask { lift, ..Ask::default() }, &world, 1.0 / 120.0, &FLIGHT);
        }
        assert!(!b.flight_mode(false).flies && !b.running(false).flight_mode(true).flies);
        b = b.flight_mode(true);
        let (mut left, mut there) = (None, None);
        for beat in 0..1200 {
            b = flown(&b, &Ask::default(), &world, 1.0 / 120.0, &FLIGHT);
            let high = b.height_over(&ground);
            left = left.or((!b.touching).then_some(beat));
            there = there.or((high > 0.95 * FLIGHT.high[0]).then_some(beat));
            assert!(left.is_none() || high > 0.0, "back on the ground at beat {beat}, from {up} m");
        }
        println!("from {up} m: off the ground after {left:?} beats of 120 a second, at its height after {there:?}, {:.1} m up at last", b.height_over(&ground));
        assert!(b.flies && left.is_some_and(|k| k < 90) && there.is_some_and(|k| k < 480), "{left:?}, {there:?}");
    }
}
fn reals(line: &serde_json::Value, k: &str) -> Vec<f64> {
    line[k].as_array().unwrap().iter().map(|v| v.as_f64().or_else(|| (v == "-0").then_some(-0.0)).unwrap()).collect()
}

#[test]
fn it_flies_as_today() {
    let Some(all) = today::lines("shipFlown.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (mut worst, mut wrong) = (0f64, Vec::new());
    for run in 0..2 {
        fly(run, 9000, |beat, b, _| {
            if beat % 20 != 19 {
                return;
            }
            let line = &all[run * 450 + beat / 20];
            let pairs = [("at", b.at.to_vec()), ("v", b.v.to_vec()), ("q", b.q.to_vec()), ("w", b.w.to_vec()), ("felt", b.felt.unwrap_or([0.0; 3]).to_vec()), ("drove", b.drove.to_vec())];
            let ones = [("drive", b.drive), ("ahead", b.ahead), ("pods", b.pods.at)];
            let mut off = ones.iter().map(|(k, v)| (line[*k].as_f64().unwrap() - v).abs()).fold(0f64, f64::max);
            for (k, ours) in &pairs {
                off = reals(line, k).iter().zip(ours).map(|(a, b)| (a - b).abs() / a.abs().max(1.0)).fold(off, f64::max);
            }
            let same = [("asleep", b.asleep), ("touching", b.touching), ("flies", b.flies)].iter().all(|(k, v)| line[*k].as_bool().unwrap() == *v);
            worst = worst.max(off);
            if (off > 0.0 || !same) && wrong.len() < 4 {
                wrong.push(format!("run {run}, beat {beat}: {off:e} off, {b:?}\n   today {line}"));
            }
        });
    }
    println!("900 moments of it: {worst:e} off at the most");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The views from it (`shipViews.jsonl`) over the first 3600 beats of the plain flight: the one from outside and the one from the seat following
/// it, the one from outside coming back behind it, free view held, tapped and moved by the same seeded chance; every tenth beat.
#[test]
fn its_views_follow_as_today() {
    use base::sums::{cos, sin};
    use sim::views::{CHASE, COCKPIT, Follow, LOOK_AHEAD, eye_turn, followed, orbit_back, round_and_down, ways_in, zoom_by, zoom_step};
    let Some(all) = today::lines("shipViews.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (mut random, dt) = (Stream::new(13, 2), 1.0 / 120.0);
    let (mut chase, mut cockpit): (Option<Follow>, Option<Follow>) = (None, None);
    let (mut orbit, mut look, mut zoom, mut idle, mut down, mut right) = ([0.9, 0.4], LOOK_AHEAD, 0.0, 0.0, false, false);
    let (mut worst, mut wrong) = (0f64, Vec::new());
    fly(0, 3600, |beat, b, gravity| {
        if beat % 45 == 0 {
            (down, right) = (random.share() < 0.35, random.share() < 0.3);
        }
        if beat % 400 == 0 {
            (orbit, idle) = ([random.share() * 6.0 - 3.0, random.share() - 0.3], 0.0);
        }
        idle += dt;
        look = look.step(down && beat % 900 > 60, dt, beat % 1000 == 500);
        if look.free() {
            look = look.moved([random.share() * 30.0 - 15.0, random.share() * 30.0 - 15.0], 0.004 / zoom_by(zoom));
        }
        zoom = zoom_step(zoom, look.free() && right, dt);
        let [_, _, nose] = ways_in(b.q);
        orbit = orbit_back(orbit, b.v[0] * nose[0] + b.v[1] * nose[1] + b.v[2] * nose[2], idle, dt);
        let c = followed(chase.as_ref(), b, round_and_down(orbit[0], orbit[1]), gravity, dt, &CHASE, 0.8);
        let s = followed(cockpit.as_ref(), b, [1.0, 0.0, 0.0, 0.0], gravity, dt, &COCKPIT, 1.0);
        (chase, cockpit) = (Some(c), Some(s));
        let [port, up, nose] = ways_in(s.q);
        let along = |[x, y, z]: [f64; 3]| [0, 1, 2].map(|k| port[k] * x + up[k] * y + nose[k] * z);
        let (hy, hp) = (look.yaw, look.pitch);
        let turn = eye_turn(along([-sin(hy) * cos(hp), -sin(hp), cos(hy) * cos(hp)]), along([-cos(hy), 0.0, -sin(hy)]));
        if beat % 10 != 9 {
            return;
        }
        let line = &all[beat / 10];
        let flag = |v: bool| f64::from(u8::from(v));
        let ours = [("chase", [&c.q[..], &c.shove[..]].concat()), ("cockpit", [&s.q[..], &s.shove[..]].concat()), ("orbit", orbit.to_vec()), ("look", vec![look.yaw, look.pitch, flag(look.on), flag(look.back), zoom]), ("turn", turn.to_vec())];
        for (k, ours) in &ours {
            for (i, (a, b)) in reals(line, k).iter().zip(ours).enumerate() {
                let off = (a - b).abs();
                worst = worst.max(off);
                if off > 1e-9 && wrong.len() < 6 {
                    wrong.push(format!("beat {beat}, {k}[{i}]: today {a}, ours {b}"));
                }
            }
        }
    });
    println!("360 moments of its views: {worst:e} off at the most");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Kept from its planet's middle (`shipAloft.jsonl`): 3000 beats high over a world that turns, with an air and a moon about, then over a small
/// rock of a moon with its own shape, come down on; each twentieth moment, its orbit, and at each run's end it back on the chart and carried.
#[test]
fn high_up_it_flies_as_today() {
    use base::sums::length;
    use sim::aloft::{Other, Pull, Space, aloft_of, apses_of, carried, chart_of, flown_aloft};
    use sim::ship::{V3, Way, round_up};
    let Some(all) = today::lines("shipAloft.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let unit = |a: V3| a.map(|c| c / length(a));
    let frame = |up: V3| {
        let x = unit(cross([0.0, 0.0, 1.0], up));
        [x, up, cross(x, up)]
    };
    let (air, shape) = (|altitude: f64| 2000.0 + altitude * 0.01, |way: V3| 5000.0 * (1.0 + (0.02 * way[0] * way[1]) / (way[0] * way[0] + way[1] * way[1] + way[2] * way[2])));
    let moon = [1e6, 4e6, 2e6];
    let (bodies, pulls) = ([Other { at: moon, radius: 2e5, v: Some([10.0, 0.0, -5.0]) }], [Pull { at: moon, mu: 1e12 }]);
    let high = Space { sea: Some(0.0), air: Some(&air), top: Some(80000.0), fastest: Some(9000.0), closes: Some(300.0), still: Some([3.0, 0.0, 1.0]), bodies: &bodies, drift: Some([20.0, 5.0, 0.0]), own: Some(0.9), pulls: &pulls, ..Space::plain(3.7, 3.4e6, [0.0, 7e-5, 0.0]) };
    let rock = Space { top: Some(0.0), shape: Some(&shape), ..Space::plain(0.05, 5000.0, [0.0; 3]) };
    let (mut worst, mut wrong) = (0f64, Vec::new());
    let mut held = |line: &serde_json::Value, ours: [&[f64]; 5], flags: [bool; 2], ahead: f64, at: String| {
        let reals = |k: &str| line[k].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
        let mut off = (line["ahead"].as_f64().unwrap() - ahead).abs();
        for (k, ours) in ["p", "v", "q", "w", "apses"].iter().zip(ours) {
            off = reals(k).iter().zip(ours).map(|(a, b)| (a - b).abs() / a.abs().max(1.0)).fold(off, f64::max);
        }
        worst = worst.max(off);
        if (off > 0.0 || [line["asleep"].as_bool().unwrap(), line["touching"].as_bool().unwrap()] != flags) && wrong.len() < 4 {
            wrong.push(format!("{at}: {off:e} off, ours {ours:?}\n   today {line}"));
        }
    };
    for (run, world) in [high, rock].iter().enumerate() {
        let mut random = Stream::new(8, 11 + run as u32);
        let up = unit([0.3, 0.8, 0.52]);
        let (at, v, pods) = if run == 0 { ([0.0, 120_000.0, 0.0], [200.0, 0.0, 900.0], 1.0) } else { ([0.0, 40.0, 0.0], [0.5, 0.0, 1.0], 0.0) };
        let mut b = Body { at, v, q: round_up(0.3), on: true, drive: 1.0, asleep: false, touching: false, flies: run == 0, pods: Way { at: pods, speed: 0.0 }, ..Body::parked([0.0; 3], 0.0) };
        let mut a = aloft_of(&b, up, &frame(up), world.radius);
        let mut ask = Ask::default();
        for beat in 0..3000usize {
            if beat % 60 == 0 {
                let mut r = || random.share() * 2.0 - 1.0;
                let (throttle, strafe) = (r(), r() * 0.5);
                let lift = if run == 1 && beat > 300 { -0.6 } else { r() };
                ask = Ask { throttle, strafe, lift, yaw: r() * 0.6, pitch: r() * 0.6, roll: r() * 0.6 };
            }
            (b, a) = flown_aloft(&b, &a, &ask, world, &frame, 1.0 / 120.0, &FLIGHT.stiff());
            if beat % 20 == 19 {
                let [apo, peri] = apses_of(a.p, a.v, world.gravity, world.radius);
                held(&all[run * 151 + beat / 20], [&a.p, &a.v, &a.q, &a.w, &[if apo.is_finite() { apo } else { -1.0 }, peri]], [b.asleep, b.touching], b.ahead, format!("run {run}, beat {beat}"));
            }
        }
        let back = chart_of(&b, &a, [12.0, -7.0], &frame(unit(a.p)), world.radius);
        let moved = carried(&back, [3.0, 4.0], 0.7);
        held(&all[run * 151 + 150], [&back.at, &back.v, &back.q, &moved.v, &[moved.q[0], moved.q[2]]], [false, false], 0.0, format!("run {run}, back on the chart"));
    }
    println!("302 moments of it: {worst:e} off at the most");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
