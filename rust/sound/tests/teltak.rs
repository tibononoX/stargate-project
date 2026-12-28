//! The Tel'tak heard (docs/teltak-plan/sounds.md): a deep round hum in its cabin, a roar from outside it that goes by, its keys, its screens and its doors, none of them the jumper's.
use std::sync::Arc;

use base::glam::Vec3;
use sound::RATE;
use sound::beds::{BARE, Land, Patch};
use sound::clips::Clips;
use sound::craft::{Does, Ship};
use sound::ears::{Ears, HEADS};
use sound::events::{Jumper, JumperNow, More};
use sound::frame::Frame;
use sound::life::Moment;
use sound::loudness::Range;
use sound::place::{Air, EARTH, NO_AIR, Nothing};
use sound::render::{Between, band, channel, level};
use sound::score::Listener;
use sound::wind::{BREEZE, Spot};

const AT: [f64; 3] = [6.4e6, 0.0, 0.0];
const NOON: Moment = Moment { sun: 40.0, rising: Some(false), season: None, celsius: 18.0, wind: 0.0 };
const STILL: Spot = Spot { breeze: BREEZE, high: 1.7, rough: 0.0002, rise: 0.0, from: Vec3::ZERO };
const PARKED: Does = Does { on: false, pods: 0.0, ramp: 0.0, lamps: [false; 4], slide: 0.0, door: 0.0, down: false };
struct Flat;
impl Land for Flat {
    fn at(&self, _: f32, _: f32) -> Patch {
        BARE
    }
}
/// How a ship is at a time: where, how far up its engine is, how hard it is pushed, what it does.
struct Is {
    at: Vec3,
    up: f32,
    strain: f32,
    does: Does,
}
/// One ear, in it or by it.
fn heard(ship: Ship, aboard: bool, air: Air, seconds: f32, each: impl Fn(f32) -> Is) -> Vec<f32> {
    static MADE: std::sync::OnceLock<Arc<Clips>> = std::sync::OnceLock::new();
    let clips = MADE.get_or_init(|| Arc::new(Clips::default().made())).clone();
    let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, clips, RATE);
    let f = Frame::at(AT, [1.0, 0.0, 0.0]);
    let l = Listener { at: AT, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air };
    let mut j = Jumper::default();
    let pcm = b.render(seconds, |h, t| {
        h.beat(t, &l, &Nothing, &Flat, &NOON, &STILL);
        let is = each(t as f32);
        let now = JumperNow { up: is.up, aboard, at: f.planet(is.at), strain: is.strain, press: 0.0 };
        j.more(More { left: f.planet_way(-Vec3::X), nose: f.planet_way(Vec3::Z), pods: Some(0.0), ship, ..More::default() });
        j.set(h, &now, 77);
        j.does(h, &now, is.does);
    });
    channel(&pcm, 2, 0)
}
fn running(at: Vec3, strain: f32) -> Is {
    Is { at, up: 1.0, strain, does: Does { on: true, ..PARKED } }
}
/// The owner, of the show's: "mostly bass, round hum".
#[test]
fn its_cabin_hums_deep_and_round() {
    let of = |ship| {
        let x = heard(ship, true, NO_AIR, 5.0, |_| running(Vec3::ZERO, 0.0));
        let x = x[(1.5 * RATE) as usize..].to_vec();
        [band(&x, 30.0, 60.0, RATE), band(&x, 60.0, 250.0, RATE), band(&x, 400.0, 3000.0, RATE)]
    };
    let ([low, mid, high], jumper) = (of(Ship::Teltak), of(Ship::Jumper));
    println!("30 to 60 Hz, to 250, 400 to 3000: {low:.1} {mid:.1} {high:.1}; the jumper's {jumper:.1?}");
    assert!(low > mid && low > high + 12.0, "deep: {low} {mid} {high}");
    assert!(low - high > jumper[0] - jumper[2] + 5.0, "deeper than the jumper's: {jumper:?}");
    // (Still there for who cannot hear so low: a ring over it, faint.)
    assert!(high > low - 45.0, "{high}");
}
/// Past one at 150 m/s, 20 m off: it swells and goes, as in the show within some three seconds.
#[test]
fn it_is_heard_to_fly_by() {
    let x = heard(Ship::Teltak, false, EARTH, 12.0, |t| running(Vec3::new(20.0, 8.0, 150.0 * (6.0 - t)), 0.7));
    // (Its highs, that the air keeps from one who is far: they are what swells the most.)
    let each: Vec<f32> = x.chunks((0.5 * RATE) as usize).map(|x| band(x, 1000.0, 6000.0, RATE)).collect();
    let (k, most) = each.iter().copied().enumerate().fold((0, -200.0f32), |a, (k, v)| if v > a.1 { (k, v) } else { a });
    println!("each half second {each:.0?}");
    assert!((11..=13).contains(&k), "at its nearest, 6 s: {k}");
    assert!(most > each[4] + 6.0 && most > each[21] + 6.0, "it comes and goes");
}
/// From outside it is as loud as the jumper, as it hovers and as it is pushed: it is the bigger of the two.
#[test]
fn it_is_as_loud_from_outside_as_the_jumper() {
    for strain in [0.0, 1.0] {
        let of = |ship| level(&heard(ship, false, EARTH, 4.0, |_| running(Vec3::new(0.0, 0.0, 20.0), strain))[(2.0 * RATE) as usize..]);
        let (teltak, jumper) = (of(Ship::Teltak), of(Ship::Jumper));
        println!("from outside, pushed {strain}: {teltak:.1} dB, the jumper {jumper:.1}");
        assert!((teltak - jumper).abs() < 3.5, "{teltak} {jumper}");
    }
}
/// From its cabin, its engine off: its keys as its power is asked for, its hatch, what slides before it, its door; and its screens. The jumper has no keys and no screens there.
#[test]
fn its_moments_are_heard() {
    for (name, did) in [
        ("its power", Does { on: true, ..PARKED }),
        ("its hatch", Does { ramp: 0.2, ..PARKED }),
        ("what slides aside", Does { slide: 0.5, ..PARKED }),
        ("its door", Does { door: 0.5, ..PARKED }),
        ("its wings", Does { pods: 0.2, ..PARKED }),
    ] {
        let x = heard(Ship::Teltak, true, NO_AIR, 3.0, |t| Is { at: Vec3::ZERO, up: 0.0, strain: 0.0, does: if t > 0.5 { did } else { PARKED } });
        let each: Vec<f32> = x.chunks((0.25 * RATE) as usize).map(level).collect();
        println!("{name}: each quarter of a second {each:.0?}");
        assert!(each[0] < -90.0 && each[2..8].iter().fold(-200.0f32, |a, v| a.max(*v)) > -48.0, "{name}: {each:.0?}");
    }
    let keys = |ship| {
        let x = heard(ship, true, NO_AIR, 1.0, |t| Is { at: Vec3::ZERO, up: 0.0, strain: 0.0, does: if t > 0.3 { Does { on: true, ..PARKED } } else { PARKED } });
        band(&x[(0.28 * RATE) as usize..(0.55 * RATE) as usize], 4000.0, 10_000.0, RATE)
    };
    let (teltak, jumper) = (keys(Ship::Teltak), keys(Ship::Jumper));
    println!("4 to 10 kHz as the power is asked for: {teltak:.1}, the jumper's {jumper:.1}");
    assert!(teltak > jumper + 10.0, "its keys");
}
/// Its power, as in the show: ticks before the one that starts it, a roar at once after it and for some seconds, notes that climb in it; going down, its highs gone before its lows.
#[test]
fn its_power_comes_up_and_goes_down_as_in_the_show() {
    let clips = Clips::default().made();
    let of = |name: &str| clips.pcm[clips.find(&Ship::Teltak.recording(name)).unwrap_or_else(|| panic!("{name}"))].clone();
    let at = |x: &[f32], from: f32, to: f32| x[(from * RATE) as usize..(to * RATE) as usize].to_vec();
    let (up, down) = (of("powers up 0"), of("powers down 0"));
    let ticks = [0.0, 0.40, 0.45, 0.49, 0.54].map(|t| level(&at(&up, t, t + 0.02)));
    println!("before its ticks, a small one, the one that starts it, after it, the next: {ticks:.0?}");
    assert!(ticks[2] > ticks[1] + 5.0 && ticks[1] > ticks[0] + 15.0 && ticks[4] > ticks[3] + 2.0, "{ticks:.0?}");
    let roar = [1.0, 2.5, 4.0, 6.0].map(|t| level(&at(&up, t, t + 0.5)));
    println!("its roar at 1, 2.5, 4 and 6 s: {roar:.0?}");
    assert!(roar.iter().all(|r| *r > ticks[2] - 18.0), "it lasts: {roar:.0?}");
    // (A note from 213 Hz to 290.)
    let climbs = [(4.4, 205.0, 222.0), (4.4, 280.0, 300.0), (7.0, 205.0, 222.0), (7.0, 280.0, 300.0)].map(|(t, lo, hi)| band(&at(&up, t, t + 0.3), lo, hi, RATE));
    println!("round 213 and 290 Hz at 4.4 s, then at 7: {climbs:.0?}");
    assert!(climbs[0] > climbs[1] && climbs[3] > climbs[2], "it climbs: {climbs:.0?}");
    let falls = |lo: f32, hi: f32| band(&at(&down, 0.3, 1.3), lo, hi, RATE) - band(&at(&down, 4.8, 5.8), lo, hi, RATE);
    let (lows, highs) = (falls(60.0, 400.0), falls(1000.0, 4000.0));
    println!("going down, so many dB less after 4.5 s: its lows {lows:.0}, its highs {highs:.0}");
    assert!(highs > lows && lows > 3.0, "{lows} {highs}");
}
/// How loud it is close round so many Hz.
fn round(x: &[f32], hz: f32) -> f32 {
    let mut twice = [sound::dsp::Biquad::new(sound::dsp::Kind::Band, hz, 5.0, RATE); 2];
    level(&x.iter().map(|v| twice.iter_mut().fold(*v, |v, f| f.run(v))).collect::<Vec<_>>())
}
/// Where a breath of it stands out the most over what is round it, between 500 and 4000 Hz.
fn whistle(x: &[f32]) -> f32 {
    let over = |hz: f32| round(x, hz) - (round(x, hz * 0.67) + round(x, hz * 1.5)) / 2.0;
    (0..19).map(|k| 500.0 * (k as f32 / 6.0).exp2()).max_by(|a, b| over(*a).total_cmp(&over(*b))).unwrap_or(0.0)
}
/// As in the show: a whistle in its roar that climbs as it is pushed and sinks as it is eased; as it comes down on the ground, one that falls from some 3 kHz to 600 Hz.
#[test]
fn it_whistles_as_it_is_pushed_and_as_it_lands() {
    // (Against the same ship pushed for long: where most is added to it, and how much.)
    let stands = |from: f32, to: f32| {
        let of = |long: bool| heard(Ship::Teltak, false, EARTH, 5.0, |t| running(Vec3::new(0.0, 0.0, 12.0), if t < 2.5 && !long { from } else { to }));
        let (moved, still) = (of(false), of(true));
        [2.75, 3.0, 3.4].map(|t: f32| {
            let part = |x: &[f32], hz: f32| round(&x[(t * RATE) as usize..((t + 0.25) * RATE) as usize], hz);
            (0..15).map(|k| 500.0 * (k as f32 / 6.0).exp2()).map(|hz| (hz, part(&moved, hz) - part(&still, hz))).fold((0.0, -99.0f32), |a, b| if b.1 > a.1 { b } else { a })
        })
    };
    let (up, down) = (stands(0.0, 1.0), stands(1.0, 0.0));
    println!("its whistle, Hz and dB, as it is pushed {up:.0?}, as it is eased {down:.0?}");
    assert!(up[2].0 > 1.25 * up[0].0 && up[1].1 > 3.0, "it climbs: {up:?}");
    assert!(down[2].0 < down[0].0 / 1.25 && down[1].1 > 3.0, "it sinks: {down:?}");
    let clips = Clips::default().made();
    let down = &clips.pcm[clips.find("teltak/settles 0").expect("made")];
    let falls = [0.85, 1.05, 1.25, 1.4, 1.55].map(|t: f32| whistle(&down[(t * RATE) as usize..((t + 0.1) * RATE) as usize]));
    println!("coming down, its whistle at {falls:.0?} Hz");
    assert!(falls[0] > 2200.0 && falls[4] < 1300.0 && falls.windows(2).all(|w| w[1] <= w[0] * 1.13), "{falls:?}");
}
/// Out of one and into the other: nothing of the first is left, and nothing sounds as if just done.
#[test]
fn another_ship_is_heard_as_it_is() {
    let clips = Arc::new(Clips::default().made());
    let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, clips, RATE);
    let f = Frame::at(AT, [1.0, 0.0, 0.0]);
    let l = Listener { at: AT, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
    let mut j = Jumper::default();
    let mut most = 0;
    b.render(4.0, |h, t| {
        h.beat(t, &l, &Nothing, &Flat, &NOON, &STILL);
        let second = t > 1.5;
        let now = JumperNow { up: 1.0, aboard: false, at: f.planet(Vec3::new(0.0, 0.0, 12.0)), strain: 0.0, press: 0.0 };
        j.more(More { ship: if second { Ship::Teltak } else { Ship::Jumper }, ..More::default() });
        j.set(h, &now, 7);
        j.does(h, &now, Does { on: !second, ..PARKED });
        if t > 2.5 {
            most = most.max(h.told().iter().filter(|s| s.row.name == "engine" || s.row.name == "jumper's power").count());
        }
    });
    assert_eq!((j.ship(), most), (Ship::Teltak, 2), "its two sides, and no power going down");
}
