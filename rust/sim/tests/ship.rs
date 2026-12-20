//! The puddle jumper's body against today's (`shipFlown.jsonl`, `tools/today/answers/ship.ts`): over the same made-up hills, parked, powered,
//! lifted, flown about by the same asks by the same seeded chance, put in flight mode and back, powered off in the air and again once landed;
//! 9000 beats of 1/120 s, twice: a plain world with a sea and an air, then Newton's on the chart with another body about. Where today's answers
//! are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use base::stream::Stream;
use sim::ship::{Ask, Body, FLIGHT, HANG, Near, World, chart_field, flown};

#[test]
fn it_flies_as_today() {
    let Some(all) = today::lines("shipFlown.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let hill = |u: f64| u / (1.0 + u * u);
    let ground = |x: f64, z: f64| 6.0 * hill(x * 0.02) + 4.0 * hill(z * 0.03 - 1.0) + 0.05 * x;
    let (air, radio, field) = (|altitude: f64| 300.0 + altitude * 0.5, |x: f64, z: f64| ground(x, z) + 1.0, chart_field(3.7, 3.4e6, [0.0, 7e-5, 1e-5]));
    let plain = World { sea: Some(-5.0), air: Some(&air), top: Some(100_000.0), fastest: Some(5000.0), ..World::plain(9.81, &ground) };
    let bodies = [Near { way: [0.0, 0.6, 0.8], height: 3000.0, goes: 2.0 }];
    let newton = World { radio: Some(&radio), field: Some(&field), bodies: &bodies, drift: Some([1.0, 0.5, 0.0]), closes: Some(40.0), still: Some([0.5, 0.0, 0.2]), ..World::plain(3.7, &ground) };
    let (mut worst, mut wrong) = (0f64, Vec::new());
    for (run, world) in [plain, newton].iter().enumerate() {
        let mut random = Stream::new(5, 3 + run as u32);
        // (Its height summed as today's answers sum it.)
        let mut b = Body { at: [0.0, ground(0.0, 0.0) + HANG + 0.03, 0.0], ..Body::parked([0.0; 3], 0.4) };
        let mut ask = Ask::default();
        for beat in 0..9000usize {
            if beat == 60 || beat == 6500 {
                b = b.powered(true);
            }
            if beat == 5000 {
                b = b.powered(false);
            }
            if beat == 1200 || beat == 7400 {
                b = b.flight_mode(true, world.ground, &FLIGHT);
            }
            if beat == 4000 {
                b = b.flight_mode(false, world.ground, &FLIGHT);
            }
            if beat % 60 == 0 {
                let mut r = || random.share() * 2.0 - 1.0;
                let (throttle, strafe) = (r(), r() * 0.5);
                let lift = if beat < 900 || (beat > 6500 && beat < 7200) { 1.0 } else { r() + 0.2 };
                ask = Ask { throttle, strafe, lift, yaw: r() * 0.6, pitch: r() * 0.6, roll: r() * 0.6 };
            }
            b = flown(&b, &ask, world, 1.0 / 120.0, &FLIGHT);
            if beat % 20 == 19 {
                let line = &all[run * 450 + beat / 20];
                let reals = |k: &str| line[k].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
                let pairs = [(reals("at"), b.at.to_vec()), (reals("v"), b.v.to_vec()), (reals("q"), b.q.to_vec()), (reals("w"), b.w.to_vec()), (reals("felt"), b.felt.to_vec()), (reals("drove"), b.drove.to_vec())];
                let ones = [("drive", b.drive), ("ahead", b.ahead), ("pods", b.pods.at)];
                let mut off = ones.iter().map(|(k, v)| (line[*k].as_f64().unwrap() - v).abs()).fold(0f64, f64::max);
                for (today, ours) in &pairs {
                    off = today.iter().zip(ours).map(|(a, b)| (a - b).abs() / a.abs().max(1.0)).fold(off, f64::max);
                }
                let same = [("asleep", b.asleep), ("touching", b.touching), ("flies", b.flies)].iter().all(|(k, v)| line[*k].as_bool().unwrap() == *v);
                worst = worst.max(off);
                if (off > 0.0 || !same) && wrong.len() < 2 {
                    wrong.push(format!("run {run}, beat {beat}: {off:e} off, {b:?}\n   today {line}"));
                }
            }
        }
    }
    println!("900 moments of it: {worst:e} off at the most");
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
            (b, a) = flown_aloft(&b, &a, &ask, world, &frame, 1.0 / 120.0, &FLIGHT);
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
