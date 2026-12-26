//! Flying low (docs/systems/flying-low.md; ticket 137), over made-up ground: bumps are not felt, hills are gone over with no jolt and never touched, straight on, turning
//! and speeding; beside it, today's flight in the web game, as measured when the ticket was opened. Woods are gone over as the land is, and climbed out of.
#![allow(clippy::unwrap_used)]
use std::cell::Cell;
use std::f64::consts::TAU;

use base::sums::length;
use sim::low::Standing;
use sim::ship::{Ask, Body, FLIGHT, Flight, STANDS, Way, World, flown};

const DT: f64 = 1.0 / 120.0;

/// Waves so high, m, so long, from and to, m, so many of them, laid any way.
fn waves(high: f64, long: [f64; 2], many: usize, seed: u32) -> impl Fn(f64, f64) -> f64 {
    let mut s = seed;
    let mut any = move || {
        s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(s) / 4_294_967_296.0
    };
    let all: Vec<[f64; 3]> = (0..many)
        .map(|_| {
            let k = TAU / (long[0] * (long[1] / long[0]).powf(any()));
            let way = any() * TAU;
            [k * way.cos(), k * way.sin(), any() * TAU]
        })
        .collect();
    let each = high / (many as f64 / 2.0).sqrt();
    move |x, z| each * all.iter().map(|[a, b, c]| (a * x + b * z + c).sin()).sum::<f64>()
}

/// What it is like over such ground, pressed down to it, for a minute: its up and down, m/s² (in the middle of all beats, one beat in a hundred, the most); the least height it
/// keeps, m, and the mean; how many looks at the land a beat.
#[derive(Debug)]
struct Ride {
    mean: f64,
    rough: f64,
    most: f64,
    least: f64,
    height: f64,
    looks: f64,
}
/// In flight, 9 m over the ground, going so fast.
fn begun(land: &dyn Fn(f64, f64) -> f64, speed: f64) -> Body {
    Body {
        at: [0.0, land(0.0, 0.0) + STANDS + 9.0, 0.0],
        v: [0.0, 0.0, speed],
        flies: true,
        on: true,
        drive: 1.0,
        pods: Way { at: 1.0, speed: 0.0 },
        asleep: false,
        touching: false,
        ..Body::parked([0.0; 3], 0.0)
    }
}
fn ride(land: &dyn Fn(f64, f64) -> f64, f: &Flight, speed: &dyn Fn(f64) -> f64, turn: &dyn Fn(f64) -> f64) -> Ride {
    over((land, None), f, speed, turn)
}
/// The same with what stands on it (`low::Standing`): the least height kept is over that then, where it stands.
fn over((land, stands): (&dyn Fn(f64, f64) -> f64, Option<Standing>), f: &Flight, speed: &dyn Fn(f64) -> f64, turn: &dyn Fn(f64) -> f64) -> Ride {
    let looks = Cell::new(0_u32);
    let radio = |x: f64, z: f64| {
        looks.set(looks.get() + 1);
        land(x, z)
    };
    let world = World { radio: Some(&radio), stands, ..World::plain(9.81, land) };
    let mut b = begun(land, speed(0.0));
    b.at[1] += stands.map_or(0.0, |s| (s([0.0; 2], [0.0; 2]) - land(0.0, 0.0)).max(0.0));
    let (mut pushes, mut least, mut height) = (Vec::new(), f64::INFINITY, 0.0);
    let beats = 60 * 120;
    for k in 0..beats {
        let t = f64::from(k) * DT;
        let was = b.v[1];
        let throttle = ((speed(t) - f.least) / (f.open.forward - f.least)).clamp(0.0, 1.0);
        b = flown(&b, &Ask { throttle, yaw: turn(t), lift: -0.5, ..Ask::default() }, &world, DT, f);
        if t > 5.0 {
            pushes.push(((b.v[1] - was) / DT).abs());
            let here = [b.at[0], b.at[2]];
            let over = b.height_over(land).min(stands.map_or(f64::INFINITY, |s| b.at[1] - STANDS - s(here, here)));
            least = least.min(over);
            height += over;
        }
    }
    pushes.sort_by(f64::total_cmp);
    let n = pushes.len();
    assert!(length(b.v).is_finite());
    Ride {
        mean: pushes.iter().sum::<f64>() / n as f64,
        rough: pushes[n * 99 / 100],
        most: pushes[n - 1],
        least,
        height: height / n as f64,
        looks: f64::from(looks.get()) / f64::from(beats),
    }
}

