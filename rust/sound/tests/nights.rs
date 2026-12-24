//! The night's callers, as proposed (docs/systems/sounds-proposed.md): no window, no world, no device.
use std::sync::Arc;

use base::glam::Vec3;
use base::stream::Stream;
use rules::environment::Biome;
use rules::system::Life;
use sound::RATE;
use sound::beds::{BARE, Land, Of, Patch, Water, within};
use sound::calls::{ChorusKind, Phrase, Pulse, SongKind, call_of};
use sound::clips::Clips;
use sound::covers::{COVERS, lot_of};
use sound::ears::{Ears, Layout};
use sound::layers::{Place, Voice as Named};
use sound::life::{Moment, Warmth, pace};
use sound::loudness::Range;
use sound::made::Gen;
use sound::mixer::Order;
use sound::nights::{Bird, Caller, Voice, nature};
use sound::place::{EARTH, Nothing};
use sound::proposed::{Proposed, Proposition, Set, read, written};
use sound::render::{longest_gap, worst_click};
use sound::score::{Hearing, Listener, World};
use sound::wind::Spot;

fn played(mut g: Gen, seconds: f32) -> Vec<f32> {
    let clips = Clips::default();
    let (mut all, mut out) = (Vec::new(), [0.0; 128]);
    while (all.len() as f32) < seconds * RATE {
        let on = g.fill(&mut out, &clips, RATE);
        all.extend(out);
        if !on {
            break;
        }
    }
    all
}
/// dBFS over its loudest tenth of a second: how loud it is while it calls, however seldom.
fn calling(x: &[f32]) -> f32 {
    let of = |k: usize| x[k..].iter().take(4800).map(|v| v * v).sum::<f32>() / 4800.0;
    10.0 * (0..x.len().saturating_sub(4800)).step_by(1200).map(of).fold(1e-18, f32::max).log10()
}
/// When it calls: the times its loudness passes a share of its most, s, tenths of a second apart or more.
fn begins(x: &[f32]) -> Vec<f32> {
    let env: Vec<f32> = x.chunks(480).map(|c| c.iter().map(|v| v.abs()).fold(0.0, f32::max)).collect();
    let most = env.iter().copied().fold(0.0, f32::max);
    let mut at = Vec::new();
    let mut quiet = 99;
    for (k, e) in env.iter().enumerate() {
        if *e > 0.25 * most {
            if quiet >= 10 {
                at.push(k as f32 * 0.01);
            }
            quiet = 0;
        } else {
            quiet += 1;
        }
    }
    at
}
fn caller(v: Voice, kind: ChorusKind, seed: u32, which: u32, celsius: f32, warmth: Warmth) -> Caller {
    Caller::new((v, nature(v)), call_of(kind, &mut Stream::new(seed, 1)), (seed, which), 0.0, pace(warmth, celsius))
}

#[test]
fn each_calls_near_its_level_and_has_no_click() {
    let mut off = Vec::new();
    for (v, kind) in [(Voice::Cricket, ChorusKind::Crickets), (Voice::BushCricket, ChorusKind::Katydids), (Voice::Frog, ChorusKind::Frogs)] {
        for seed in 1..9 {
            let x = played(Gen::Caller(caller(v, kind, seed, 0, 20.0, Warmth::None)), 40.0);
            let (l, c) = (calling(&x), call_of(kind, &mut Stream::new(seed, 1)));
            println!(
                "{v:?} {seed} ({:?}, {:.0} Hz, {} pulses at {:.0}/s): {l:.1} dBFS as it calls, worst step {:.0} dB, longest gap {:.1} s, peak {:.2}",
                c.pulse,
                c.hz,
                c.pulses,
                c.rate,
                worst_click(&x),
                longest_gap(&x, RATE),
                x.iter().fold(0.0f32, |a, b| a.max(b.abs()))
            );
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0));
            off.push((v, seed, l + 20.0));
        }
    }
    for (v, kind, pitch) in [(Voice::Owl, SongKind::Hoot, 420.0), (Voice::Nightjar, SongKind::Churr, 1050.0)] {
        for seed in 1..5 {
            // (A bird sings by its row as today's phrase does: held against that.)
            let today = calling(&played(Gen::Phrase(Phrase::new(kind, pitch, seed)), 30.0));
            let x = played(Gen::Bird(Bird::new((v, nature(v)), pitch, (seed, 3))), 30.0);
            let l = calling(&x);
            let peak = x.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            println!("{v:?} {seed}: {l:.1} dBFS as it calls, today's {today:.1}; {:.1} s, worst step {:.0} dB, peak {peak:.2}", x.len() as f32 / RATE, worst_click(&x));
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0));
            off.push((v, seed, l - today));
        }
    }
    assert!(off.iter().all(|o| o.2.abs() < 4.0), "dB from the nominal level: {off:.1?}");
}

