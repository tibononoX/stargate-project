use std::path::Path;
use std::sync::Arc;

use base::glam::Vec3;
use rules::gate::CueName;
use sound::RATE;
use sound::beds::{BARE, Land, Patch};
use sound::clips::Clips;
use sound::ears::{Ears, HEADS};
use sound::events::{self, Alarm, Body, From, GateLoops, GateNow, Jumper, JumperNow, Stands, of_cue};
use sound::foley::{Ground, HitKind};
use sound::frame::Frame;
use sound::layers::{Layer, Layers};
use sound::life::Moment;
use sound::loudness::Range;
use sound::made::{Gen, Wind};
use sound::mixer::{Mixer, Order};
use sound::place::{Air, EARTH, NO_AIR, Nothing};
use sound::render::{band, channel, level, render};
use sound::ride::Told;
use sound::score::{Hearing, Listener};
use sound::table::{Src, TABLE};
use sound::wind::{BREEZE, Spot};

const ALL: [CueName; 17] = [
    CueName::EarthChev,
    CueName::EarthLock,
    CueName::EarthLockFail,
    CueName::DhdInput,
    CueName::DhdChev,
    CueName::DhdLock,
    CueName::DhdOpen,
    CueName::GateOpen,
    CueName::GateClose,
    CueName::DialFail,
    CueName::ChevEnd,
    CueName::IrisOpen,
    CueName::IrisClose,
    CueName::IrisHit,
    CueName::TravelWormhole,
    CueName::Death,
    CueName::StartAutoDial,
];
fn todays() -> Arc<Clips> {
    let (clips, wrong) = Clips::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/sounds"));
    assert!(wrong.is_empty(), "{wrong:?}");
    Arc::new(clips)
}
struct Flat;
impl Land for Flat {
    fn at(&self, _: f32, _: f32) -> Patch {
        BARE
    }
}
const NOON: Moment = Moment { sun: 40.0, rising: Some(false), season: None, celsius: 18.0, wind: 0.0 };
const CALM: Spot = Spot { breeze: BREEZE, high: 1.7, rough: 0.0002, rise: 0.0, from: Vec3::ZERO };
const AT: [f64; 3] = [6.4e6, 0.0, 0.0];
/// A place on the planet so far east, up and north of the ear.
fn at(f: &Frame, v: Vec3) -> [f64; 3] {
    f.planet(v)
}
/// A hearing and its mixer on headphones, the ear looking north in `air`; `each` says what the game does at each tenth of a second.
fn heard(clips: &Arc<Clips>, air: Air, seconds: f32, mut each: impl FnMut(&mut Hearing, &Frame, f32)) -> Vec<f32> {
    let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(4096);
    let ears = Ears::Headphones(HEADS[1]);
    let mut h = Hearing::new(tx, ears, Range::Normal, clips.clone());
    let mut m = Mixer::new(ears, RATE, clips.clone());
    let f = Frame::at(AT, [1.0, 0.0, 0.0]);
    let l = Listener { at: AT, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air };
    let mut next = 0.0;
    render(&mut m, seconds, |m, t| {
        if t >= next {
            next += 0.1;
            h.beat(f64::from(t), &l, &Nothing, &Flat, &NOON, &CALM);
            each(&mut h, &f, t);
            while let Ok(o) = rx.pop() {
                m.order(o);
            }
        }
    })
}
fn sides(pcm: &[f32]) -> (f32, f32) {
    (level(&channel(pcm, 2, 0)), level(&channel(pcm, 2, 1)))
}
/// The loudest tenth of a second, dB, of one channel.
fn loudest(pcm: &[f32], c: usize) -> f32 {
    let x = channel(pcm, 2, c);
    x.chunks(RATE as usize / 10).map(level).fold(-200.0, f32::max)
}