#[test]
fn low_over_rough_ground_it_does_not_jolt() {
    let (bumps, hills, small) = (waves(0.7, [10.0, 60.0], 24, 3), waves(25.0, [300.0, 1500.0], 14, 5), waves(12.0, [120.0, 500.0], 14, 9));
    let rolling = |x: f64, z: f64| hills(x, z) + bumps(x, z);
    let rough = |x: f64, z: f64| rolling(x, z) + small(x, z);
    let ridges = |x: f64, z: f64| 40.0 * (1.0 - (((z + 0.4 * x).rem_euclid(700.0)) - 350.0).abs() / 60.0).max(0.0);
    let lands: [(&str, &dyn Fn(f64, f64) -> f64); 4] = [("bumps of 1 m", &bumps), ("rolling hills", &rolling), ("rough hills", &rough), ("ridges", &ridges)];
    let speeds: [(&str, &dyn Fn(f64) -> f64); 3] = [("54 m/s", &|_| 54.0), ("200 m/s", &|_| 200.0), ("30 to 400 m/s", &|t| 215.0 - 185.0 * (t * 0.25).cos())];
    let turns: [(&str, &dyn Fn(f64) -> f64); 3] = [("straight on", &|_| 0.0), ("round", &|_| 0.25), ("from side to side", &|t| 0.5 * (t * 0.9).sin())];
    let (mut wrong, mut hilly) = (Vec::new(), [[0.0; 2]; 2]);
    for (land, g) in lands {
        for (fast, speed) in speeds {
            for (way, turn) in turns {
                let [now, was] = [FLIGHT, FLIGHT.stiff()].map(|f| ride(g, &f, speed, turn));
                let say = |r: &Ride| format!("{:.1} {:.0} {:.0}, {:.1} m at the least, {:.0} in the middle, {:.0} looks", r.mean, r.rough, r.most, r.least, r.height, r.looks);
                println!("{:<46} {:<62} today's {}", format!("{land}, {fast}, {way}:"), say(&now), say(&was));
                let flat = land.starts_with("bumps");
                if !flat {
                    hilly = [[hilly[0][0] + now.mean, hilly[0][1] + now.rough], [hilly[1][0] + was.mean, hilly[1][1] + was.rough]];
                }
                // (Over bumps 3 m/s² but one beat in a hundred; the ground never touched, nor come nearer to than today's comes.)
                if now.least < was.least.min(4.0).max(1.0) || flat && (now.mean > 0.8 || now.rough > 3.5) {
                    wrong.push(format!("{land}, {fast}, {way}"));
                }
            }
        }
    }
    println!("over all the hills, the mean of what each is like: {:.1?}, today's {:.1?}", hilly[0].map(|x| x / 27.0), hilly[1].map(|x| x / 27.0));
    assert!(wrong.is_empty(), "{wrong:?}");
    assert!(hilly[0][0] < 0.8 * hilly[1][0] && hilly[0][1] < 0.8 * hilly[1][1], "over hills it is gentler than today's");
}

/// Flight begun half a second before a rise of 20 m, which nothing had told of: over it, and not thrown far up.
#[test]
fn a_rise_seen_late_does_not_throw_it_up() {
    for ahead in [27.0, 54.0, 100.0] {
        let land = |_: f64, z: f64| 20.0 * ((z - ahead) / 4.0).clamp(0.0, 1.0);
        let world = World::plain(9.81, &land);
        let [now, was] = [FLIGHT, FLIGHT.stiff()].map(|f| {
            let mut b = begun(&land, 54.0);
            let (mut least, mut most) = (f64::INFINITY, 0.0_f64);
            for _ in 0..8 * 120 {
                b = flown(&b, &Ask { throttle: 0.051, lift: -0.5, ..Ask::default() }, &world, DT, &f);
                (least, most) = (least.min(b.height_over(&land)), most.max(b.at[1] - STANDS - 20.0));
            }
            [least, most]
        });
        println!("a rise of 20 m, {ahead} m ahead: {:.1} m at the least, {:.1} over it at the most; today's {:.1}, {:.1}", now[0], now[1], was[0], was[1]);
        assert!(now[0] > 1.0_f64.min(was[0]) && now[1] < 40.0, "{ahead} m ahead: {now:?}");
    }
}

