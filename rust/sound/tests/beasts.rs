//! The far beasts (docs/systems/the-animals-voices.md), held to what a call is: as loud as the phrase it takes the place of, out of silence and into it, a species
//! known by it, never twice alike, some kilometre off, answered now and then.
use std::sync::Arc;

use base::glam::Vec3;
use rules::environment::Biome;
use rules::system::Life as Lives;
use sound::RATE;
use sound::beasts::{Beast, Knot};
use sound::beds::{BARE, Land, Of, Patch};
use sound::calls::{Phrase, SongKind};
use sound::clips::Clips;
use sound::covers::COVERS;
use sound::ears::{Ears, HEADS};
use sound::layers::{Layer, Place, Voice};
use sound::life::{Moment, song};
use sound::loudness::Range;
use sound::made::Gen;
use sound::mixer::Order;
use sound::own::Own;
use sound::place::{EARTH, Nothing};
use sound::score::{Hearing, Listener, World};
use sound::wind::{BREEZE, Spot};

const ALL: [SongKind; 5] = [SongKind::Howl, SongKind::Roar, SongKind::Whoop, SongKind::Bugle, SongKind::Bellow];

/// The middle of what its kind may call at, Hz.
fn pitch(k: SongKind) -> f32 {
    let (a, b) = song(k).0;
    0.5 * (a + b)
}
/// `block` samples at a time.
fn played(mut g: Gen, block: usize) -> Vec<f32> {
    let mut all = Vec::new();
    let (clips, mut out) = (Clips::default(), vec![0.0; block]);
    while all.len() < (60.0 * RATE) as usize {
        let on = g.fill(&mut out, &clips, RATE);
        all.extend(&out);
        if !on {
            break;
        }
    }
    all
}
/// Its loudest half second, dBFS.
fn calling(x: &[f32]) -> f32 {
    let n = (0.5 * RATE) as usize;
    let of = |k: usize| x[k..].iter().take(n).map(|v| v * v).sum::<f32>() / n as f32;
    10.0 * (0..x.len()).step_by(n / 8).map(of).fold(1e-12, f32::max).log10()
}

#[test]
fn each_calls_as_loud_as_the_phrase_it_takes_the_place_of() {
    let mut off = Vec::new();
    for k in ALL {
        let (mut new, mut old, mut long, mut peak) = (0.0, 0.0, [f32::MAX, 0.0f32], 0.0f32);
        for seed in 1..13 {
            let beast = Beast::new(k, pitch(k), (seed, 7 * seed));
            long = [long[0].min(beast.length()), long[1].max(beast.length())];
            let x = played(Gen::Beast(beast), 128);
            assert!(x.iter().all(|v| v.is_finite()));
            peak = x.iter().fold(peak, |a, b| a.max(b.abs()));
            new += calling(&x) / 12.0;
            old += calling(&played(Gen::Phrase(Phrase::new(k, pitch(k), seed)), 128)) / 12.0;
        }
        println!("{k:?}: {new:.1} dBFS as it calls, the phrase's {old:.1}; {long:.1?} s, peak {peak:.2}");
        off.push((k, new - old, long[0] > 1.0 && long[1] < 32.0 && peak < 1.6));
    }
    assert!(off.iter().all(|o| o.1.abs() < 2.0 && o.2), "{off:.1?}");
}