#[test]
fn each_gate_cue_plays_todays_clip_and_each_clip_of_the_table_is_there() {
    let clips = todays();
    for name in ALL {
        for n in [None, Some(1), Some(4), Some(7), Some(9)] {
            let (row, path, _) = of_cue(name, n, 5);
            assert!(clips.find(path).is_some(), "{name:?} {n:?}: {path}");
            assert!(TABLE.iter().any(|r| r.name == row), "{name:?}: no row {row}");
        }
    }
    for r in TABLE {
        if let Src::Clip(path) = r.src {
            assert!(clips.find(path).is_some(), "{}: {path}", r.name);
        }
    }
    // (As today's sounds.ts.)
    assert_eq!(of_cue(CueName::DhdInput, Some(3), 0), ("dhd key", "dhd/dhd_usual_3", From::Dhd));
    assert_eq!(of_cue(CueName::DhdChev, Some(9), 0).1, "stargate/chev_usual_7");
    assert_eq!(of_cue(CueName::DhdLock, None, 0).1, "stargate/chev_usual_7");
    assert_eq!(of_cue(CueName::TravelWormhole, None, 12).1, "stargate/teleport_6");
    assert_eq!(of_cue(CueName::TravelWormhole, Some(2), 12), ("through", "stargate/teleport_2", From::Body));
    assert_eq!(of_cue(CueName::StartAutoDial, None, 0).2, From::Screen);
}

#[test]
fn the_gate_is_heard_from_its_place_its_kawoosh_over_a_chevron_its_hum_hushed_by_the_iris_and_nothing_without_air() {
    let clips = todays();
    // (The gate 25 m east: on the right.)
    let gate = |f: &Frame| at(f, Vec3::new(25.0, 3.0, 0.0));
    let chevron = heard(&clips, EARTH, 2.5, |h, f, t| {
        if t == 0.0 {
            events::cue(h, CueName::DhdChev, Some(2), 0, &Stands::upright(gate(f), gate(f)));
        }
    });
    let (l, r) = sides(&chevron);
    let highs = |pcm: &[f32], c| band(&channel(pcm, 2, c), 2000.0, 8000.0, RATE);
    assert!(highs(&chevron, 1) - highs(&chevron, 0) > 4.0, "chevron left {l:.1} right {r:.1}");
    let kawoosh = heard(&clips, EARTH, 2.5, |h, f, t| {
        if t == 0.0 {
            events::cue(h, CueName::GateOpen, None, 0, &Stands::upright(gate(f), gate(f)));
        }
    });
    let _ = (l, r);
    let (k, c) = (loudest(&kawoosh, 1), loudest(&chevron, 1));
    // (By its loudest tenth of a second, as their files have them: 2.7 dB over the first chevron, 1.7 over the fourth. It is longer and deeper: all of it far over.)
    let whole = |pcm: &[f32]| level(&channel(pcm, 2, 1));
    assert!(k > c + 1.0 && whole(&kawoosh) > whole(&chevron) + 4.0, "kawoosh {k:.1} {:.1} chevron {c:.1} {:.1}", whole(&kawoosh), whole(&chevron));
    // (The iris shut over the hum at 2.5 s: the half second before against the half second after, before the ear gets used to it.)
    let mut g = GateLoops::default();
    let hum = heard(&clips, EARTH, 3.1, |h, f, t| g.set(h, &GateNow { at: gate(f), wormhole: true, iris: t > 2.45, alarm: None, ring: None }));
    let right = channel(&hum, 2, 1);
    let s = RATE as usize;
    let (open, shut) = (level(&right[2 * s..s * 5 / 2]), level(&right[s * 26 / 10..s * 31 / 10]));
    // (20 dB in the world, 8 out in the Normal range; the loop's own swell some 2 either way.)
    assert!(open > -50.0 && open - shut > 4.5, "the hum open {open:.1}, behind the iris {shut:.1}");
    let none = heard(&clips, NO_AIR, 2.5, |h, f, t| {
        if t == 0.0 {
            events::cue(h, CueName::GateOpen, None, 0, &Stands::upright(gate(f), gate(f)));
        }
    });
    assert!(sides(&none).1 < -90.0, "a kawoosh without air: {:.1}", sides(&none).1);
}

