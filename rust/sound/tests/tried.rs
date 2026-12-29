//! One ship heard alone in each of its states, and its figures set by hand (docs/systems/the-jumper-heard.md): what each does to it, that nothing clicks.
use std::sync::{Arc, OnceLock};

use base::glam::Vec3;
use sound::RATE;
use sound::beds::{BARE, Land, Patch};
use sound::clips::Clips;
use sound::craft::Ship;
use sound::craft::tried::{State, Tried};
use sound::craft::voice::CONTROLS;
use sound::ears::{Ears, HEADS};
use sound::layers::{Layer, Layers};
use sound::life::Moment;
use sound::loudness::Range;
use sound::own::Own;
use sound::place::{EARTH, Nothing};
use sound::render::{Between, band, channel, level, worst_click};
use sound::score::{Hearing, Listener};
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
fn clips() -> Arc<Clips> {
    static ALL: OnceLock<Arc<Clips>> = OnceLock::new();
    ALL.get_or_init(|| Arc::new(Clips::default().made())).clone()
}
/// So many s of it on headphones, the ships' layer alone, as a tool beats it: the hearing first, then what `each` does.
fn heard(seconds: f32, own: &Own, mut each: impl FnMut(&mut Hearing, f64)) -> Vec<f32> {
    let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, clips(), RATE);
    b.every = 1.0 / 30.0;
    b.hearing.layers = Layers::alone(Layer::Jumper);
    b.hearing.heard_by(own);
    let l = Listener { at: AT, ahead: [0.0, 0.0, 1.0], top: [1.0, 0.0, 0.0], up: [1.0, 0.0, 0.0], air: EARTH };
    let pcm = b.render(seconds, |h, t| {
        h.beat(t, &l, &Nothing, &Flat, &NOON, &STILL);
        each(h, t);
    });
    channel(&pcm, 2, 1)
}
fn with(ship: Ship, set: &[(&str, f32)]) -> Own {
    let mut own = Own::game();
    for (key, v) in set {
        own.set_ship(ship, CONTROLS.iter().position(|c| c.key == *key).unwrap_or_else(|| panic!("no {key}")), *v);
    }
    own
}
fn alone(ship: Ship, state: State, aboard: bool, seconds: f32, set: &[(&str, f32)]) -> Vec<f32> {
    let mut t = Tried::new(ship, state, aboard);
    heard(seconds, &with(ship, set), |h, _| {
        t.beat(h, 7);
    })
}
fn part(x: &[f32], from: f32, to: f32) -> &[f32] {
    &x[(from * RATE) as usize..((to * RATE) as usize).min(x.len())]
}

/// Its worst step against its own while it sounds, dB: the silence before and after is none of it.
fn click(x: &[f32]) -> f32 {
    let sounds: Vec<&[f32]> = x.chunks(RATE as usize / 10).filter(|c| level(c) > -60.0).collect();
    worst_click(&sounds.concat())
}
/// How uneven its loudness is, a hundredth of a second to the next, dB.
fn throbs(x: &[f32]) -> f32 {
    let l: Vec<f32> = x.chunks(RATE as usize / 100).map(level).collect();
    l.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f32>() / l.len() as f32
}

#[test]
fn each_state_is_heard_then_what_ends_is_silent() {
    for ship in Ship::ALL {
        for state in State::ALL {
            for aboard in [true, false].into_iter().filter(|a| if *a { state.from_within() } else { state.from_outside(ship) }) {
                let (mut t, mut goes) = (Tried::new(ship, state, aboard), Vec::new());
                let x = heard(16.0, &Own::game(), |h, _| goes.push(t.beat(h, 7)));
                let (loudest, last) = (x.chunks(RATE as usize / 2).map(level).fold(-240.0, f32::max), level(part(&x, 15.0, 16.0)));
                println!("{ship:?}, {}, aboard {aboard}: {loudest:.1} dB at the most, {last:.1} at the end, its worst click {:.0}", state.name(), click(&x));
                assert!(loudest > -45.0 && click(&x) < 40.0, "{ship:?} {state:?} {aboard}");
                // (Once it is over it says so, and stays so.)
                let ends = goes.iter().position(|g| !g);
                let once = matches!(state, State::PowersUp | State::PowersDown | State::FliesBy | State::FasterThanSound | State::Pods | State::Doors | State::Panel);
                assert_eq!(ends.is_some(), once, "{state:?}");
                assert!(ends.is_none_or(|k| goes[k..].iter().all(|g| !g)) && (!once || last < -90.0), "{state:?}: {last:.1}");
            }
        }
    }
}