/// Its marks in order, silent at both ends, its pitch a throat's; and what is heard of it: no step where it begins, ends or takes breath, the same whatever the block.
#[test]
fn each_comes_out_of_silence_and_goes_back_into_it() {
    for k in ALL {
        let ((lo, hi), _, _, _) = song(k);
        for kin in 1..80u32 {
            for p in [lo, hi] {
                let b = Beast::new(k, p, (kin, kin * 3));
                assert!((1..=4).contains(&b.throats().count()));
                for marks in b.throats() {
                    let (Some(first), Some(last)) = (marks.first(), marks.last()) else { panic!("{k:?} {kin}: one with nothing to call") };
                    assert!(first.gain == 0.0 && last.gain == 0.0 && marks.windows(2).all(|w| w[1].at > w[0].at || w[1].gain == 0.0), "{k:?}: {marks:?}");
                    assert!(marks.iter().all(|m| (0.13 * lo..3.3 * hi).contains(&m.hz) && (0.0..=1.0).contains(&m.gain)), "{k:?}: {marks:?}");
                }
            }
        }
        let b = Beast::new(k, pitch(k), (3, 4));
        let x = played(Gen::Beast(b), 128);
        let peak = x.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        // (A click: a step far over the one before it and the one after; one of a tenth of its loudest stands out by 5. The bugle's own overtones, up to 10 kHz, by 3.4.)
        let steps: Vec<f32> = x.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
        let click = steps.windows(3).map(|s| s[1] / s[0].max(s[2]).max(0.02 * peak)).fold(0.0, f32::max);
        println!("{k:?}: its sharpest step {click:.1} times those beside it");
        assert!(x[0].abs() < 0.01 && x[x.len() - 1].abs() < 0.01 && click < 5.0, "{k:?}: {click:.1}");
        // (The device's blocks are not all as long.)
        let mean = |block: usize| (1..7).map(|take| calling(&played(Gen::Beast(Beast::new(k, pitch(k), (3, take))), block))).sum::<f32>() / 6.0;
        let (x, y) = (mean(128), mean(97));
        assert!((x - y).abs() < 1.5, "{k:?}: {x:.1} and {y:.1}");
    }
}

/// How its first breath goes, whatever it is called at: its pitch against its own middle, each eighth of it.
fn shape(marks: &[Knot]) -> Vec<f32> {
    let end = marks.iter().skip(1).position(|m| m.gain == 0.0).map_or(marks.len(), |k| k + 2);
    let (from, long) = (marks[0].at, marks[end - 1].at - marks[0].at);
    let at = |x: f32| {
        let t = from + x * long;
        let w = marks[..end].windows(2).find(|w| t <= w[1].at).unwrap_or(&marks[end - 2..end]);
        (w[0].hz + (w[1].hz - w[0].hz) * ((t - w[0].at) / (w[1].at - w[0].at).max(1e-3)).min(1.0)).ln()
    };
    let all: Vec<f32> = (0..=8).map(|k| at(k as f32 / 8.0)).collect();
    let mean = all.iter().sum::<f32>() / all.len() as f32;
    all.iter().map(|a| a - mean).collect()
}
#[test]
fn a_species_is_known_by_its_call_and_never_calls_twice_alike() {
    for k in ALL {
        let (mut own, mut others) = (0.0, 0.0);
        let call = |kin: u32, take: u32| -> Vec<Knot> { Beast::new(k, pitch(k), (kin, take)).throats().next().map(<[Knot]>::to_vec).unwrap_or_default() };
        let apart = |a: &[Knot], b: &[Knot]| shape(a).iter().zip(shape(b)).map(|(a, b)| (a - b).abs()).sum::<f32>();
        for kin in 1..60 {
            own += apart(&call(kin, 5), &call(kin, 6));
            others += apart(&call(kin, 5), &call(kin + 100, 6));
            assert_ne!(call(kin, 5), call(kin, 6));
        }
        println!("{k:?}: two calls of one {:.3} apart, of two kinds {:.3}", own / 59.0, others / 59.0);
        assert!(own < 0.85 * others, "{k:?}: {own:.2} for its own, {others:.2} for another's");
    }
}
/// A pack is several, none at another's pitch.
#[test]
fn a_pack_howls_together_each_at_its_own_pitch() {
    let (mut packs, mut alone) = (0, 0);
    for kin in 1..40u32 {
        for take in 1..6 {
            let b = Beast::new(SongKind::Howl, 420.0, (kin, take));
            let highs: Vec<f32> = b.throats().map(|m| m.iter().max_by(|a, b| a.gain.total_cmp(&b.gain)).map_or(0.0, |m| m.hz)).collect();
            (packs, alone) = (packs + u32::from(highs.len() > 1), alone + u32::from(highs.len() == 1));
            for (i, a) in highs.iter().enumerate() {
                assert!(highs[..i].iter().all(|b| (a / b).ln().abs() > 0.04), "{highs:.0?}");
            }
        }
    }
    println!("{packs} packs, {alone} alone");
    assert!(packs > 60 && alone > 30);
}