#[test]
fn ones_own_steps_and_the_interface_are_heard_without_air_and_the_jumper_from_outside_and_aboard() {
    let clips = todays();
    let step = |air, ground| {
        let pcm = heard(&clips, air, 1.0, |h, _, t| {
            // (Itself, not the wind it is heard in.)
            h.layers = Layers::alone(Layer::Steps);
            if t == 0.0 {
                events::body(h, Body::Step, ground, 0.5, 0.0, None, 3);
            }
        });
        let x = channel(&pcm, 2, 0);
        (level(&x), band(&x, 3000.0, 10000.0, RATE), [300.0, 700.0, 1600.0, 3600.0].map(|lo| band(&x, lo, 2.2 * lo, RATE) - level(&x)))
    };
    let ((air, ..), (body, body_highs, _)) = (step(EARTH, Ground::Gravel), step(NO_AIR, Ground::Gravel));
    assert!(body > -70.0 && body < air, "a step through the body alone {body:.1}, with air {air:.1}");
    assert!(body_highs < step(EARTH, Ground::Gravel).1 - 10.0, "through the body, dull: {body_highs:.1}");
    // (By their colour, whatever their level.)
    let [rock, grass] = [Ground::Rock, Ground::Grass].map(|g| step(EARTH, g).2);
    let apart = rock.iter().zip(grass).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
    println!("rock {rock:.1?} and grass {grass:.1?}, apart by {apart:.1}");
    assert!(apart > 4.0, "rock {rock:.1?} and grass {grass:.1?} told apart");
    let chat = heard(&clips, NO_AIR, 1.0, |h, _, t| {
        if t == 0.0 {
            events::chat(h);
        }
    });
    assert!(loudest(&chat, 0) > -32.0, "the chat's note, without air {:.1}", loudest(&chat, 0));
    let jumper = |aboard| {
        let mut j = Jumper::default();
        let pcm = heard(&clips, EARTH, 2.0, |h, f, _| j.set(h, &JumperNow { up: 1.0, aboard, at: at(f, Vec3::new(0.0, 0.0, 20.0)), strain: 0.6, press: 0.05 }, 9));
        sides(&pcm[RATE as usize * 2..])
    };
    let (outside, aboard) = (jumper(false), jumper(true));
    assert!(outside.0 > -40.0 && aboard.0 > -50.0, "the jumper outside {outside:?}, aboard {aboard:?}");
    let _ = Alarm::Dialling;
}

/// Its engine started, then stopped, heard from its seat: it winds up from nothing and down to nothing, with no step as loud as itself; gone out of the hatch
/// as it runs, it is not started again; stopped and falling, the air over it is heard.
#[test]
fn the_jumper_s_engine_winds_up_and_down() {
    let clips = todays();
    let of = |air: Air, up: &dyn Fn(f32) -> f32, press: f32, out: f32| {
        let mut j = Jumper::default();
        let pcm = heard(&clips, air, 8.0, |h, f, t| j.set(h, &JumperNow { up: up(t), aboard: t < out, at: at(f, Vec3::new(0.0, 0.0, 3.0)), strain: 0.0, press }, 9));
        let each = |from: f32| level(&channel(&pcm[(from * RATE) as usize * 2..((from + 0.2) * RATE) as usize * 2], 2, 0));
        (0..38).map(|k| each(0.2 * k as f32)).collect::<Vec<_>>()
    };
    // (On at one second, up in 1.5; off at five, down in 2.2.)
    let wound = |t: f32| if t < 5.0 { ((t - 1.0) / 1.5).clamp(0.0, 1.0) } else { (1.0 - (t - 5.0) / 2.2).clamp(0.0, 1.0) };
    // (In space, where nothing else is heard.)
    let engine = of(NO_AIR, &wound, 0.0, 99.0);
    println!("each fifth of a second, dB: {engine:.0?}");
    let runs = engine[20];
    assert!(runs > -60.0 && engine[3] < runs - 30.0 && engine[37] < runs - 30.0, "heard as it runs, not before nor after");
    assert!([7, 9, 28].iter().all(|&k| (runs - 25.0..runs + 6.0).contains(&engine[k])), "heard as it winds");
    let hatch = of(EARTH, &|_| 1.0, 0.0, 4.0);
    println!("out of the hatch at four seconds: {:.0?}", &hatch[17..]);
    // (Louder out of it, till the ear is used to it; never from nothing again.)
    assert!(hatch[20..].iter().all(|l| *l > hatch[37] - 4.0), "it goes on as it went");
    // (By itself, with nothing else to be heard.)
    let (none, falls) = (of(NO_AIR, &|_| 0.0, 0.0, 99.0), of(NO_AIR, &|_| 0.0, 0.8, 99.0));
    println!("its engine off, fallen through air: {:.0} dB; not: {:.0}", falls[20], none[20]);
    assert!(falls[20] > -60.0 && none[20] < -200.0, "the air over it, its engine off");
}