/// Braked from 400 m/s to 30 over rims one behind another, each a little lower: none is hidden by the one before it.
#[test]
fn braked_hard_it_sees_each_rim() {
    let land = |_: f64, z: f64| {
        let k = (z / 75.0).round();
        (40.0 - 0.5 * k.rem_euclid(5.0)) * (1.0 - (z - 75.0 * k).abs() / 14.0).max(0.0)
    };
    let world = World::plain(9.81, &land);
    let [now, was] = [FLIGHT, FLIGHT.stiff()].map(|f| {
        let mut least = f64::INFINITY;
        for fast in 0..12 {
            let mut b = begun(&land, 400.0);
            b.at[1] += 60.0;
            for k in 0..30 * 120 {
                let throttle = if k < 360 + 7 * fast { 0.787 } else { 0.0 };
                b = flown(&b, &Ask { throttle, lift: if k < 360 { 0.0 } else { -1.0 }, ..Ask::default() }, &world, DT, &f);
                least = least.min(b.height_over(&land));
            }
        }
        least
    });
    println!("braked over rims: {now:.1} m at the least, today's {was:.1}");
    assert!(now > 3.0, "{now}");
}

/// A wood on that land, told as the game tells its own: a tree on so many of its cells of 5.6 m (`there`), each so high, from and to, m; the highest on each
/// square of 4 cells by 4, within 5 m of the line asked.
fn wood<'a>(land: &'a dyn Fn(f64, f64) -> f64, there: &'a dyn Fn(f64, f64) -> f64, [low, tall]: [f64; 2]) -> impl Fn([f64; 2], [f64; 2]) -> f64 + 'a {
    const CELL: f64 = 5.6;
    let any = |i: i64, j: i64| {
        let h = (i.wrapping_mul(374_761_393) + j.wrapping_mul(668_265_263)) as u32;
        let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        f64::from(h ^ (h >> 16)) / 4_294_967_296.0
    };
    let squares = std::cell::RefCell::new(std::collections::HashMap::new());
    let square = move |a: i64, b: i64| {
        *squares.borrow_mut().entry((a, b)).or_insert_with(|| {
            let trees = (0..16).map(|k| (4 * a + k % 4, 4 * b + k / 4)).map(|(i, j)| ((i as f64 + 0.5) * CELL, (j as f64 + 0.5) * CELL, any(i, j), any(j + 77, i + 13)));
            trees.filter(|(x, z, chance, _)| *chance < there(*x, *z)).map(|(x, z, _, high)| land(x, z) + low + (tall - low) * high).fold(f64::NEG_INFINITY, f64::max)
        })
    };
    move |from, to| {
        let n = ((to[0] - from[0]).hypot(to[1] - from[1]) / 12.0).ceil();
        let at = |v: f64| (v / (4.0 * CELL)).floor() as i64;
        let places = (0..=n as u32).map(|k| if n > 0.0 { f64::from(k) / n } else { 0.0 }).map(|s| [from[0] + (to[0] - from[0]) * s, from[1] + (to[1] - from[1]) * s]);
        places
            .flat_map(|[x, z]| [[-5.0, -5.0], [-5.0, 5.0], [5.0, -5.0], [5.0, 5.0]].map(|d| (at(x + d[0]), at(z + d[1]))))
            .map(|(a, b)| square(a, b))
            .fold(f64::NEG_INFINITY, f64::max)
    }
}

