//! The jumper heard: what is made of it once, unlike from its two sides, with no seam and nothing heard to come round; wide from its seat, whole from outside it, in
//! space too for who flies it; its moments each when it does them.
use std::sync::Arc;

use base::glam::Vec3;
use sound::RATE;
use sound::beds::{BARE, Land, Patch};
use sound::clips::Clips;
use sound::craft::{Does, Engine, Ship, Shot};
use sound::ears::{Ears, HEADS, Layout};
use sound::events::{Jumper, JumperNow, More};
use sound::frame::Frame;
use sound::life::Moment;
use sound::loudness::Range;
use sound::place::{Air, EARTH, NO_AIR, Nothing};
use sound::render::{Between, band, channel, level, longest_gap, worst_click};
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
fn made() -> Arc<Clips> {
    static MADE: std::sync::OnceLock<Arc<Clips>> = std::sync::OnceLock::new();
    MADE.get_or_init(|| Arc::new(Clips::default().made())).clone()
}
const PARKED: Does = Does { on: false, pods: 0.0, ramp: 0.0, lamps: [false; 4], slide: 0.0, door: 0.0, down: false };
/// How the jumper is at a time.
struct Is {
    now: JumperNow,
    more: More,
    does: Does,
}
/// In it (or so far behind it, looking the way it goes), `each` telling how it is at each beat.
fn flown(ears: Ears, air: Air, behind: f32, seconds: f32, mut each: impl FnMut(f32) -> Is) -> Vec<f32> {
    let mut b = Between::new(ears, Range::Normal, made(), RATE);
    let f = Frame::at(AT, [1.0, 0.0, 0.0]);
    let l = Listener { at: AT, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air };
    let mut j = Jumper::default();
    b.render(seconds, |h, t| {
        h.beat(t, &l, &Nothing, &Flat, &NOON, &STILL);
        let mut is = each(t as f32);
        is.now.at = f.planet(Vec3::new(0.0, 0.0, behind));
        j.more(More { left: f.planet_way(-Vec3::X), nose: f.planet_way(Vec3::Z), ..is.more });
        j.set(h, &is.now, 77);
        j.does(h, &is.now, is.does);
    })
}
fn is(aboard: bool, strain: f32, pods: f32) -> Is {
    let now = JumperNow { up: 1.0, aboard, at: [0.0; 3], strain, press: 0.0 };
    Is { now, more: More { pods: Some(pods), followed: !aboard, ..More::default() }, does: Does { on: true, ..PARKED } }
}
const PHONES: Ears = Ears::Headphones(HEADS[1]);
/// From its second second on: what comes and goes as it begins left out.
fn on(pcm: &[f32], ch: usize) -> &[f32] {
    &pcm[2 * RATE as usize * ch..]
}
fn alike(pcm: &[f32]) -> f32 {
    let of = |c| {
        let mut hp = sound::dsp::Biquad::new(sound::dsp::Kind::High, 150.0, 0.7, RATE);
        let mut x = channel(pcm, 2, c);
        hp.block(&mut x);
        x
    };
    let (l, r) = (of(0), of(1));
    let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| f64::from(x * y)).sum::<f64>();
    (0..48).map(|k| dot(&l[k..], &r[..r.len() - k]).max(dot(&r[k..], &l[..l.len() - k]))).fold(0.0, f64::max) as f32 / (dot(&l, &l) * dot(&r, &r)).sqrt() as f32
}
const OCTAVES: [f32; 8] = [45.0, 90.0, 180.0, 355.0, 710.0, 1400.0, 2800.0, 5600.0];
fn octaves(x: &[f32]) -> [f32; 8] {
    OCTAVES.map(|lo| band(x, lo, 2.0 * lo, RATE))
}
fn of(name: &str) -> Vec<f32> {
    let clips = made();
    let k = clips.find(name).unwrap_or_else(|| panic!("{name}: not made; {:?}", clips.names));
    clips.pcm[k].clone()
}