/// Another begun in the very beat one ends, and begun again twice within one fade: no click, no hole.
#[test]
fn one_ends_as_another_begins_and_is_begun_again_with_no_click() {
    for ship in Ship::ALL {
        let mut t = Tried::new(ship, State::FullSpeed, true);
        let mut n = 0;
        let x = heard(8.0, &Own::game(), |h, _| {
            n += 1;
            match n {
                90 => {
                    t.ends(h);
                    t = Tried::new(ship, State::FullSpeed, false);
                }
                // (Two bars moved, one just after the other.)
                150 | 152 => {
                    h.heard_by(&with(ship, &[("engine", if n == 150 { 2.0 } else { 3.0 }), ("depth", 0.9)]));
                    t.again();
                }
                _ => {}
            }
            t.beat(h, 7);
        });
        let least = part(&x, 1.5, 8.0).chunks(RATE as usize / 50).map(level).fold(0.0, f32::min);
        println!("{ship:?}: its worst click {:.0}, its softest fiftieth of a second {least:.1} dB", click(&x));
        assert!(click(&x) < 40.0 && least > -50.0);
        let mut t = Tried::new(ship, State::PowersUp, false);
        let mut n = 0;
        let x = heard(5.0, &Own::game(), |h, _| {
            n += 1;
            if n == 45 || n == 47 {
                t.again();
            }
            t.beat(h, 7);
        });
        assert!(click(&x) < 40.0 && level(part(&x, 3.0, 4.0)) > -50.0, "{:.0}", click(&x));
    }
}

/// What each bar does, from one end to the other: it is heard to do it, and it does no harm there.
#[test]
fn each_figure_does_what_it_says() {
    let mut still = Vec::new();
    for ship in Ship::ALL {
        for (k, c) in CONTROLS.iter().enumerate().filter(|(k, _)| ship.has(*k)) {
            let (state, aboard) = match c.key {
                "answer" | "throb" | "whistle" => (State::Pushed, false),
                // (Under its engine at full speed.)
                "hum" => (State::Rest, false),
                "turbines" | "power" => (State::PowersUp, false),
                "cabin" => (State::FullSpeed, true),
                "passing" => (State::FliesBy, false),
                "faster" => (State::FasterThanSound, false),
                "pods" => (State::Pods, false),
                "doors" => (State::Doors, false),
                "panel" => (State::Panel, true),
                _ => (State::FullSpeed, false),
            };
            let [low, high] = c.ends.map(|e| alone(ship, state, aboard, 13.0, &[(c.key, e as f32)]));
            let lands = |x: &[f32]| [60.0, 250.0, 1000.0, 4000.0].map(|lo| band(x, lo, 4.0 * lo, RATE));
            let (a, b) = (lands(&low), lands(&high));
            let most = a.iter().zip(b).map(|(a, b)| (b - a).abs()).fold(0.0, f32::max);
            println!("{ship:?}, {} from {} to {}: {a:.1?}, {b:.1?}", ship.called(k), c.ends[0], c.ends[1]);
            assert!(low.iter().chain(&high).all(|v| v.is_finite()) && click(&low).max(click(&high)) < 40.0, "{ship:?} {}", c.key);
            // (A throb makes it no louder in the mean.)
            let throb = (throbs(part(&high, 3.5, 7.0)) - throbs(part(&low, 3.5, 7.0))).abs();
            if c.key == "throb" {
                println!("{ship:?}: how uneven it is, {throb:.2} dB apart");
            }
            if most < 0.5 && (c.key != "throb" || throb < 0.2) {
                still.push((ship, c.name, k));
            }
        }
    }
    assert!(still.is_empty(), "not heard from one end to the other: {still:?}");
}