/// Pressed down over woods, thick or thin, their edges, lone trees, on flat land and hills: straight on never in a crown, weaving hard no deeper than its leaves,
/// and not much rougher than over hills with none.
#[test]
fn low_over_woods_it_keeps_over_their_crowns() {
    let flat = |_: f64, _: f64| 0.0;
    let hills = waves(25.0, [300.0, 1500.0], 14, 5);
    let steep = |x: f64, z: f64| 260.0 * (0.5 - 0.5 * ((z + 0.3 * x) / 420.0).cos());
    let lands: [(&str, &dyn Fn(f64, f64) -> f64); 3] = [("flat", &flat), ("hills", &hills), ("mountains", &steep)];
    type There = fn(f64, f64) -> f64;
    let woods: [(&str, There, [f64; 2]); 5] = [
        ("a thick wood", |_, _| 0.8, [12.0, 30.0]),
        ("woods and meadows", |x, z| if (z + 0.5 * x).rem_euclid(900.0) < 450.0 { 0.8 } else { 0.0 }, [12.0, 30.0]),
        ("a tall one's edges", |_, z| if z.rem_euclid(1400.0) < 700.0 { 0.8 } else { 0.0 }, [30.0, 45.0]),
        ("trees far apart", |_, _| 0.012, [10.0, 24.0]),
        ("a tree now and then", |_, _| 0.0015, [10.0, 24.0]),
    ];
    let speeds: [(&str, &dyn Fn(f64) -> f64); 4] =
        [("40 m/s", &|_| 40.0), ("200 m/s", &|_| 200.0), ("430 m/s", &|_| 430.0), ("30 to 400 m/s", &|t| 215.0 - 185.0 * (t * 0.25).cos())];
    let turns: [(&str, &dyn Fn(f64) -> f64); 2] = [("straight on", &|_| 0.0), ("from side to side", &|t| 0.5 * (t * 0.9).sin())];
    let mut wrong = Vec::new();
    for (land, g) in lands {
        for (fast, speed) in speeds {
            for (way, turn) in turns {
                let bare = ride(g, &FLIGHT, speed, turn);
                for (what, there, high) in woods {
                    let now = over((g, Some(&wood(g, &there, high))), &FLIGHT, speed, turn);
                    let say = |r: &Ride| format!("{:.1} {:.0} {:.0}, {:.1} m at the least, {:.0} in the middle", r.mean, r.rough, r.most, r.least, r.height);
                    println!("{:<66} {:<52} with none {}", format!("{land}, {what}, {fast}, {way}:"), say(&now), say(&bare));
                    if now.least < (if way == "straight on" { 2.0 } else { -3.0 }) || now.rough > 30.0_f64.max(2.0 * bare.rough) {
                        wrong.push(format!("{land}, {what}, {fast}, {way}: {:.1} m, {:.0}", now.least, now.rough));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Flight begun among the trunks of a wood 30 m high: it lifts out over the crowns in some seconds, by no jolt, and not far over them, whether it goes slowly or
/// its throttle is full; begun over them, it stays there; begun in the open, a wood that is told late (its trees still on their way) is climbed to by no more
/// than the crowns' own push.
#[test]
fn it_lifts_out_from_under_the_crowns_calmly() {
    let flat = |_: f64, _: f64| 0.0;
    let thick = |_: f64, _: f64| 0.8;
    let stands = wood(&flat, &thick, [18.0, 30.0]);
    let gone = |from: f64, throttle: f64, told_at: f64| {
        let ask = Ask { throttle, lift: -0.5, ..Ask::default() };
        // (Hovering forward, then into flight mode, its pods still in.)
        let mut b = Body { pods: Way::default(), ..begun(&flat, 5.0) };
        b.at[1] = STANDS + from;
        let (mut most, mut step, mut last, mut highest, mut out, mut lowest) = (0.0_f64, 0.0_f64, 0.0, 0.0_f64, f64::INFINITY, f64::INFINITY);
        for k in 0..12 * 120 {
            let t = f64::from(k) * DT;
            let world = World { stands: (t >= told_at).then_some(&stands as Standing), ..World::plain(9.81, &flat) };
            let was = b.v[1];
            b = flown(&b, &ask, &world, DT, &FLIGHT);
            let push = (b.v[1] - was) / DT;
            (most, step, last) = (most.max(push.abs()), step.max((push - last).abs()), push);
            (highest, lowest) = (highest.max(b.at[1] - STANDS), lowest.min(b.at[1] - STANDS));
            out = if b.at[1] - STANDS > 30.0 { out.min(t) } else { out };
        }
        println!(
            "from {from} m, throttle {throttle}, told at {told_at} s: out after {out:.1} s, {highest:.0} m up at the most, {lowest:.0} at the least, pushed by {most:.0} m/s² at the most, {step:.0} in one beat"
        );
        [out, highest, lowest, most, step]
    };
    for from in [2.0, 10.0, 20.0] {
        let [out, highest, _, most, step] = gone(from, 0.0, 0.0);
        assert!(out < 6.0 && highest < 50.0 && most < 18.0 && step < 8.0, "from among the trunks, {from} m up");
        let [out, highest, _, most, step] = gone(from, 1.0, 0.0);
        assert!(out < 4.0 && highest < 80.0 && most < 50.0 && step < 8.0, "from {from} m up, its throttle full");
    }
    let [_, highest, lowest, most, _] = gone(38.0, 0.0, 0.0);
    assert!(lowest > 32.0 && highest < 41.0 && most < 18.0, "from over the crowns");
    let [_, highest, _, most, _] = gone(9.0, 0.0, 3.0);
    assert!(highest < 50.0 && most < 20.0, "told late");
}

/// A tree at the foot of a long slope is gone over wherever it stands on its way, though the land at the slope's top is far higher.
#[test]
fn a_tree_at_the_foot_of_a_slope_is_not_forgotten() {
    for (fast, slope, tall) in [(430.0, 0.3, 20.0), (430.0, 0.45, 30.0), (300.0, 0.45, 20.0), (200.0, 0.45, 12.0)] {
        let land = |_: f64, z: f64| slope * z;
        for k in 0..16 {
            let tree = fast * (6.0 + 4.0 / 14.0 * f64::from(k) / 16.0);
            let square = (tree / 22.4_f64).floor();
            let stands = |a: [f64; 2], b: [f64; 2]| {
                let (from, to) = (((a[1].min(b[1]) - 5.0) / 22.4).floor(), ((a[1].max(b[1]) + 5.0) / 22.4).floor());
                if from <= square && square <= to { land(0.0, tree) + tall } else { f64::NEG_INFINITY }
            };
            let world = World { stands: Some(&stands), ..World::plain(9.81, &land) };
            let mut b = begun(&land, fast);
            let mut least = f64::INFINITY;
            let throttle = (fast - FLIGHT.least) / (FLIGHT.open.forward - FLIGHT.least);
            while b.at[2] < tree + 20.0 {
                b = flown(&b, &Ask { throttle, lift: -0.5, ..Ask::default() }, &world, DT, &FLIGHT);
                least = if (b.at[2] - tree).abs() < 5.0 { least.min(b.at[1] - STANDS - land(0.0, tree) - tall) } else { least };
            }
            assert!(least > 0.0, "{fast} m/s up {slope}, a tree {tall} m high {tree:.0} m on: {least:.1} m over it");
        }
    }
}

/// Its nose pressed down low over the ground, as flight begins or from high up, it is caught by its floor alone: never thrown up nor forward, however steep it points.
#[test]
fn its_nose_down_it_is_held_up_and_not_thrown() {
    let flat = |_: f64, _: f64| 0.0;
    let thick = |_: f64, _: f64| 0.8;
    let stands = wood(&flat, &thick, [18.0, 30.0]);
    for (what, stands, most) in [("bare", None, 10.0), ("woods", Some(&stands as Standing), 25.0)] {
        for down in [0.0, 0.6, 1.2] {
            // (Hovering 5 m up; flight, then its nose down for so long as its speed is asked for.)
            let mut b = Body { pods: Way::default(), v: [0.0; 3], ..begun(&flat, 0.0) };
            b.at[1] = STANDS + 5.0;
            let world = World { stands, ..World::plain(9.81, &flat) };
            let ([mut up, mut on, mut least], mut last) = ([0.0_f64, 0.0_f64, f64::INFINITY], [0.0; 2]);
            for k in 0..9 * 120 {
                let t = f64::from(k) * DT;
                let pitch = if (2.5..2.5 + down).contains(&t) { -1.0 } else { 0.0 };
                let was = b.v;
                b = flown(&b, &Ask { throttle: (0.25 * (t - 2.5)).clamp(0.0, 1.0), pitch, ..Ask::default() }, &world, DT, &FLIGHT);
                let push = [(b.v[1] - was[1]) / DT, (b.v[0].hypot(b.v[2]) - was[0].hypot(was[2])) / DT];
                (up, on) = (up.max(push[0].abs()), if k > 1 { on.max((push[1] - last[1]).abs()) } else { on });
                (least, last) = (least.min(b.at[1] - STANDS), push);
            }
            println!("nose down {down} s, {what}: pushed up or down by {up:.0} m/s² at the most, forward by {on:.1} more in one beat, {least:.1} m up at the least");
            assert!(up < most && on < 2.0 && least > 4.5, "nose down {down} s, {what}");
        }
    }
    for (from, degrees) in [(3200.0, 45.0_f64), (1200.0, 20.0), (1200.0, 80.0), (300.0, 20.0)] {
        let (half, (s, c)) = (0.5 * degrees.to_radians(), degrees.to_radians().sin_cos());
        let mut b = Body { at: [0.0, from, 0.0], v: [0.0, -500.0 * s, 500.0 * c], q: [half.cos(), half.sin(), 0.0, 0.0], ..begun(&flat, 500.0) };
        let (mut up, mut step, mut last, mut least) = (0.0_f64, 0.0_f64, 0.0, f64::INFINITY);
        for k in 0..30 * 120 {
            let was = b.v[1];
            b = flown(&b, &Ask { throttle: 0.5, ..Ask::default() }, &World { fastest: Some(700.0), ..World::plain(9.81, &flat) }, DT, &FLIGHT);
            let push = (b.v[1] - was) / DT;
            (up, step) = (up.max(push.abs()), if k > 0 { step.max((push - last).abs()) } else { step });
            (least, last) = (least.min(b.at[1] - STANDS), push);
        }
        println!("dived from {from} m at {degrees}°: {least:.1} m up at the least, pushed by {up:.0} m/s² at the most, {step:.0} more in one beat");
        assert!(least > 5.0 && up < 121.0 && step < 8.0, "dived from {from} m at {degrees}°");
    }
}