#[test]
fn each_of_its_sounds_is_made_whole_and_unlike_from_its_two_sides() {
    let began = std::time::Instant::now();
    let clips = made();
    println!("made in {:.2} s, one after another", began.elapsed().as_secs_f32());
    for (k, name) in clips.names.iter().enumerate() {
        let x = &clips.pcm[k];
        let most = x.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        println!("{name:>22}: {:5.2} s, {:6.1} dB, peak {most:.2}, octaves from 45 Hz {:.0?}", clips.seconds(k), level(x), octaves(x));
        assert!(x.iter().all(|v| v.is_finite()) && most > 0.05 && most < 1.6, "{name}");
    }
    let jumper = ["hum", "drive", "powers up", "powers down", "pods out", "pods in", "ramp", "ramp stops"].map(|n| Ship::Jumper.recording(n));
    let teltak = ["hum", "drive", "powers up", "powers down", "pods out", "pods in", "ramp", "ramp stops", "slide", "door", "settles"].map(|n| Ship::Teltak.recording(n));
    for name in jumper.iter().chain(&teltak) {
        let (l, r) = (of(&format!("{name} 0")), of(&format!("{name} 1")));
        let both: Vec<f32> = l.iter().zip(&r).flat_map(|(a, b)| [*a, *b]).collect();
        let same = alike(&both);
        println!("{name}: its two sides alike {same:.2}");
        assert!(same < 0.6, "{name}: {same}");
    }
    assert!((of("jumper/ramp 0").len() as f32 / RATE - 3.0).abs() < 0.05, "its ramp goes for three seconds");
}

/// What lasts goes round with no step in it, and nothing in it comes back before the end (the web's was one stretch of 2.25 s, over and over).
#[test]
fn what_lasts_has_no_seam_and_does_not_come_back() {
    for name in ["jumper/hum 0", "jumper/hum 1", "jumper/drive 0", "jumper/drive 1", "teltak/hum 0", "teltak/hum 1", "teltak/drive 0", "teltak/drive 1"] {
        let x = of(name);
        let step = x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
        // (Over its seam: no larger a step, nor a sharper bend, than anywhere else.)
        let round: Vec<f32> = x[x.len() - 480..].iter().chain(&x[..480]).copied().collect();
        let bend = |x: &[f32]| x.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0f32, f32::max);
        let still = |x: &[f32]| x.chunks_exact(120).map(|c| level(&c.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>())).fold(0.0f32, f32::min);
        assert!(bend(&round) <= bend(&x) && still(&round) > still(&x) - 3.0, "{name}: {} {}, {} {}", bend(&round), bend(&x), still(&round), still(&x));
        let seam = (x[0] - x[x.len() - 1]).abs();
        // (How like itself it is so long after, by how loud its upper noise is: as its notes last, they are always like themselves.)
        let loud: Vec<f32> = x.chunks(1200).map(level).collect();
        let mean = loud.iter().sum::<f32>() / loud.len() as f32;
        let like = |by: usize| {
            let (a, b) = (&loud[..loud.len() - by], &loud[by..]);
            let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| (x - mean) * (y - mean)).sum::<f32>();
            dot(a, b) / (dot(a, a) * dot(b, b)).sqrt()
        };
        let most = (30..loud.len() / 2).map(like).fold(0.0f32, f32::max);
        println!("{name}: {:.1} s, its largest step {step:.3}, over its seam {seam:.3}; most like itself later {most:.2}", x.len() as f32 / RATE);
        assert!(seam <= step && most < 0.6, "{name}: {seam} {step} {most}");
    }
}

#[test]
fn it_is_wide_from_its_seat_and_whole_from_outside_it_in_space_too() {
    let (seat, pushed) = (flown(PHONES, NO_AIR, 0.0, 6.0, |_| is(true, 0.1, 0.0)), flown(PHONES, NO_AIR, 0.0, 6.0, |_| is(true, 0.9, 1.0)));
    let after = flown(PHONES, NO_AIR, 14.0, 6.0, |_| is(false, 0.9, 1.0));
    let open = flown(PHONES, NO_AIR, 0.0, 6.0, |_| {
        let mut i = is(true, 0.1, 0.0);
        i.more.open = 1.0;
        i
    });
    let told = [("hovering, from its seat", &seat), ("flown hard, from its seat", &pushed), ("flown hard, from behind it", &after), ("its ramp down", &open)].map(|(name, pcm)| {
        let x = channel(on(pcm, 2), 2, 0);
        let (l, a, o) = (level(&x), alike(on(pcm, 2)), octaves(&x));
        println!("{name}: {l:.1} dB, the ears alike {a:.2}, octaves from 45 Hz {o:.0?}, worst click {:.3}", worst_click(&x));
        (l, a, o)
    });
    // (All of it from one place, as it was, the ears were wholly alike.)
    assert!(told[0].1 < 0.7 && told[1].1 < 0.7, "wide in its seat: {} {}", told[0].1, told[1].1);
    assert!(told[2].0 > -45.0 && told[2].2[6] > told[1].2[6] + 7.0, "whole from outside, dull from within: {:?} {:?}", told[2].2, told[1].2);
    assert!(told[3].2[6] > told[0].2[6] + 4.0, "its ramp down lets it in: {:?} {:?}", told[3].2, told[0].2);
    // (On speakers it is on both sides.)
    let two = flown(Ears::Speakers(Layout::Stereo), NO_AIR, 0.0, 4.0, |_| is(true, 0.1, 0.0));
    let (l, r) = (level(&channel(on(&two, 2), 2, 0)), level(&channel(on(&two, 2), 2, 1)));
    println!("on two speakers {l:.1} and {r:.1}");
    assert!((l - r).abs() < 3.0);
}

