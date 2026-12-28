//! A ship going by one who stands there (`score/passes_by.rs`): its pitch glides down as it passes and never jumps, stops or turns back, however fast it goes; it swells and sinks.
use std::sync::Arc;

use base::glam::Vec3;
use sound::RATE;
use sound::beds::{BARE, Land, Patch};
use sound::clips::Clips;
use sound::craft::Ship;
use sound::ears::{Ears, HEADS, Layout};
use sound::events::{Jumper, JumperNow, More};
use sound::frame::Frame;
use sound::life::Moment;
use sound::loudness::Range;
use sound::made::{ClipPlay, Gen};
use sound::mixer::{HERE, LONGEST, Mixer, Order, Placing};
use sound::place::{EARTH, Nothing};
use sound::render::{Between, band, channel, level, render};
use sound::score::Listener;
use sound::score::passes_by::{comes_after, held};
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
/// How many times its own pitch it is heard at, each hundredth of a second from so long before it is at its nearest, 40 m off, to as long after.
fn pitches(fast: f32, half: f32, late: impl Fn(Vec3, Vec3) -> f32) -> Vec<f32> {
    let of = |t: f32| late(Vec3::new(fast * t, 0.0, 40.0), Vec3::X * fast);
    (0..(200.0 * half) as usize).map(|k| k as f32 * 0.01 - half).map(|t| 1.0 - (of(t + 0.005) - of(t - 0.005)) / 0.01).collect()
}
#[test]
fn its_pitch_glides_down_as_it_passes() {
    let still = comes_after(Vec3::new(0.0, 0.0, 340.0), Vec3::ZERO, 340.0);
    assert!((still - 1.0).abs() < 1e-4, "standing, by its way alone: {still}");
    for fast in [20.0, 80.0, 200.0, 306.0, 510.0] {
        let own = pitches(fast, 3.0, |at, v| comes_after(at, v, 340.0));
        let (first, last) = (own[0], own[own.len() - 1]);
        println!("{fast} m/s: {first:.2} times its pitch as it comes, {last:.2} as it goes");
        assert!(own.windows(2).all(|w| w[1] <= w[0] + 2e-3), "{fast} m/s: ever lower");
        assert!(first > 1.0 + 0.7 * fast / (340.0 + fast) && first < 2.6 && last > 0.55 && last < 1.0, "{fast} m/s: {first}, {last}");
        // (As a voice holds it: no jump, from ten seconds before to ten after.)
        let kept = pitches(fast, 10.0, |at, v| held(comes_after(at, v, 340.0)));
        let jumps = kept.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        println!("  kept: at the most {jumps:.3} from a hundredth of a second to the next");
        assert!(jumps < 0.16 && kept.iter().all(|p| (0.5..2.6).contains(p)), "{fast} m/s: {jumps}");
    }
    assert!(held(1e3) <= LONGEST && (held(0.3) - 0.3).abs() < 0.002);
}
/// One ear, from 5 s before it is at its nearest, 35 m off, at so many m/s.
fn going(clips: &Arc<Clips>, ship: Ship, fast: f32) -> Vec<f32> {
    let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, clips.clone(), RATE);
    b.every = 1.0 / 60.0;
    let f = Frame::at(AT, [1.0, 0.0, 0.0]);
    let l = Listener { at: AT, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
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
        assert!(at > before + 11.0 && at > soon + 4.0 && at > late + 14.0, "{ship:?} opens and shuts");
        assert!(at > highs(&slow, 4.9) + 5.0, "{ship:?}: slow, it does not rush");
    }
}
/// The jumper's own note, that glides down as it passes: in the show, from 650 Hz to 605.
#[test]
fn the_jumpers_note_rides_on_it() {
    let clips = Arc::new(Clips::default().made());
    let stands_out = |ship: Ship| {
        let x = going(&clips, ship, 120.0);
        let there = &x[(5.0 * RATE) as usize..(5.25 * RATE) as usize];
        band(there, 560.0, 720.0, RATE) - band(there, 800.0, 1030.0, RATE)
    };
    let (jumper, teltak) = (stands_out(Ship::Jumper), stands_out(Ship::Teltak));
    println!("560 to 720 Hz over what is above it: the jumper's {jumper:.1} dB, the Tel'tak's {teltak:.1}");
    assert!(jumper > teltak + 2.5, "{jumper:.1}, {teltak:.1}");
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
    let n = (RATE * 4.0) as usize;
    let mut clips = Clips::default();
    clips.add("a note".into(), (0..n).map(|k| 0.3 * (std::f32::consts::TAU * HZ * k as f32 / RATE).sin()).collect(), RATE);
    let mut m = Mixer::new(Ears::Speakers(Layout::Stereo), RATE, Arc::new(clips));
    let (fast, near) = (Vec3::X * 100.0, Vec3::new(0.0, 0.0, 40.0));
    let late = |t: f32| held(comes_after(near + fast * (t - 2.0), fast, 340.0));
    let told = |t: f32| Placing { gain: 1.0, late: late(t), glides: (late(t + 0.01) - late(t - 0.01)) / 0.02, ..HERE };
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
