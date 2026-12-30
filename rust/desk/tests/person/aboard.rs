//! He walks in the jumper as it lies on a slope and as it flies (tickets 131 to 133): on the world the person's tests share, on the card.
use desk::boarding::parked_of;
use desk::flown::Flown;
use forms::jumper::told::{into_ship, out_of_ship};
use sim::beat::Asked;
use sim::ship::{STANDS, matrix_of, round_up, times};

use crate::common::shared::on_3000;

/// What the world is seen by: its pictures (each by its name, where PERSON_SHOTS says), and all of it waited for.
type Shot<'a> = &'a mut dyn FnMut(&mut Flown, &str);
fn long(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}
fn land(f: &mut Flown, x: f64, z: f64) -> f64 {
    f.land_at([x, z]).unwrap_or(f64::NAN)
}
/// Where his feet are in the jumper's own frame.
fn own(f: &Flown) -> Option<[f64; 3]> {
    f.walking.feet().map(|p| into_ship(&parked_of(&f.ship.as_ref().unwrap().flying.ship), p, false))
}
/// Turned to a place of the jumper's own frame, a step that way; how far off it, level.
fn goes(f: &mut Flown, to: [f64; 2], walks: bool, does: u8, throttle: f64) -> f64 {
    let p = parked_of(&f.ship.as_ref().unwrap().flying.ship);
    let feet = f.walking.feet().unwrap();
    let at = out_of_ship(&p, [to[0], into_ship(&p, feet, false)[1], to[1]]);
    let d = f.walking.own_way([at[0] - feet[0], at[1] - feet[1], at[2] - feet[2]]);
    f.step(&Asked { walks: true, foot: [0.0, if walks { -1.0 } else { 0.0 }], yaw: (-d[0]).atan2(-d[2]), pitch: 0.15, does, pace: 0, throttle, ..Asked::default() });
    d[0].hypot(d[2])
}
/// A beat sat in it.
fn sits(f: &mut Flown, throttle: f64, fly: [f64; 6]) {
    f.step(&Asked { walks: true, fly, throttle, ..Asked::default() });
}
/// The jumper lying on hillsides of some 5 and 15 degrees, its nose across the slope: up its ramp, along its cabin to its cockpit and out again, his
/// feet on its floor all along, no wall of it let through (ticket 131: it had neither floor nor walls there). Then flown at 100 m/s and turning, got up
/// from its seat, to its back and to the seat again: he goes with it, only his own steps move him in it (ticket 133: it slid away under him); and sat
/// in it banked and pitched 45 degrees he is as he sits in it level (ticket 132). Pictures for whoever asks: PERSON_SHOTS.
#[test]
fn he_walks_in_it_on_a_slope_and_as_it_flies() {
    let from = desk::start::From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [11.0, 12.0, 1.7, 0.0, 0.0], ..Default::default() };
    on_3000(from, [640, 360], |card, pool, f, scene| {
        // (A picture by its name; with none, all of it waited for.)
        let mut shot = |f: &mut Flown, name: &str| {
            if name.is_empty() {
                return f.settled(card, pool, scene).expect("settled");
            }
            let Ok(to) = std::env::var("PERSON_SHOTS") else { return };
            for _ in 0..4 {
                f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
            }
            let mut encoder = card.device.create_command_encoder(&Default::default());
            scene.draw(&card.queue, &mut encoder, None, None);
            card.queue.submit([encoder.finish()]);
            std::fs::write(format!("{to}/{name}.rgba"), draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read")).expect("written");
        };
        shot(f, "");
        f.step(&Asked { walks: true, ..Asked::default() });
        for wanted in [5.0, 15.0] {
            laid_on(f, wanted, &mut shot);
            through_it(f, wanted, &mut shot);
        }
        drawn_evenly(f);
        walked_in_flight(f, &mut shot);
        sat_in_flight(f, &mut shot);
        used_out_in_space(f);
        left_falling(f, &mut |f: &mut Flown| f.frame(card, pool, scene, 1.0 / 60.0).map(|_| ()).expect("a frame"));
        left_in_orbit(f, pool, &mut |f: &mut Flown| f.frame(card, pool, scene, 1.0 / 60.0).map(|_| ()).expect("a frame"));
    });
}
/// How far off the slope asked a place's is, uneven ground counted against it, and its slope each way.
fn slope(f: &mut Flown, wanted: f64, x: f64, z: f64) -> (f64, f64, f64) {
    let h = [[7.0, 0.0], [-7.0, 0.0], [0.0, 7.0], [0.0, -7.0], [0.0, 0.0], [4.0, 4.0], [-4.0, -4.0]].map(|d: [f64; 2]| land(f, x + d[0], z + d[1]));
    let (gx, gz) = ((h[0] - h[1]) / 14.0, (h[2] - h[3]) / 14.0);
    let uneven = (h[0] + h[1] - 2.0 * h[4]).abs() + (h[2] + h[3] - 2.0 * h[4]).abs() + (h[5] - h[4] - 4.0 * (gx + gz)).abs() + (h[6] - h[4] + 4.0 * (gx + gz)).abs();
    ((gx.hypot(gz).atan().to_degrees() - wanted).abs() + 3.0 * uneven, gx, gz)
}
/// The jumper laid, asleep, on a hillside so steep and even under all of it, the nearest to the gate.
fn laid_on(f: &mut Flown, wanted: f64, shot: Shot) {
    let (r, chart) = (f.over.radius(), f.over.under.chart);
    let mut best = (f64::INFINITY, [0.0; 2]);
    for k in 0..3000 {
        let (far, a) = (30.0 + 0.09 * f64::from(k), f64::from(k) * 2.399);
        let (x, z) = (far * a.cos(), far * a.sin());
        let off = slope(f, wanted, x, z).0;
        if off < best.0 {
            best = (off, [x, z]);
        }
    }
    // (Its land there made as finely as one stands on it, then measured again.)
    let [x, z] = best.1;
    (f.at.up, f.at.y) = (chart.way([x, z], r), land(f, x, z) + 1.7);
    f.walking.stood();
    shot(f, "");
    let (_, gx, gz) = slope(f, wanted, x, z);
    let steep = gx.hypot(gz).atan();
    // (Its nose halfway between up the slope and along it, so that it is pitched and rolled; laid on it, asleep, its belly just clear.)
    let yaw = gx.atan2(gz) + 0.8;
    let l = gx.hypot(gz).max(1e-9);
    let s = (steep / 2.0).sin();
    let q = times([(steep / 2.0).cos(), -gz / l * s, 0.0, gx / l * s], round_up(yaw));
    let m = matrix_of(q);
    let up = [m[3], m[4], m[5]];
    let ground = land(f, x, z) + 0.12;
    let b = &mut f.ship.as_mut().unwrap().flying.ship;
    *b = sim::ship::Body::parked([x, ground, z], 0.0);
    (b.at, b.q) = ([x + up[0] * STANDS, ground + up[1] * STANDS, z + up[2] * STANDS], q);
    println!("{wanted} degrees asked: {:.1} at {x:.0}, {z:.0}, its up {up:?} against the land's {:?}", steep.to_degrees(), [-gx, 1.0, -gz]);
    assert!(((-gx * up[0] - gz * up[2] + up[1]) / (1.0 + gx * gx + gz * gz).sqrt()) > 0.999, "laid as the land lies");
}
/// Its ramp down, up it, along its cabin to its cockpit, about in it, and out again.
fn through_it(f: &mut Flown, wanted: f64, shot: Shot) {
    let (r, chart) = (f.over.radius(), f.over.under.chart);
    // (He, behind it, looking at it.)
    let p = parked_of(&f.ship.as_ref().unwrap().flying.ship);
    let [hx, _, hz] = out_of_ship(&p, [0.0, 0.0, -sim::ship::LONG / 2.0 - 5.0]);
    let there = land(f, hx, hz);
    (f.at.up, f.at.y, f.at.roll) = (chart.way([hx, hz], r), there + 1.7, 0.0);
    f.walking.stood();
    f.step(&Asked { walks: true, ..Asked::default() });
    // (Its ramp down, anew where it was: it rests on the ground it is let down on.)
    for _ in 0..if wanted == 5.0 { 1 } else { 2 } {
        let b = f.ship.as_ref().unwrap().flying.ship;
        f.boarding.as_mut().unwrap().ramp(&b);
        for _ in 0..450 {
            goes(f, [0.0, 0.0], false, 0, 0.0);
        }
    }
    // (In to the cockpit, back out.)
    let (mut off, mut aside, mut inside, mut most, mut leapt) = (0.0_f64, 0.0_f64, 0, f64::NEG_INFINITY, 0.0_f64);
    let mut last = own(f).unwrap();
    for (to, beats) in [([0.0, 1.0], 1400), ([0.9, -1.0], 300), ([-1.4, -1.4], 300), ([0.0, -2.4], 300), ([0.0, -9.5], 1400)] {
        for _ in 0..beats {
            if goes(f, to, true, 0, 0.0) < 0.1 {
                break;
            }
            let at = own(f).unwrap();
            let by = long([at[0] - last[0], at[1] - last[1], at[2] - last[2]]);
            if by > leapt.max(0.05) {
                println!("  {by:.3} m in a beat, from {last:?} to {at:?}");
            }
            leapt = leapt.max(by);
            (last, most) = (at, most.max(at[2]));
            if (-2.6..1.0).contains(&at[2]) && f.walking.is_aboard() {
                inside += 1;
                off = off.max((at[1] - STANDS - forms::jumper::cabin::floor()).abs());
                aside = aside.max(at[0].abs());
            }
        }
        if to == [0.0, 1.0] {
            shot(f, &format!("slope_{wanted}_cockpit"));
        }
    }
    let feet = f.walking.feet().unwrap();
    let over = feet[1] - land(f, feet[0], feet[2]);
    println!("  in it {inside} beats, as far as {most:.2} m along it, his feet {off:.3} m off its floor at most, {aside:.2} m from its middle at most, {leapt:.3} m in a beat at most; out again {over:.3} m over the land, aboard {}", f.walking.is_aboard());
    assert!(inside > 300 && most > 0.8, "all along its cabin: {inside} beats, to {most:.2} m");
    assert!(off < 0.05, "his feet on its floor: {off:.3} m off it");
    assert!(aside < 1.2, "its walls hold him: {aside:.2} m from its middle");
    assert!(leapt < 0.35, "nothing of him jumps: {leapt:.3} m in a beat");
    assert!(!f.walking.is_aboard() && over.abs() < 0.3, "out on the land again: {over:.3} m over it, {last:?}");
}
/// Got up from its seat as it flies fast, turned and rolled meanwhile: walked to its back and to its front.
fn walked_in_flight(f: &mut Flown, shot: Shot) {
    // (Sat in it high up, at 100 m/s.)
    let b = &mut f.ship.as_mut().unwrap().flying.ship;
    let yaw = 0.4_f64;
    *b = sim::ship::Body { on: true, flies: true, drive: 1.0, asleep: false, touching: false, v: [100.0 * yaw.sin(), 0.0, 100.0 * yaw.cos()], ..sim::ship::Body::parked([0.0, b.at[1] + 700.0, 0.0], yaw) };
    f.sit();
    for _ in 0..240 {
        sits(f, 0.35, [0.0; 6]);
    }
    f.step(&Asked { walks: true, throttle: 0.35, does: sim::beat::LEAVE, ..Asked::default() });
    let speed = |f: &Flown| long(f.ship.as_ref().unwrap().flying.ship.v);
    let mut last = own(f).unwrap();
    println!("up from its seat at {:.0} m/s, {last:?} in it", speed(f));
    let (mut leapt, mut off, mut turned) = (0.0_f64, 0.0_f64, 0.0_f64);
    for (to, beats) in [([0.0, -2.0], 700), ([0.0, 1.0], 700)] {
        for _ in 0..beats {
            // (Turned and rolled meanwhile, by whatever hand.)
            f.ship.as_mut().unwrap().flying.ship.w = [0.1, 0.35, 0.25];
            let left = goes(f, to, true, 0, 0.35);
            let at = own(f).unwrap();
            leapt = leapt.max(long([at[0] - last[0], at[1] - last[1], at[2] - last[2]]));
            off = off.max((at[1] - STANDS - forms::jumper::cabin::floor()).abs());
            last = at;
            turned = turned.max(1.0 - matrix_of(f.ship.as_ref().unwrap().flying.ship.q)[4]);
            if left < 0.1 {
                break;
            }
        }
        shot(f, if to[1] < 0.0 { "flown_back" } else { "flown_front" });
        println!("  at {:.0} m/s, {last:?} in it", speed(f));
        assert!((last[2] - to[1]).abs() < 0.3 && last[0].abs() < 0.6, "walked there in it: {last:?}");
    }
    println!("flown: {leapt:.4} m in it in a beat at most, {off:.3} m off its floor, its up's own up down to {:.2}", 1.0 - turned);
    assert!(leapt < 0.05 && off < 0.05 && turned > 0.3, "only his steps move him in it");
}
/// Sat in it again as it flies; then banked, pitched and both: as he sits in it level.
fn sat_in_flight(f: &mut Flown, shot: Shot) {
    let (r, mut sat) = (f.over.radius(), false);
    // (The use key on the pilot's seat, till he is set down into it.)
    let spot = sim::craft::Craft::Jumper.seats()[sim::seated::pilot_of(sim::craft::Craft::Jumper)].spot;
    let seat: [f64; 3] = core::array::from_fn(|k| 0.5 * (spot.lo[k] + spot.hi[k]));
    let head_in = |f: &Flown| {
        let b = f.ship.as_ref().unwrap().flying.ship;
        into_ship(&parked_of(&b), f.walking.person.as_ref().unwrap().head(sim::bob::EYES).unwrap(), false)
    };
    for k in 0..600 {
        if sat {
            break;
        }
        let p = parked_of(&f.ship.as_ref().unwrap().flying.ship);
        let [x, z] = f.over.under.chart.flat(f.at.up, r);
        let at = out_of_ship(&p, seat);
        let d = f.walking.own_way([at[0] - x, at[1] - f.at.y, at[2] - z]);
        let far = d[0].hypot(d[2]);
        f.step(&Asked { walks: true, foot: [0.0, if far > 1.0 { -1.0 } else { 0.0 }], yaw: (-d[0]).atan2(-d[2]), pitch: (-d[1]).atan2(far), does: if k % 20 == 10 { sim::beat::USE } else { 0 }, pace: 0, throttle: 0.35, ..Asked::default() });
        sat = f.boarding.as_ref().unwrap().sitting.is_some();
    }
    assert!(sat, "sits down in it as it flies");
    for _ in 0..120 {
        sits(f, 0.35, [0.0; 6]);
    }
    assert!(f.seated);
    // (Level, then banked, pitched: where his head is in it.)
    let mut heads = Vec::new();
    for (name, turn) in [("level", [0.0, 0.0]), ("banked", [0.0, 45f64]), ("pitched", [-45.0, 0.0]), ("both", [30.0, -45.0])] {
        let [a, c] = turn.map(|d| d.to_radians() / 2.0);
        for _ in 0..3 {
            let b = &mut f.ship.as_mut().unwrap().flying.ship;
            (b.q, b.w) = (times(times(round_up(0.4), [a.cos(), a.sin(), 0.0, 0.0]), [c.cos(), 0.0, 0.0, c.sin()]), [0.0; 3]);
            sits(f, 0.35, [0.0; 6]);
        }
        let eye = f.walking.person.as_ref().unwrap().head(sim::bob::EYES).unwrap();
        let [x, z] = f.over.under.chart.flat(f.at.up, r);
        heads.push(head_in(f));
        println!("{name}: his eyes {:?} in it, the view {:.3} m from them", heads.last().unwrap(), long([x - eye[0], f.at.y - eye[1], z - eye[2]]));
        assert!(long([x - eye[0], f.at.y - eye[1], z - eye[2]]) < 0.05, "{name}: the view from his eyes");
        shot(f, &format!("sat_{name}"));
    }
    assert!(heads.iter().all(|h| long([h[0] - heads[0][0], h[1] - heads[0][1], h[2] - heads[0][2]]) < 1e-3), "sat as he sits level: {heads:?}");
}
/// Out in space at 400 km/s, its chart laid anew under it every beat (at 200, every other: never as the key was pressed), he uses what he looks at in it as he does on the ground: every press sits him down, none meets
/// nothing (the owner, 2026-12-27: "the "clicking spots" … seems to be far behind, rendering it not working").
fn used_out_in_space(f: &mut Flown) {
    let (r, up) = (f.over.radius(), f.at.up);
    let on = f.over.under.chart.frame(up)[0];
    let flying = &mut f.ship.as_mut().unwrap().flying;
    (flying.ship.flies, flying.orbits, flying.space) = (false, true, Some((1.0e6, None)));
    flying.aloft = Some(sim::aloft::Aloft { p: up.map(|c| c * (r + 2.0e6)), v: on.map(|c| c * 4.0e5), q: [1.0, 0.0, 0.0, 0.0], w: [0.0; 3] });
    for _ in 0..10 {
        sits(f, 0.0, [0.0; 6]);
    }
    f.step(&Asked { walks: true, does: sim::beat::LEAVE, ..Asked::default() });
    assert!(!f.seated && f.walking.is_aboard());
    let looks = |f: &mut Flown, [yaw, pitch]: [f64; 2], does: u8| f.step(&Asked { walks: true, yaw, pitch, does, ..Asked::default() });
    let names: Vec<&str> = sim::craft::Craft::Jumper.seats().iter().map(|p| p.name).collect();
    let seat = (0..72).find_map(|k| {
        let to = [f64::from(k % 24) * 15f64.to_radians(), 0.2 + 0.25 * f64::from(k / 24)];
        looks(f, to, 0);
        f.use_says().filter(|s| names.contains(s)).map(|s| (to, s))
    });
    let (mut to, name) = seat.expect("a seat to look at round him");
    // (That is its edge, seen as his head still comes round: once it has, the middle of it, across, then up and down.)
    for axis in [0, 1] {
        for _ in 0..60 {
            looks(f, to, 0);
        }
        let hits: Vec<f64> = (-12..=12).map(|k| to[axis] + f64::from(k) * 2f64.to_radians()).filter(|a| {
            let mut at = to;
            at[axis] = *a;
            looks(f, at, 0);
            f.use_says() == Some(name)
        }).collect();
        assert!(!hits.is_empty(), "{name}: still there to look at");
        to[axis] = hits.iter().sum::<f64>() / hits.len() as f64;
    }
    let (mut sat, mut laid) = (0, 0);
    for _ in 0..30 {
        let was = f.over.under.chart;
        looks(f, to, sim::beat::USE);
        laid += usize::from(f.over.under.chart != was);
        sat += usize::from(f.boarding.as_mut().unwrap().sitting.take().is_some());
        looks(f, to, 0);
    }
    println!("out in space at {:.0} km/s: {sat} of 30 presses sit him down, the chart laid anew under {laid} of them", f.ship.as_ref().unwrap().speed(r) / 1e3);
    assert!(sat == 30 && laid > 20, "{sat} {laid}");
}
/// Up from its seat as it falls round its world, nobody at its controls: he is in it still, however fast it falls (the owner's play-through, 2026-12-27: he was left behind in
/// space, the jumper gone on).
fn left_falling(f: &mut Flown, frame: &mut dyn FnMut(&mut Flown)) {
    let (r, up) = (f.over.radius(), f.at.up);
    let on = f.over.under.chart.frame(up)[0];
    for falls in [0.0, 60.0, 200.0, 700.0, 3000.0] {
        f.sit();
        let flying = &mut f.ship.as_mut().unwrap().flying;
        (flying.ship.flies, flying.orbits, flying.space) = (false, true, Some((1.0e6, None)));
        flying.aloft = Some(sim::aloft::Aloft { p: up.map(|c| c * (r + 4.0e5)), v: [0, 1, 2].map(|k| on[k] * 300.0 - up[k] * falls), q: [1.0, 0.0, 0.0, 0.0], w: [0.0; 3] });
        for _ in 0..10 {
            sits(f, 0.0, [0.0; 6]);
        }
        f.step(&Asked { walks: true, does: sim::beat::LEAVE, ..Asked::default() });
        let mut from = own(f).unwrap();
        let mut off = 0.0_f64;
        for k in 0..600 {
            f.step(&Asked { walks: true, ..Asked::default() });
            if k % 2 == 1 {
                frame(f);
            }
            assert!(f.walking.is_aboard(), "falling at {falls} m/s, left behind after {k} beats");
            let at = own(f).unwrap();
            // (Up from it, he finds his feet first.)
            from = if k < 60 { at } else { from };
            off = off.max(long([0, 1, 2].map(|i| at[i] - from[i])));
        }
        println!("up from its seat as it falls at {falls} m/s, {:.0} m/s at the end: {off:.3} m from where he stood in it", f.ship.as_ref().unwrap().speed(r));
        assert!(off < 0.01, "{off}");
    }
}
/// The game left in orbit at its controls, started again: one is in the seat, however high (the first try of 0.1.0, 2026-12-30: over 169 km one was put
/// outside it, the free camera having no ground there); it stays where it was till its loading screen goes, which is soon; then it flies on.
fn left_in_orbit(f: &mut Flown, pool: &base::jobs::Pool, frame: &mut dyn FnMut(&mut Flown)) {
    use desk::resume::{Jumper, Resume};
    let (r, up) = (f.over.radius(), f.at.up);
    for high in [100.0e3, 0.06 * r] {
        // (The chart there now: flown on from the height before, another was laid.)
        let chart = f.over.under.chart;
        let [x, z] = chart.flat(up, r);
        let j = Jumper { id: f.ship.as_ref().unwrap().id, up, chart, at: [x, high, z], q: round_up(0.4), on: true, flies: true, stands: false };
        let eye = [up[0], up[1], up[2], high, 0.0, 0.0];
        let left = Resume { world: "3000".into(), gate: None, eye, clock: None, held: None, walks: true, view: 3, jumper: Some(j), seated: true, chased: None, shown: None, panel: false };
        // (As a run starts: the eye where it was, flying free, nobody aboard.)
        (f.seated, f.walks, f.boarding) = (false, false, None);
        f.at = world::moment::At { up, y: high, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        left.stood(f);
        assert!(f.seated && f.walks, "at {high} m: in the seat it was left from");
        f.settle_anew(pool);
        // (From its world's middle: its chart may be laid anew under it, so high.)
        let place = |f: &Flown| {
            let at = f.ship.as_ref().unwrap().flying.ship.at;
            f.over.under.chart.way([at[0], at[2]], r).map(|c| c * (r + at[1]))
        };
        let off = |a: [f64; 3], b: [f64; 3]| long([0, 1, 2].map(|k| a[k] - b[k]));
        let (was, from) = (place(f), std::time::Instant::now());
        while f.loading().is_some() {
            sits(f, 1.0, [0.0; 6]);
            assert!(off(place(f), was) < 1e-3, "at {high} m: {} m on, and it waits for its world", off(place(f), was));
            frame(f);
            assert!(from.elapsed().as_secs() < 60, "at {high} m: its loading screen stays");
        }
        println!("left at {:.0} km, its loading screen gone after {:.1} s", high / 1e3, from.elapsed().as_secs_f64());
        for _ in 0..240 {
            sits(f, 1.0, [0.0; 6]);
        }
        assert!(f.seated && f.ship.as_ref().unwrap().speed(r) > 20.0 && off(place(f), was) > 20.0, "at {high} m: it flies on");
    }
}
/// Flown fast, the places it is drawn at are as far apart as the time between its frames, whatever their rate (ticket 136), and its pilot's eye with it.
fn drawn_evenly(f: &mut Flown) {
    f.ship.as_mut().unwrap().flying.ship = sim::ship::Body { on: true, flies: true, drive: 1.0, asleep: false, touching: false, v: [0.0, 0.0, 100.0], ..sim::ship::Body::parked([0.0, 900.0, 0.0], 0.0) };
    f.sit();
    let (r, mut hands) = (f.over.radius(), desk::controls::Held::default());
    for rate in [60.0, 75.0, 144.0] {
        let (mut was, mut worst, mut aside): (Option<[[f64; 3]; 3]>, _, _) = (None, [0.0_f64; 2], 0.0_f64);
        for k in 0..60 {
            let s = 1.0 / rate + 0.0003 * f64::from(k * 7 % 5 - 2) / 2.0;
            f.held(&mut hands, &desk::flown::Hands::default(), 0.0, s);
            let last = f.ship.as_ref().unwrap().flying.ship;
            let kept = f.evened();
            let b = f.ship.as_ref().unwrap().flying.ship;
            let [x, z] = f.over.under.chart.flat(f.at.up, r);
            let own = into_ship(&parked_of(&b), [x, f.at.y, z], false);
            f.put_back(kept);
            assert_eq!(f.ship.as_ref().unwrap().flying.ship, last, "play is as it was");
            let v = long(last.v);
            if let Some([at, end, eye]) = was.filter(|_| k > 4) {
                let went = |a: [f64; 3], b: [f64; 3]| (long([b[0] - a[0], b[1] - a[1], b[2] - a[2]]) - v * s).abs();
                worst = [worst[0].max(went(at, b.at)), worst[1].max(went(end, last.at))];
                aside = aside.max(long([0, 1, 2].map(|i| own[i] - eye[i])));
            }
            was = Some([b.at, last.at, own]);
        }
        println!("drawn at {rate} frames a second: off by {:.3} m at most, {:.2} m at the last beat; its pilot's eye moves {aside:.4} m in it", worst[0], worst[1]);
        assert!(worst[0] < 0.04 && aside < 0.01, "evenly");
        assert!(worst[1] > 0.2, "the last beat's own places are not");
    }
}