#[test]
fn a_cricket_chirps_quicker_in_the_warmth_and_a_frog_answers_its_neighbour() {
    // (A chirper's, not one that trills on.)
    let seed = (1..99).find(|s| call_of(ChorusKind::Crickets, &mut Stream::new(*s, 1)).pulses < 20).unwrap();
    let often = |celsius| begins(&played(Gen::Caller(caller(Voice::Cricket, ChorusKind::Crickets, seed, 0, celsius, Warmth::Dolbear)), 60.0)).len();
    let (cool, warm) = (often(12.0), often(24.0));
    println!("a cricket's chirps in a minute: {cool} at 12 degrees, {warm} at 24");
    assert!(warm as f32 > 1.5 * cool as f32 && cool > 5);
    // (Two frogs of a water: the second calls in the first's silences.)
    let seed = (1..99).find(|s| call_of(ChorusKind::Frogs, &mut Stream::new(*s, 1)).pulse == Pulse::Tone).unwrap();
    let [a, b] = [0, 1].map(|k| begins(&played(Gen::Caller(caller(Voice::Frog, ChorusKind::Frogs, seed, k, 20.0, Warmth::Some)), 60.0)));
    let near = b.iter().filter_map(|t| a.iter().map(|u| (t - u).abs()).min_by(f32::total_cmp)).collect::<Vec<_>>();
    let beat = a.windows(2).map(|w| w[1] - w[0]).fold(f32::INFINITY, f32::min);
    let answers = near.iter().filter(|d| **d > 0.25 * beat).count() as f32 / near.len() as f32;
    println!("a frog calls each {beat:.2} s or so; its neighbour in its silences {:.0} % of the time, of {} calls", 100.0 * answers, near.len());
    assert!(answers > 0.9 && near.len() > 10);
}