/// Eyes shut in the jumper's cabin: its engines pushing are told from its coasting; its change of mode is one low note, gone in two seconds. From outside, the air it
/// goes through is told from space; in its cabin there is a trace of it at the most (the owner, 2026-12-25).
#[test]
fn the_jumper_s_speed_is_told_by_ear() {
    let clips = todays();
    let of = |aboard: bool, strain: f32, press: f32| {
        let mut j = Jumper::default();
        let pcm = heard(&clips, EARTH, 3.0, |h, f, _| j.set(h, &JumperNow { up: 1.0, aboard, at: at(f, Vec3::new(0.0, 0.0, 15.0)), strain, press }, 9));
        let one = channel(&pcm[RATE as usize * 2..], 2, 0);
        (level(&one), band(&one, 250.0, 1200.0, RATE), band(&one, 2000.0, 6000.0, RATE))
    };
    let (coasts, pushes, dives) = (of(true, 0.0, 0.0), of(true, 1.0, 0.0), of(true, 0.0, 1.0));
    let (by, through) = (of(false, 0.0, 0.0), of(false, 0.0, 1.0));
    println!(
        "dB, all of it, its middle and its highs: coasting in space {coasts:.1?}, pushed there {pushes:.1?}, coasting through thick air {dives:.1?}; from outside {by:.1?}, through thick air {through:.1?}"
    );
    assert!(pushes.0 > coasts.0 + 4.0, "pushed {pushes:?}, coasting {coasts:?}");
    assert!(dives.0 < coasts.0 + 1.5 && dives.1 < coasts.1 + 1.5, "a trace at the most: in the air {dives:?}, in space {coasts:?}");
    // (Told by its hiss and its drive held against the air; that the wind is under the engine: `craft.rs`.)
    assert!(through.2 > by.2 + 3.0 && through.0 < by.0 + 8.0, "from outside: in the air {through:?}, in space {by:?}");
    let j = Jumper::default();
    let with = |notes: bool| {
        let pcm = heard(&clips, EARTH, 3.0, |h, _, t| {
            if t == 0.0 && notes {
                j.mode(h, 49.0, 1);
            }
        });
        [0.6, 2.4].map(|from: f32| level(&channel(&pcm[(from * RATE) as usize * 2..((from + 0.2) * RATE) as usize * 2], 2, 0)))
    };
    let (note, none) = (with(true), with(false));
    println!("the note at its height, then two seconds on: {note:.1?}; without it {none:.1?}");
    assert!(note[0] > none[0] + 5.0 && note[0] < pushes.0 + 8.0 && (note[1] - none[1]).abs() < 1.0, "{note:?}, without it {none:?}");
}