/// A savanna; with a jungle to its north, where the same kinds live.
struct Savanna(bool);
impl Land for Savanna {
    fn at(&self, _: f32, north: f32) -> Patch {
        let k = if self.0 && north > 0.0 { JUNGLE } else { 7 };
        let c = &COVERS[k];
        Patch { trees: c.trees, grass: c.grass, of: Of::Cover(k as u8), ..BARE }
    }
}
const JUNGLE: usize = 8;
/// Each call heard over an hour's night in a savanna, on worlds that have beasts: when, how long, whose, from where.
#[test]
fn they_call_from_afar_one_at_a_time_and_are_answered_from_elsewhere() {
    assert_eq!((COVERS[7].name, COVERS[JUNGLE].name), ("savanna", "jungle"));
    let (mut calls, mut answered, mut kinds, mut hours) = (0, 0, Vec::new(), 0);
    for (seed, both) in (1..7u32).flat_map(|s| [(s, false), (s, true)]) {
        let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(4096);
        let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()));
        h.heard_by(&Own::game());
        h.world(&World { biome: Biome::Savanna, variant: None, lives: Lives::Complex, habitability: 0.8, seed });
        let l = Listener { at: [0.0, 1.7, 0.0], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
        let night = Moment { sun: -30.0, rising: Some(false), season: None, celsius: 22.0, wind: 2.0 };
        let spot = Spot { breeze: BREEZE, high: 1.7, rough: 0.03, rise: 0.0, from: Vec3::ZERO };
        let mut all: Vec<(f64, u32, Voice, Vec3, f32)> = Vec::new();
        for k in 0..18_000u32 {
            let t = 0.2 * f64::from(k);
            h.beat(t, &l, &Nothing, &Savanna(both), &night, &spot);
            let mut longs = Vec::new();
            while let Ok(o) = rx.pop() {
                assert!(!matches!(o, Order::Start(_, Gen::Phrase(_), _)), "a plain phrase");
                if let Order::Start(_, Gen::Beast(b), _) = o {
                    longs.push(b.length());
                }
            }
            for s in h.told().iter().filter(|s| s.layer == Layer::Beasts) {
                let Place::At(at) = s.place else { panic!("{s:?}") };
                if all.iter().rev().take(8).all(|a| a.1 != s.id) {
                    assert!((650.0..3800.0).contains(&at.length()), "{} m off", at.length());
                    // (Two that began in one beat: whose length is whose is not told.)
                    all.push((t, s.id, s.voice, at, if let [long] = longs[..] { long } else { 1.1 }));
                }
            }
        }
        for (k, a) in all.iter().enumerate() {
            // (The next of its kind: never on the heels of the first, and often from the other's place.)
            if let Some(b) = all[k + 1..].iter().find(|b| b.2 == a.2) {
                assert!(a.4 > 1.0 && b.0 - a.0 > f64::from(a.4) - 0.3, "{:?} {:.1} s after one of {:.1} s", a.2, b.0 - a.0, a.4);
                answered += u32::from(b.0 - a.0 < f64::from(a.4) + 10.0 && b.3.distance(a.3) > 100.0);
            }
            kinds.push(format!("{:?}", a.2));
        }
        calls += all.len();
        hours += usize::from(!all.is_empty());
    }
    kinds.sort_unstable();
    kinds.dedup();
    println!("{calls} calls in {hours} nights of an hour, {answered} answered, {kinds:?}");
    assert!(hours > 2 && calls > 15 * hours && calls < 140 * hours && answered as usize * 6 > calls);
}