/// Its power, its pods, its ramp and its lamps: each as it begins, once.
#[test]
fn it_is_heard_once_as_it_does_each_thing() {
    let heard = |was: Does, now: Does| {
        let mut all = Vec::new();
        Does::heard(&was, &now, |s| all.push(s));
        all
    };
    let on = Does { on: true, ..PARKED };
    let ramp = |ramp| Does { ramp, ..PARKED };
    let pods = |pods| Does { pods, ..on };
    assert_eq!(heard(PARKED, on), [Shot::PowersUp]);
    assert_eq!(heard(on, PARKED), [Shot::PowersDown]);
    assert_eq!((heard(on, pods(0.1)), heard(pods(0.1), pods(0.5)), heard(pods(0.5), on)), (vec![Shot::PodsOut], vec![], vec![]));
    assert_eq!((heard(on, pods(-0.1)), heard(pods(0.4), pods(-0.1))), (vec![Shot::PodsIn], vec![Shot::PodsIn]));
    assert_eq!((heard(PARKED, ramp(0.1)), heard(ramp(0.3), ramp(-0.1)), heard(ramp(0.2), PARKED)), (vec![Shot::Ramp], vec![Shot::Ramp], vec![Shot::RampStops]));
    let down = Does { down: true, ..on };
    assert_eq!((heard(on, down), heard(down, on), heard(PARKED, Does { on: false, ..down })), (vec![Shot::Settles], vec![], vec![]));
    let lit = Does { lamps: [true, false, false, true], ..PARKED };
    assert_eq!((heard(PARKED, lit), heard(lit, PARKED)), (vec![Shot::LampsAft, Shot::LampsDash], vec![]));
}

/// From the cabin on a still day, its engine off: each is heard over nothing, as long as it is, and nothing before the first told.
#[test]
fn its_moments_are_heard_from_the_cabin() {
    let of = |did: Does| {
        let pcm = flown(PHONES, NO_AIR, 0.0, 4.5, |t| Is {
            now: JumperNow { up: 0.0, aboard: true, at: [0.0; 3], strain: 0.0, press: 0.0 },
            more: More::default(),
            does: if (0.5..3.5).contains(&t) { did } else { PARKED },
        });
        let x = channel(&pcm, 2, 0);
        let each: Vec<f32> = x.chunks((0.25 * RATE) as usize).map(level).collect();
        (each, alike(&pcm[(0.5 * RATE) as usize * 2..(1.8 * RATE) as usize * 2]))
    };
    for (name, did, till) in [
        ("its power", Does { on: true, ..PARKED }, 2.6),
        ("its pods out", Does { pods: 0.2, ..PARKED }, 3.0),
        ("its ramp down", Does { ramp: 0.2, ..PARKED }, 3.5),
        ("its lamps aft", Does { lamps: [true, false, false, false], ..PARKED }, 1.0),
        ("its lamps fore", Does { lamps: [false, true, false, false], ..PARKED }, 1.0),
        ("its side lamps", Does { lamps: [false, false, true, false], ..PARKED }, 1.6),
        ("its dashboard", Does { lamps: [false, false, false, true], ..PARKED }, 1.2),
    ] {
        let (each, same) = of(did);
        println!("{name}: each quarter of a second {each:.0?}; the ears alike {same:.2}");
        let runs = &each[2..(till / 0.25) as usize];
        assert!(each[0] < -90.0 && runs.iter().fold(-200.0f32, |a, v| a.max(*v)) > -48.0, "{name}: {each:.0?}");
        assert!(same < 0.9, "{name}: from one place, {same}");
    }
    // (Its ramp, at its stop: over at once but for its clunk.)
    let (each, _) = of(Does { ramp: 0.2, ..PARKED });
    assert!(each[14] > -60.0 && each[17] < each[14] - 15.0, "{each:.0?}");
}

/// Sat down and up, seen from outside and back, it goes on as it went.
#[test]
fn it_goes_on_from_one_view_to_the_other() {
    let pcm = flown(PHONES, EARTH, 14.0, 6.0, |t| is(!(2.0..4.0).contains(&t), 0.4, 1.0));
    let x = channel(&pcm, 2, 0);
    println!("its longest gap {:.3} s, its worst click {:.3}", longest_gap(&x[RATE as usize..], RATE), worst_click(&x[RATE as usize..]));
    assert!(longest_gap(&x[RATE as usize..], RATE) < 0.02);
}

