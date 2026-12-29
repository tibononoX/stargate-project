//! A ship going by one who stands there (`score/passes_by.rs`): its pitch glides down as it passes and never jumps, stops or turns back, however fast it goes; it swells and sinks.
use std::sync::Arc;

use base::glam::Vec3;
use sound::RATE;
use sound::beds::{BARE, Land, Patch};
use sound::clips::Clips;
use sound::craft::Ship;
use sound::craft::travels::{left, pitch};
use sound::dsp::{Biquad, Kind};
use sound::ears::{Ears, HEADS, Layout};
use sound::events::{Jumper, JumperNow, More};
use sound::frame::Frame;
use sound::layers::{Layer, Layers};
use sound::life::Moment;
use sound::loudness::Range;
use sound::made::{ClipPlay, Gen};
use sound::mixer::{HERE, Mixer, Order, Placing};
use sound::place::{EARTH, Nothing};
use sound::render::{Between, band, channel, level, render};
use sound::score::Listener;
use sound::wind::{BREEZE, Spot};

const AT: [f64; 3] = [6.4e6, 0.0, 0.0];
const NOON: Moment = Moment { sun: 40.0, rising: Some(false), season: None, celsius: 18.0, wind: 0.0 };
const STILL: Spot = Spot { breeze: BREEZE, high: 1.7, rough: 0.0002, rise: 0.0, from: Vec3::ZERO };
struct Flat;
impl Land for Flat {
    fn at(&self, _: f32, _: f32) -> Patch {
        BARE
    }
}
#[test]
fn its_pitch_glides_down_as_it_passes() {
    let still = left(Vec3::new(0.0, 0.0, 340.0), Vec3::ZERO, 340.0, 0.0);
    assert!(still.is_some_and(|s| (s - 1.0).abs() < 1e-4), "standing, by its way alone: {still:?}");
    for fast in [20.0, 80.0, 200.0, 306.0, 408.0, 510.0f32] {
        // (Each hundredth of a second from 3 s before it is at its nearest, 40 m off, to 3 after: how late, and how high by where it was.)
        let of = |t: f32| left(Vec3::new(fast * t, 0.0, 40.0), Vec3::X * fast, 340.0, 0.0);
        let own: Vec<(f32, f32, f32)> =
            (0..600).map(|k| k as f32 * 0.01 - 3.0).filter_map(|t| of(t).map(|s| (t, s, pitch(Vec3::new(fast * (t - s), 0.0, 40.0), Vec3::X * fast, 340.0)))).collect();
        let (first, last) = (own[0], own[own.len() - 1]);
        println!("{fast} m/s: heard from {:.2} s, {:.2} times its pitch as it comes, {:.2} as it goes", first.0, first.2, last.2);
        assert!(own.windows(2).all(|w| w[1].2 <= w[0].2 + 2e-3), "{fast} m/s: ever lower");
        assert!((last.2 - 1.0 / (1.0 + fast / 340.0)).abs() < 0.02, "{fast} m/s: as it goes");
        if fast < 340.0 {
            assert!(own.len() == 600 && (first.2 - (1.0 / (1.0 - fast / 340.0)).min(2.6)).abs() < 0.04, "{fast} m/s: as it comes");
            // (What it is heard at is how its lateness goes.)
            assert!(own.windows(2).all(|w| w[0].2 > 2.5 || ((w[0].2 + w[1].2) / 2.0 - 1.0 + (w[1].1 - w[0].1) / 0.01).abs() < 0.12), "{fast} m/s");
        } else {
            let mach = fast / 340.0;
            assert!((first.0 - 40.0 * (mach * mach - 1.0).sqrt() / fast).abs() < 0.011, "{fast} m/s: silent till its cone is there");
        }
    }
}
/// One ear, from 5 s before it is at its nearest, 35 m off, at so many m/s.
fn going(clips: &Arc<Clips>, ship: Ship, fast: f32) -> Vec<f32> {
    let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, clips.clone(), RATE);
    b.every = 1.0 / 60.0;
    let f = Frame::at(AT, [1.0, 0.0, 0.0]);
    let l = Listener { at: AT, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
    // (The ship alone: the land's wind comes and goes.)
    b.hearing.layers = Layers::alone(Layer::Jumper);
    let mut j = Jumper::default();
    let x = b.render(10.0, |h, t| {
        h.beat(t, &l, &Nothing, &Flat, &NOON, &STILL);
        j.more(More { left: f.planet_way(Vec3::Z), nose: f.planet_way(Vec3::X), pods: Some(1.0), goes: f.planet_way(Vec3::X * fast), ship, ..More::default() });
        j.set(h, &JumperNow { up: 1.0, aboard: false, at: f.planet(Vec3::new(fast * (t as f32 - 5.0), 20.0, 29.0)), strain: 0.35, press: 0.2 }, 77);
    });
    channel(&x, 2, 0)
}
/// As in the show: near and fast, a rush at every pitch, that opens to the highest as it comes and falls faster than it rose; slow, or far, none.
#[test]
fn it_rushes_by() {
    let clips = Arc::new(Clips::default().made());
    for ship in [Ship::Jumper, Ship::Teltak] {
        let [fast, slow] = [120.0, 10.0].map(|v| going(&clips, ship, v));
        let highs = |x: &[f32], t: f32| band(&x[(t * RATE) as usize..((t + 0.4) * RATE) as usize], 4000.0, 10_000.0, RATE);
        let [before, soon, at, after, late] = [3.0, 3.9, 4.9, 5.6, 6.6].map(|t| highs(&fast, t));
        println!("{ship:?}, 4 to 10 kHz, as it comes, is there and goes: {before:.0} {soon:.0} {at:.0} {after:.0} {late:.0}; slow, there: {:.0}", highs(&slow, 4.9));
        assert!(at > before + 9.0 && at > soon + 2.5 && at > late + 14.0, "{ship:?} opens and shuts");
        assert!(at > highs(&slow, 4.9) + 5.0, "{ship:?}: slow, it does not rush");
    }
}
fn between(x: &[f32], [from, to]: [f32; 2], [low, high]: [f32; 2]) -> f32 {
    band(&x[(from * RATE) as usize..(to * RATE) as usize], low, high, RATE)
}
/// How loud it is right at a pitch, from one second to another.
fn right_at(x: &[f32], [from, to]: [f32; 2], hz: f32) -> f32 {
    let mut f = [Biquad::new(Kind::Band, hz, 12.0, RATE); 3];
    let y: Vec<f32> = x[((from - 0.2) * RATE) as usize..(to * RATE) as usize].iter().map(|v| f.iter_mut().fold(*v, |v, f| f.run(v))).collect();
    level(&y[(0.2 * RATE) as usize..])
}
/// Faster than sound, the sky is ripped open as it goes by: louder than any pass under that speed, and each ship's its own; the Tel'tak's is lower and rolls on longer, as thunder (the
/// owner, 2026-12-28: "a strong sound, kind like what you did with the tel'tak but more powerful and ripping (closer to thunder but different for each ships)").
#[test]
fn faster_than_sound_it_rips_the_sky_each_ship_its_own() {
    let clips = Arc::new(Clips::default().made());
    let each = [(Ship::Jumper, 480.0), (Ship::Teltak, 400.0)].map(|(ship, fast)| {
        let [over, under] = [fast, 300.0].map(|v| going(&clips, ship, v));
        // (The second it is by one: a pass is one swell, this a crack and what it leaves.)
        let by = |x: &[f32]| level(&x[(4.8 * RATE) as usize..(5.8 * RATE) as usize]);
        let tenth = |x: &[f32]| x.chunks((0.1 * RATE) as usize).map(level).fold(-99.0, f32::max);
        let most = |x: &[f32]| x.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        println!("{ship:?}: its loudest tenth {:.1} dB, {:.1} under the speed of sound; its peaks {:.2}, {:.2}", tenth(&over), tenth(&under), most(&over), most(&under));
        let at = |a: f32, b: f32, [low, high]: [f32; 2]| between(&over, [5.0 + a, 5.0 + b], [low, high]);
        let (more, bright) = (by(&over) - by(&under), at(0.0, 0.5, [2500.0, 9000.0]) - at(0.0, 0.5, [50.0, 300.0]));
        let rolls = at(1.5, 2.5, [30.0, 300.0]) - at(0.0, 0.5, [30.0, 300.0]);
        println!("{ship:?}: {more:.1} dB over a pass under the speed of sound; its highs over its lows {bright:.1} dB; two seconds after, its lows {rolls:.1} dB");
        // (A near pass is at the top of what is let out already: it is stronger by how long it goes on.)
        let after = between(&over, [5.8, 6.4], [30.0, 12_000.0]) - between(&under, [5.8, 6.4], [30.0, 12_000.0]);
        println!("{ship:?}: the half second after, {after:.1} dB over that pass");
        assert!(more > 2.0 && after > 7.0, "{ship:?}: {more:.1}, {after:.1}");
        // (It comes in silence: no more of it before than of the place.)
        let [comes, slower] = [&over, &under].map(|x| between(x, [4.2, 4.9], [30.0, 12_000.0]));
        println!("{ship:?}: just before, {comes:.1} dB, {slower:.1} for one under the speed of sound");
        assert!(comes < slower - 5.0, "{ship:?}: {comes:.1}, {slower:.1}");
        assert!(over.iter().all(|v| v.abs() < 0.95), "{ship:?}: over the top");
        [bright, rolls]
    });
    let [[bright, short], [dull, rolls]] = each;
    assert!(bright > dull + 6.0 && rolls > short + 3.0, "{each:?}");
}
/// Who flies it hears nothing of it, seen from outside or from its cabin (the owner, 2026-12-28: "it's only for external people not in the ship").
#[test]
fn who_flies_it_does_not_hear_it_break_through() {
    let clips = Arc::new(Clips::default().made());
    for (ship, followed) in [(Ship::Jumper, true), (Ship::Jumper, false), (Ship::Teltak, true), (Ship::Teltak, false)] {
        let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, clips.clone(), RATE);
        b.every = 1.0 / 60.0;
        let f = Frame::at(AT, [1.0, 0.0, 0.0]);
        let mut j = Jumper::default();
        // (343 m/s at 5 s, the ear with it.)
        let x = b.render(9.0, |h, t| {
            let t = t as f32 - 5.0;
            let at = f.planet(Vec3::new(343.0 * t + 15.0 * t * t, 300.0, 0.0));
            let l = Listener { at, ahead: f.planet_way(Vec3::X), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
            h.beat(f64::from(t) + 5.0, &l, &Nothing, &Flat, &NOON, &STILL);
            j.more(More {
                left: f.planet_way(-Vec3::Z),
                nose: f.planet_way(Vec3::X),
                pods: Some(1.0),
                goes: f.planet_way(Vec3::X * (343.0 + 30.0 * t)),
                ship,
                followed,
                ..More::default()
            });
            j.set(h, &JumperNow { up: 1.0, aboard: !followed, at, strain: 0.6, press: 0.5 }, 77);
        });
        let x = channel(&x, 2, 0);
        let each: Vec<f32> = x.chunks((0.5 * RATE) as usize).map(level).collect();
        let highs = |a: f32| between(&x, [a, a + 0.7], [2500.0, 9000.0]);
        println!("{ship:?}, {}: each half second {each:.0?}; its highs {:.0}, then {:.0}", if followed { "followed" } else { "aboard" }, highs(4.2), highs(5.05));
        // (Under -55 dB there is nothing to hear.)
        let more = (each[10] - each[9]).max(highs(5.05).max(-55.0) - highs(4.2).max(-55.0));
        assert!(more < 1.5, "{ship:?} {followed}: {more:.1}");
    }
}
/// The jumper is heard to sing before all else of it, two voices that beat; the Tel'tak does not.
#[test]
fn the_jumper_sings_from_afar() {
    let clips = Arc::new(Clips::default().made());
    // (Its note, a quarter higher as it comes so fast, over what is on each side of it: 0 dB three seconds before in the show, 9 at its nearest.)
    let stands_out = |ship: Ship| {
        let x = going(&clips, ship, 80.0);
        let of = |hz| right_at(&x, [2.6, 4.2], hz);
        (of(773.0) - of(560.0).max(of(910.0)), x)
    };
    let ((jumper, x), (teltak, _)) = (stands_out(Ship::Jumper), stands_out(Ship::Teltak));
    let beats: Vec<f32> = (0..50).map(|k| 3.4 + 0.02 * k as f32).map(|t| right_at(&x, [t, t + 0.04], 773.0)).collect();
    let (least, most) = beats.iter().fold((0.0f32, -99.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    println!("a second before, its note over what is by it: the jumper's {jumper:.1} dB, the Tel'tak's {teltak:.1}; it beats from {least:.0} to {most:.0} dB");
    assert!(jumper > 6.0 && jumper > teltak + 4.0, "{jumper:.1}, {teltak:.1}");
    assert!(most - least > 5.0, "{least:.1} to {most:.1}");
}
/// It tears right as it passes, and at no other moment (the owner, 2026-12-28: "a "ripping"/"tearing" rumble that sounds like a spaceship, it happens only as it passes right by"): from
/// 1.3 to 8 kHz all of it bursts at the same instants, as in the show (0.3 to 0.46 alike there, 0.1 to 0.2 before and after). The jumper does not.
#[test]
fn the_teltak_tears_as_it_passes() {
    let clips = Arc::new(Clips::default().made());
    let alike = |x: &[f32], from: f32| {
        // (Each 2 ms, its slow way over 60 ms taken out.)
        let each = |low: f32, high: f32| -> Vec<f32> {
            let x = &x[((from - 0.1) * RATE) as usize..((from + 0.6) * RATE) as usize];
            let (mut a, mut b) = ([Biquad::new(Kind::High, low, 0.7, RATE); 2], [Biquad::new(Kind::Low, high, 0.7, RATE); 2]);
            let y: Vec<f32> = x.iter().map(|v| b.iter_mut().fold(a.iter_mut().fold(*v, |v, f| f.run(v)), |v, f| f.run(v))).collect();
            let e: Vec<f32> = y.chunks(96).map(level).collect();
            (50..e.len() - 15).map(|i| e[i] - e[i - 15..=i + 15].iter().sum::<f32>() / 31.0).collect()
        };
        let (a, b) = (each(1300.0, 2800.0), each(3500.0, 8000.0));
        let of = |u: &[f32], v: &[f32]| u.iter().zip(v).map(|(u, v)| u * v).sum::<f32>();
        of(&a, &b) / (of(&a, &a) * of(&b, &b)).sqrt()
    };
    let [teltak, jumper] = [Ship::Teltak, Ship::Jumper].map(|s| going(&clips, s, 120.0));
    let [before, there, gone, never] = [alike(&teltak, 3.5), alike(&teltak, 5.1), alike(&teltak, 7.0), alike(&jumper, 5.1)];
    println!("its highs burst together: before {before:.2}, as it passes {there:.2}, gone {gone:.2}; the jumper's {never:.2}");
    assert!(there > 0.45 && there > before.max(gone).max(never) + 0.2, "{before:.2} {there:.2} {gone:.2}, {never:.2}");
}
/// The Tel'tak rumbles right as it passes (the owner, 2026-12-28): its lows over all the rest of it then, and sinking.
#[test]
fn the_teltak_rumbles_as_it_passes() {
    let clips = Arc::new(Clips::default().made());
    let x = going(&clips, Ship::Teltak, 120.0);
    let (lows, rest) = ([30.0, 170.0], [250.0, 6000.0]);
    let [before, there, gone] = [[3.6, 4.0], [5.1, 5.6], [6.8, 7.2]].map(|at| between(&x, at, lows));
    let over = there - between(&x, [5.1, 5.6], rest);
    let sinks = [[4.7, 5.0], [5.5, 5.8]].map(|at| between(&x, at, [90.0, 200.0]) - between(&x, at, [25.0, 65.0]));
    println!(
        "its lows before, there, gone: {before:.0} {there:.0} {gone:.0}; over the rest of it {over:.1} dB; 90 to 200 Hz over 25 to 65, as it comes and as it goes: {sinks:.1?}"
    );
    assert!(there > before + 10.0 && there > gone + 7.0 && over > 2.5, "{before:.1} {there:.1} {gone:.1}, {over:.1}");
    assert!(sinks[0] > sinks[1] + 4.0, "{sinks:.1?}");
}
#[test]
fn it_swells_and_sinks() {
    let clips = Arc::new(Clips::default().made());
    let most = |x: &[f32]| x.iter().fold(-200.0f32, |a, v| a.max(*v));
    let near = [Ship::Jumper, Ship::Teltak].map(|ship| {
        let x: Vec<f32> = going(&clips, ship, 120.0).chunks((0.5 * RATE) as usize).map(level).collect();
        let (at, before, after) = (most(&x[9..12]), most(&x[3..4]), most(&x[16..17]));
        println!("{ship:?}: each half second {x:.0?}");
        assert!(at > before + 8.0 && at > after + 8.0 && at < before + 28.0, "{ship:?}: {before:.1}, {at:.1}, {after:.1}");
        at
    });
    // (The Tel'tak's more by its lows, which are heard less.)
    assert!((near[0] - near[1]).abs() < 7.0, "one about as loud as the other: {near:?}");
}
/// How many times its own pitch a note is heard at, each quarter of a second, told of by so many beats a second; the most one of its waves is longer or shorter than the one before it, %.
fn note(beats: f64) -> Vec<(f32, f32)> {
    const HZ: f32 = 1000.0;
    // (As long as it takes, played higher as it comes.)
    let n = (RATE * 8.0) as usize;
    let mut clips = Clips::default();
    clips.add("a note".into(), (0..n).map(|k| 0.3 * (std::f32::consts::TAU * HZ * k as f32 / RATE).sin()).collect(), RATE);
    let mut m = Mixer::new(Ears::Speakers(Layout::Stereo), RATE, Arc::new(clips));
    let (fast, near) = (Vec3::X * 100.0, Vec3::new(0.0, 0.0, 40.0));
    let at = |t: f32| near + fast * (t - 2.0);
    let told = |t: f32| Placing { gain: 1.0, pitch: pitch(at(t - left(at(t), fast, 340.0, 0.0).unwrap_or(0.0)), fast, 340.0), ..HERE };
    m.order(Order::Start(0, Gen::Clip(ClipPlay { clip: 0, at: 0.0, pitch: 1.0, looped: true }), told(0.0)));
    let mut next = 0.0;
    let x = render(&mut m, 4.0, |m, t| {
        if f64::from(t) >= next {
            next += 1.0 / beats;
            m.order(Order::Place(0, told(t)));
        }
    });
    let x = channel(&x, 2, 0);
    let long = (0.25 * RATE) as usize;
    (6..14)
        .map(|k| {
            let part = &x[k * long..(k + 1) * long];
            // (Each time it comes up through nothing, between two samples.)
            let ups: Vec<f32> = part.windows(2).enumerate().filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0).map(|(i, w)| i as f32 - w[0] / (w[1] - w[0])).collect();
            let cycles: Vec<f32> = ups.windows(2).map(|w| w[1] - w[0]).collect();
            let apart = cycles.windows(2).map(|w| (w[1] / w[0] - 1.0).abs()).fold(0.0, f32::max);
            (RATE / HZ * cycles.len() as f32 / cycles.iter().sum::<f32>(), 100.0 * apart)
        })
        .collect()
}
#[test]
fn a_note_going_by_bends_and_stays_clean() {
    for beats in [30.0, 60.0, 144.0] {
        let x = note(beats);
        println!("told {beats} times a second: {x:.2?}");
        assert!(x[0].0 > 1.15 && x[7].0 < 0.9 && x.windows(2).all(|w| w[1].0 <= w[0].0 + 0.01), "it glides down: {x:.2?}");
        assert!(x.iter().all(|p| p.1 < 1.0), "no jump in it: {x:.2?}");
    }
}
