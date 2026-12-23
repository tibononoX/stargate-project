//! The cameras on foot and the eye's bob against today's (`rigged.jsonl`, `rigSpeeds.jsonl`: `tools/today/answers/rig.ts`): the same made-up walk,
//! the same asks by the same seeded chance. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used, clippy::approx_constant)]
use base::stream::Stream;
use sim::bob::{Bob, bob_eye, bobbed, head_from};
use sim::rig::speeds::{on_slope, shifted, speed_for, too_steep, wheeled};
use sim::rig::{Ask, RIG, Rig, View, Who, eye_for, rigged};
use today::Value;

const WAYS: [[f64; 2]; 6] = [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.6, -0.8], [-0.8, 0.6]];
/// A number of today's (what text has no word for by its name).
fn real(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| match v.as_str() {
        Some("Infinity") => f64::INFINITY,
        Some("-0") => -0.0,
        _ => panic!("{v}"),
    })
}
fn off(today: &Value, ours: &[f64]) -> f64 {
    today.as_array().unwrap().iter().zip(ours).map(|(t, o)| if real(t) == *o { 0.0 } else { (real(t) - o).abs() }).fold(0.0, f64::max)
}

#[test]
fn the_cameras_on_foot_are_todays() {
    let Some(all) = today::lines("rigged.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let s = RIG;
    let land = |x: f64, z: f64| 0.05 * x + 0.03 * z + if x > 4.0 { 1.5 } else { 0.0 } + 0.002 * x * z;
    let wall = |from: [f64; 3], way: [f64; 3], far: f64| if from[2] + way[2] * far > 12.0 { f64::max(0.1, far.min((12.0 - from[2]) / way[2])) } else { far };
    let mut random = Stream::new(99, 8);
    let mut who = Who { at: [0.0, land(0.0, 0.0), 0.0], ..Default::default() };
    let mut r = Rig::at(who.at, 0.3, &s);
    let (mut b, mut worst, mut wrong): (Option<Bob>, f64, Vec<(usize, f64)>) = (None, 0.0, Vec::new());
    for i in 0..3600usize {
        let dt = (0.5 + random.share()) / 60.0;
        if i % 60 == 0 {
            let speed = [0.0, 1.5, 3.8, 6.7][(random.share() * 4.0).floor() as usize];
            let way = WAYS[(random.share() * 6.0).floor() as usize];
            who = Who { v: [way[0] * speed, way[1] * speed], facing: 6.28 * random.share() - 3.14, sprints: speed > 6.0, crouches: random.share() < 0.15, ..who };
        }
        let hand = random.share() < 0.2;
        let turn = if hand && random.share() < 0.3 { 2.0 * random.share() - 1.0 } else { 0.0 };
        let way = if hand && random.share() < 0.3 { 2.0 * random.share() - 1.0 } else { 0.0 };
        let drag = if hand { [base::sums::round(40.0 * random.share() - 20.0), base::sums::round(20.0 * random.share() - 10.0)] } else { [0.0; 2] };
        let ask = Ask { turn, way, drag, view: View::ALL[i / 450 % 4], map: (2600..2800).contains(&i) };
        let (x, z) = (who.at[0] + who.v[0] * dt, who.at[2] + who.v[1] * dt);
        who.at = [x, land(x, z), z];
        let stops: sim::rig::Stops = if i >= 1800 { Some(&wall) } else { None };
        r = rigged(&r, &s, &who, &ask, &land, dt, stops);
        let eye = eye_for(&r, &s, &land, i % 50 < 5, stops);
        let head = [0.09 + 0.04 * random.share(), 0.02 * random.share() - 0.01, 1.68 + 0.3 * random.share() * random.share()];
        let next = bobbed(b.as_ref(), head, who.v != [0.0; 2], dt);
        let moved = bob_eye(eye, Some(&next), who.facing, 0.8);
        b = Some(next);
        if i % 5 == 4 {
            let line = &all[i / 5];
            let (t, e, m, tb) = (&line["r"], &line["eye"], &line["moved"], &line["b"]);
            let pairs = [
                (real(&t["yaw"]), r.yaw), (real(&t["pitch"]), r.pitch), (real(&t["yawTo"]), r.yaw_to), (real(&t["pitchTo"]), r.pitch_to), (real(&t["far"]), r.far), (real(&t["eyes"]), r.eyes),
                (real(&t["at"]["y"]), r.at[1]), (real(&t["alone"]), r.alone), (real(&t["low"]), r.low), (real(&t["aside"]), r.aside), (real(&t["long"]), r.long), (real(&t["map"]), r.map),
                (real(&e["x"]), eye.at[0]), (real(&e["y"]), eye.at[1]), (real(&e["z"]), eye.at[2]), (real(&e["pitch"]), eye.pitch), (real(&e["yaw"]), eye.yaw), (real(&line["wider"]), r.widened(&s)),
                (real(&m["x"]), moved.at[0]), (real(&m["y"]), moved.at[1]), (real(&m["z"]), moved.at[2]), (real(&m["pitch"]), moved.pitch), (real(&m["yaw"]), moved.yaw), (real(&m["roll"]), moved.roll),
                (real(&tb["on"]), next.on),
            ];
            let lists = [off(&t["jog"], &r.jog), off(&t["dash"], &r.dash), off(&t["side"], &r.side), off(&t["slack"], &r.slack), off(&tb["usual"], &next.usual), off(&tb["off"], &next.off)];
            let far = pairs.iter().map(|(t, o)| (t - o).abs()).chain(lists).chain([off(&line["head"], &head_from(eye.at, who.at, who.facing))]).fold(0.0, f64::max);
            worst = worst.max(far);
            if far > 1e-9 {
                wrong.push((i, far));
            }
        }
    }
    println!("{} of {} moments are not today's; the farthest off by {worst:e}", wrong.len(), all.len());
    assert!(wrong.is_empty(), "the first: {:?}", &wrong[..wrong.len().min(3)]);
}

#[test]
fn the_speeds_asked_for_are_todays() {
    let Some(all) = today::lines("rigSpeeds.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (s, mut worst) = (RIG.speeds, 0f64);
    for (k, line) in all[0]["speeds"].as_array().unwrap().iter().enumerate() {
        let (tilt, keys, grade) = (k as f64 / 32.0, 0.5 + k as f64 * 0.1, (k as f64 - 20.0) / 22.0);
        let mut now = [k as f64 * 0.1, 0.2];
        for _ in 0..5 {
            now = shifted(now, keys, &s, 1.0 / 60.0);
        }
        let inf = f64::INFINITY;
        let far = [
            off(&line["stick"], &[speed_for(&s, tilt, None, inf, false), speed_for(&s, tilt, None, 1.5, false), speed_for(&s, tilt, None, inf, true)]),
            off(&line["keys"], &[speed_for(&s, 0.0, Some(keys), inf, false), speed_for(&s, 0.0, Some(keys), 2.5, false)]),
            off(&line["slope"], &[on_slope(&s, 1.5, grade), on_slope(&s, 3.8, grade), on_slope(&s, 6.7, grade)]),
            off(&line["wheel"], &[wheeled(&s, keys, 0.25), wheeled(&s, keys, -0.25)]),
            off(&line["now"], &now),
        ];
        worst = far.into_iter().fold(worst, f64::max);
        let steep: Vec<bool> = line["steep"].as_array().unwrap().iter().map(|v| v.as_bool().unwrap()).collect();
        assert_eq!(steep, [too_steep(&s, grade, false), too_steep(&s, grade, true)], "too steep, at {grade}");
    }
    println!("the speeds' farthest off: {worst:e}");
    assert!(worst <= 1e-12);
}