/// What was heard once lets its voice go as it is over: steps and moments did not pile up till nothing else had one.
#[test]
fn what_is_over_is_let_go() {
    let mut b = Between::new(PHONES, Range::Normal, made(), RATE);
    let f = Frame::at(AT, [1.0, 0.0, 0.0]);
    let l = Listener { at: AT, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
    let (mut j, mut most, mut left) = (Jumper::default(), 0, 0);
    let mut next = 0.0;
    b.render(20.0, |h, t| {
        // (By a clock that began long before, as the game's.)
        h.beat(1000.0 + t, &l, &Nothing, &Flat, &NOON, &STILL);
        let now = is(true, 0.0, 0.0);
        j.set(h, &now.now, 1);
        j.does(h, &now.now, if t > 1.0 { now.does } else { PARKED });
        if t >= next && t < 10.0 {
            next += 0.5;
            sound::events::body(h, sound::events::Body::Step, sound::foley::Ground::Metal, 0.5, 0.0, None, 3);
        }
        let n = h.told().iter().filter(|s| s.spl > 0.0).count();
        (most, left) = (most.max(n), n);
    });
    println!("at once at the most {most}, ten seconds after the last {left}");
    assert!(most < 14 && left <= 2 + 1, "{most} {left}");
}

/// The air torn past it, from outside: louder and higher the faster it goes, in gusts, never the same from its two sides; none as it stands. In its cabin a trace, far
/// under its engine at rest.
#[test]
fn the_air_is_torn_past_it_outside_and_a_trace_in_its_cabin() {
    let clips = made();
    let of = |aboard: bool, up: f32, fast: f32| {
        let side = |k: usize| {
            let mut e = Engine::new(&clips, k, aboard, 77, RATE);
            (e.up, e.press, e.pods) = (up, fast * fast, 1.0);
            let mut x = vec![0.0; 6 * RATE as usize / 128 * 128];
            x.chunks_exact_mut(128).for_each(|c| {
                e.fill(c, &clips, RATE);
            });
            x.split_off(RATE as usize)
        };
        (side(0), side(1))
    };
    let mut was = (-200.0f32, 0.0f32);
    for fast in [0.1, 0.3, 0.6, 1.0] {
        let (l, r) = of(false, 0.0, fast);
        // (Its middle: as many dB over it as under; and how it swells, each twentieth of a second.)
        let (loud, high) = (level(&l), band(&l, 1400.0, 11_000.0, RATE) - band(&l, 45.0, 700.0, RATE));
        let each: Vec<f32> = l.chunks((0.05 * RATE) as usize).map(level).collect();
        let mean = each.iter().sum::<f32>() / each.len() as f32;
        let swells = (each.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / each.len() as f32).sqrt();
        let same = alike(&l.iter().zip(&r).flat_map(|(a, b)| [*a, *b]).collect::<Vec<_>>());
        println!("{fast}: {loud:.1} dB, its highs {high:+.1} over its lows, swells {swells:.1} dB, its two sides alike {same:.2}");
        assert!(loud > was.0 + 3.0 && (was.0 < -199.0 || high > was.1 + 1.0), "faster, louder and higher: {loud} {high} after {was:?}");
        assert!(swells > 1.4 && same < 0.2, "{fast}: gusts {swells}, alike {same}");
        was = (loud, high);
    }
    assert!(level(&of(false, 0.0, 0.0).0) < -150.0, "none as it stands");
    // (The owner, 2026-12-28: from outside, the wind quieter, its engine over it.)
    let (engine, wind) = (level(&of(false, 1.0, 0.0).0), level(&of(false, 0.0, 0.75).0));
    println!("from outside: its engine coasting {engine:.1} dB, the air at three quarters of its speed {wind:.1}");
    assert!(engine > wind + 1.0, "its engine over the wind: {engine} {wind}");
    // (Nor does it sink as it goes faster, its drive held against the air.)
    let (fast, torn) = (level(&of(false, 1.0, 1.0).0), level(&of(false, 0.0, 1.0).0));
    println!("at its most speed {fast:.1} dB, the air alone {torn:.1}");
    assert!(fast > engine + 1.0 && fast > torn + 3.0, "as loud as it goes faster: {fast} after {engine}, the air {torn}");
    let (rest, most) = (level(&of(true, 1.0, 0.0).0), level(&of(true, 1.0, 1.0).0));
    println!("in its cabin, coasting: {rest:.1} dB in space, {most:.1} at its most in the air");
    assert!(most < rest + 1.0, "a trace: {most} over {rest}");
}