/// The mixer takes nothing for a while (its device stands still): what is said once reaches it all the same when it goes on, in its order; nothing heard once is kept for then.
#[test]
fn what_is_said_once_reaches_a_mixer_that_was_behind() {
    // (Behind after it took some; and from the very first, a device that wakes late: it is told that there is one.)
    behind(false);
    behind(true);
}
fn behind(from_the_first: bool) {
    let (tx, mut rx) = rtrb::RingBuffer::new(64);
    let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
    let l = Listener { at: [0.0; 3], ahead: [0.0, 0.0, 1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
    let beats = |h: &mut Hearing, from: usize, to: usize| (from..to).for_each(|k| h.beat(k as f64 / 60.0, &l, &Nothing, &Flat, &NOON, &CALM));
    let mut takes = || -> Vec<&str> {
        std::iter::from_fn(|| rx.pop().ok())
            .filter_map(|o| match o {
                Order::Ride(Told::Begins(..)) => Some("begins"),
                Order::Ride(Told::Over) => Some("over"),
                Order::Start(..) => Some("starts"),
                Order::Stop(_) => Some("stops"),
                _ => None,
            })
            .collect()
    };
    h.ride(Told::Begins(4));
    beats(&mut h, 0, 2);
    let mut said = if from_the_first { Vec::new() } else { takes() };
    if from_the_first {
        h.is_played();
    }
    beats(&mut h, 2, 200);
    let t = h.play("engine", Some([0.0, 0.0, 5.0]), 0.0, Gen::Wind(Wind::new(1, 5.0)), true);
    h.ride(Told::Over);
    for _ in 0..40 {
        events::body(&mut h, Body::Step, Ground::Grass, 0.5, 0.0, None, 1);
    }
    beats(&mut h, 200, 400);
    h.stop(t);
    for k in 0..200 {
        said.extend(takes());
        beats(&mut h, 400 + k, 401 + k);
    }
    assert_eq!(said, ["begins", "starts", "over", "stops"]);
}

/// A sprint through tall grass by a river at night, eighteen things sounding on round one: every footfall has its voice.
#[test]
fn no_step_is_lost_where_much_is_heard() {
    let clips = todays();
    let mut lost = (0, 0);
    heard(&clips, EARTH, 6.0, |h, f, t| {
        if t == 0.0 {
            for k in 0..18 {
                let a = k as f32 * 0.7;
                h.play("bank", Some(at(f, Vec3::new(6.0 * a.sin(), 0.0, 6.0 * a.cos()))), 20.0, Gen::Wind(sound::made::Wind::new(k + 1, 5.0)), true);
            }
            lost.0 = h.unplayed;
        }
        // (A foot down each 0.3 s, all that goes with it.)
        let (k, foot) = ((t * 10.0).round() as u32, Some(at(f, Vec3::new(0.2, -1.6, 0.0))));
        if k % 3 == 0 {
            for did in [Body::Ball, Body::Push, Body::Cloth, Body::Gear] {
                events::body(h, did, Ground::Grass, 0.9, 0.0, foot, k);
            }
            events::brushed(h, 1.0, 0.9, foot, k);
        }
        lost.1 = h.unplayed;
    });
    assert_eq!(lost.0, lost.1, "steps with no voice");
}

/// The screens' own: a press, a bar's tick, a screen opened and shut: soft, the tick the softest, each over within half a second, heard with no air at all.
#[test]
fn the_screens_are_heard_softly_and_briefly() {
    let clips = todays();
    let mut most = Vec::new();
    for did in [HitKind::Tick, HitKind::Press, HitKind::Opens, HitKind::Shuts] {
        let pcm = heard(&clips, NO_AIR, 1.2, |h, _, t| {
            if t == 0.0 {
                events::on_screen(h, did, 3);
            }
        });
        let one = channel(&pcm, 2, 0);
        let after = level(&one[(0.6 * RATE) as usize..]);
        println!("{did:?}: its loudest tenth {:.1} dB, after half a second {after:.0}", loudest(&pcm, 0));
        assert!(after < -75.0, "{did:?} lasts");
        most.push(loudest(&pcm, 0));
    }
    assert!(most[1..].iter().all(|l| (-42.0..-24.0).contains(l) && *l > most[0]) && most[0] > -58.0, "{most:.1?}");
}