/// A meadow with a pond to the east; its frogs, its crickets.
struct Meadow {
    at: [f32; 2],
    pond: bool,
}
impl Land for Meadow {
    fn at(&self, east: f32, north: f32) -> Patch {
        let (e, _) = (self.at[0] + east, self.at[1] + north);
        let k = COVERS.iter().position(|c| c.name == "meadows").unwrap();
        let wet = self.pond && e > 9.0 && e < 60.0;
        let p = Patch { water: if wet { Water::Lake } else { Water::Dry }, over: 0.08 * (9.0 - e), grass: COVERS[k].grass, of: Of::Cover(k as u8), ..BARE };
        within(if self.pond { p } else { Patch { over: f32::INFINITY, ..p } }, east.hypot(north))
    }
}
fn with(kinds: &[ChorusKind]) -> World {
    let k = COVERS.iter().position(|c| c.name == "meadows").unwrap();
    let of = |seed| World { biome: Biome::Forest, variant: None, lives: Life::Complex, habitability: 0.9, seed };
    (1..4000).map(of).find(|w| kinds.iter().all(|k2| lot_of(k, w).crowds.iter().flatten().any(|c| c.0.kind == *k2))).unwrap()
}
struct Night {
    h: Hearing,
    rx: rtrb::Consumer<Order>,
    t: f64,
}
impl Night {
    fn new(kinds: &[ChorusKind], proposed: Proposed) -> Night {
        let (tx, rx) = rtrb::RingBuffer::new(8192);
        let mut h = Hearing::new(tx, Ears::Speakers(Layout::Stereo), Range::Normal, Arc::new(Clips::default()));
        h.world(&with(kinds));
        h.proposed = proposed;
        Night { h, rx, t: 0.0 }
    }
    fn beat(&mut self, at: [f32; 2], pond: bool, celsius: f32) {
        self.t += 1.0 / 60.0;
        let l = Listener { at: [f64::from(at[0]), 1.7, -f64::from(at[1])], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
        let m = Moment { sun: -20.0, rising: Some(false), season: None, celsius, wind: 1.0 };
        let spot = Spot { breeze: 1.0, high: 1.7, rough: 0.05, rise: 0.0, from: Vec3::X };
        self.h.beat(self.t, &l, &Nothing, &Meadow { at, pond }, &m, &spot);
        while self.rx.pop().is_ok() {}
    }
    /// Where each near caller of a row is, from the ear.
    fn callers(&self, row: &str) -> Vec<Vec3> {
        self.h.told().iter().filter(|t| t.row.name == row).filter_map(|t| if let Place::At(at) = t.place { Some(at) } else { None }).collect()
    }
}
const NIGHT: Proposed = Proposed { night: Some(Set::OWN), wind: None, water: None, hides: None };

#[test]
fn frogs_are_at_the_water_s_edge_crickets_in_the_grass_and_none_in_the_cold_nor_in_the_game() {
    let both = [ChorusKind::Crickets, ChorusKind::Frogs];
    let after = |proposed, pond, celsius| {
        let mut n = Night::new(&both, proposed);
        for _ in 0..600 {
            n.beat([0.0; 2], pond, celsius);
        }
        // (Those near carry their kind: together over what is left of its wide chorus.)
        for (row, kind) in [("an insect", ChorusKind::Crickets), ("a frog", ChorusKind::Frogs)] {
            let sum = |near: bool| {
                let its = n.h.told().into_iter().filter(|t| t.voice == Named::Chorus(kind) && (t.row.name == row) == near);
                10.0 * its.map(|t| 10f32.powf(t.spl / 10.0)).sum::<f32>().max(1.0).log10()
            };
            let (near, wide) = (sum(true), sum(false));
            println!("  {row}: near {near:.1} dB, their wide chorus {wide:.1}");
            assert!(near == 0.0 || near > wide + 3.0, "{row}: {near} dB near under a chorus of {wide}");
        }
        (n.callers("an insect"), n.callers("a frog"))
    };
    let (insects, frogs) = after(NIGHT, true, 21.0);
    println!("by a pond at 21 degrees: insects {insects:.0?}, frogs {frogs:.0?}");
    assert!(insects.len() >= 2 && frogs.len() >= 2 && insects.len() + frogs.len() <= 9);
    // (Halfway to the first place asked in the water: its edge within a few steps.)
    assert!(frogs.iter().all(|f| (f.x - 9.0).abs() < 4.0), "a frog off the water's edge");
    assert!(insects.iter().all(|i| i.x < 13.0), "a cricket in the water");
    let (insects, frogs) = after(NIGHT, false, 21.0);
    println!("on a dry meadow: insects {insects:.0?}");
    assert!(!insects.is_empty() && frogs.is_empty(), "a frog on dry ground");
    // (All round, not in a heap.)
    let apart = |a: &Vec3| insects.iter().filter(|b| *b != a).map(|b| b.distance(*a)).fold(f32::INFINITY, f32::min);
    assert!(insects.len() >= 3 && insects.iter().all(|a| apart(a) > 2.0) && insects.iter().any(|i| i.x > 0.0) && insects.iter().any(|i| i.x < 0.0), "crickets in a heap");
    let (insects, frogs) = after(NIGHT, true, 4.0);
    assert!(insects.is_empty() && frogs.is_empty(), "a cricket or a frog under 5 degrees");
    let (insects, frogs) = after(Proposed::default(), true, 21.0);
    assert!(insects.is_empty() && frogs.is_empty(), "the game has them");
}

#[test]
fn they_stay_where_they_are_as_one_walks_and_one_come_near_is_silent() {
    let mut n = Night::new(&[ChorusKind::Crickets], NIGHT);
    for _ in 0..300 {
        n.beat([0.0; 2], false, 21.0);
    }
    let first = n.callers("an insect");
    let to = *first.iter().min_by(|a, b| a.length().total_cmp(&b.length())).unwrap();
    let (far, way) = (to.with_y(0.0).length(), to.with_y(0.0).normalize());
    // (Up to it at a walk, and by it.)
    let mut nearest = f32::INFINITY;
    let mut at = [0.0f32; 2];
    while at[0].hypot(at[1]) < far - 0.5 {
        at = [at[0] + way.x * 1.3 / 60.0, at[1] + way.z * 1.3 / 60.0];
        n.beat(at, false, 21.0);
        let now = n.callers("an insect");
        let its = now.iter().map(|c| (Vec3::new(c.x + at[0], 0.0, c.z + at[1]) - to.with_y(0.0)).length()).fold(f32::INFINITY, f32::min);
        assert!(its < 0.3, "it moved {its} m, or is gone");
        nearest = nearest.min(now.iter().map(|c| c.with_y(0.0).length()).fold(f32::INFINITY, f32::min));
    }
    println!("a cricket {far:.1} m off walked up to, {nearest:.1} m at the nearest");
    assert!(nearest < 1.0);
    // (What it is told as one comes: silent, then on again.)
    let mut c = caller(Voice::Cricket, ChorusKind::Crickets, 3, 0, 21.0, Warmth::Dolbear);
    c.hushed = true;
    assert!(played(Gen::Caller(c), 20.0).iter().all(|x| *x == 0.0));
    c.hushed = false;
    assert!(played(Gen::Caller(c), 40.0).iter().any(|x| x.abs() > 0.01));
}

#[test]
fn the_night_is_proposed_in_words_too() {
    let p = read("night frog\nmany 6\nnear 4 30\nhushes 8\n").unwrap();
    let Proposition::Night(s) = p else { panic!("{p:?}") };
    assert_eq!(s.among(Voice::Frog, |v| v == Voice::Frog).1.callers.unwrap().near, [4.0, 30.0]);
    assert_eq!(read(&written(&p)).unwrap(), p);
    assert!(read("night owl\nmany 3\n").is_err_and(|e| e.contains("line 2")), "an owl has no such number");
    assert_eq!(Proposed::default().night, None);
}
