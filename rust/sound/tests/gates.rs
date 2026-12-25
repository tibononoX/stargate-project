//! The gate and the DHD: what is heard of them is their recordings, each as it was made, and nothing else; as wide as they look.
use std::path::Path;
use std::sync::Arc;

use base::glam::Vec3;
use rules::gate::CueName;
use sound::beds::{BARE, Land, Patch};
use sound::clips::{Clips, decode};
use sound::ears::{Ears, HEADS, Layout};
use sound::events::{self, GateLoops, GateNow, Stands, of_cue};
use sound::frame::Frame;
use sound::life::Moment;
use sound::loudness::Range;
use sound::made::{ClipPlay, Gen};
use sound::mixer::flanks;
use sound::place::{EARTH, Nothing};
use sound::render::{Between, band, channel, level, longest_gap, worst_click};
use sound::score::Listener;
use sound::table::{Family, Src};
use sound::wind::{BREEZE, Spot};
use sound::{BLOCK, RATE};

const AT: [f64; 3] = [6.4e6, 0.0, 0.0];
const NOON: Moment = Moment { sun: 40.0, rising: Some(false), season: None, celsius: 18.0, wind: 0.0 };
const STILL: Spot = Spot { breeze: BREEZE, high: 1.7, rough: 0.0002, rise: 0.0, from: Vec3::ZERO };
struct Flat;
impl Land for Flat {
    fn at(&self, _: f32, _: f32) -> Patch {
        BARE
    }
}
fn todays() -> Arc<Clips> {
    Arc::new(Clips::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/sounds")).0)
}
/// A gate so far ahead, its front to the ear, its DHD at one's hand; `each` told at each beat, the first at 0.
fn before_a_gate(clips: &Arc<Clips>, ears: Ears, far: f32, seconds: f32, mut each: impl FnMut(&mut sound::score::Hearing, &Stands, f64)) -> Vec<f32> {
    let mut b = Between::new(ears, Range::Normal, clips.clone(), RATE);
    let f = Frame::at(AT, [1.0, 0.0, 0.0]);
    let of = |v: Vec3| f.planet(v);
    let s = Stands { gate: of(Vec3::new(0.0, 1.5, far)), dhd: of(Vec3::new(0.0, -0.6, 0.5)) };
    let l = Listener { at: AT, ahead: f.planet_way(Vec3::Z), top: f.planet_way(Vec3::Y), up: [1.0, 0.0, 0.0], air: EARTH };
    b.render(seconds, |h, t| {
        h.beat(t, &l, &Nothing, &Flat, &NOON, &STILL);
        each(h, &s, t);
    })
}
/// How alike the two ears are, over 300 Hz (under it any two ears are).
fn alike(pcm: &[f32]) -> f32 {
    let of = |c| {
        let mut hp = sound::dsp::Biquad::new(sound::dsp::Kind::High, 300.0, 0.7, RATE);
        let mut x = channel(pcm, 2, c);
        hp.block(&mut x);
        x
    };
    let (l, r) = (of(0), of(1));
    let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| f64::from(x * y)).sum::<f64>();
    (0..48).map(|k| dot(&l[k..], &r[..r.len() - k]).max(dot(&r[k..], &l[..l.len() - k]))).fold(0.0, f64::max) as f32 / (dot(&l, &l) * dot(&r, &r)).sqrt() as f32
}

#[test]
fn a_gate_is_wide_near_by_and_one_place_far_off() {
    let clips = todays();
    let at = |far: f32, name: CueName| {
        alike(&before_a_gate(&clips, Ears::Headphones(HEADS[1]), far, 2.0, |h, s, t| {
            if t == 0.0 {
                events::cue(h, name, Some(2), 0, s);
            }
        }))
    };
    let (near, mid, away) = (at(6.0, CueName::GateOpen), at(20.0, CueName::GateOpen), at(150.0, CueName::GateOpen));
    let (chev, key) = (at(8.0, CueName::DhdChev), at(8.0, CueName::DhdInput));
    println!("how alike the two ears are: a kawoosh at 6 m {near:.2}, 20 m {mid:.2}, 150 m {away:.2}; a chevron at 8 m {chev:.2}, a key at one's hand {key:.2}");
    assert!(near < 0.75 && near < mid && mid < away && chev < 0.8 && key < 0.85, "{near} {mid} {away} {chev} {key}");
    assert!(flanks(0.0) == 0.0 && flanks(1.2) > 0.5);
}

/// A recording as its file has it, one channel, at the rate it is heard at.
fn file(path: &str) -> Vec<f32> {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../web/src/assets/sounds/{path}.mp3"))).unwrap_or_default();
    let (pcm, rate) = decode(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"));
    let long = (pcm.len() as f32 / rate * RATE) as usize / BLOCK * BLOCK;
    let mut only = Clips::default();
    only.add("it".into(), pcm, rate);
    let (mut g, mut x) = (Gen::Clip(ClipPlay { clip: 0, at: 0.0, pitch: 1.0, looped: false }), vec![0.0; long]);
    x.chunks_exact_mut(BLOCK).for_each(|b| {
        g.fill(b, &only, RATE);
    });
    x
}
/// How much of what is heard is that recording, 0 to 1: over the loudest half second of it, wherever that falls in what is heard.
fn is_it(rec: &[f32], heard: &[f32]) -> f32 {
    // (Over 40 Hz, both alike: what is under hearing is taken out of a recording, `mend`.)
    let over = |x: &[f32]| {
        let (mut high, mut y) = (sound::dsp::Biquad::new(sound::dsp::Kind::High, 40.0, 0.7, RATE), x.to_vec());
        high.block(&mut y);
        y
    };
    let (rec, heard) = (&over(rec)[..], &over(heard)[..]);
    let long = (0.5 * RATE) as usize;
    let from = (0..rec.len().saturating_sub(long)).step_by(480).max_by(|a, b| level(&rec[*a..a + long]).total_cmp(&level(&rec[*b..b + long]))).unwrap_or(0);
    let part = &rec[from..(from + long).min(rec.len())];
    let own = part.iter().map(|x| f64::from(x * x)).sum::<f64>();
    // (What silence was before it is not played, up to 0.4 s; its way here takes some hundredths.)
    let first = from.saturating_sub((0.4 * RATE) as usize);
    (first..(from + (0.1 * RATE) as usize).min(heard.len().saturating_sub(part.len())))
        .map(|at| {
            let h = &heard[at..at + part.len()];
            let (both, theirs) = part.iter().zip(h).fold((0.0f64, 0.0f64), |(b, t), (x, y)| (b + f64::from(x * y), t + f64::from(y * y)));
            both / (own * theirs).sqrt().max(1e-12)
        })
        .fold(0.0, f64::max) as f32
}
const OCTAVES: [f32; 8] = [60.0, 120.0, 240.0, 480.0, 960.0, 1920.0, 3840.0, 7680.0];
/// Its octaves against the recording's, dB, as loud on the whole.
fn colour(rec: &[f32], heard: &[f32]) -> [f32; 8] {
    let by = level(heard) - level(rec);
    OCTAVES.map(|lo| band(heard, lo, 2.0 * lo, RATE) - band(rec, lo, 2.0 * lo, RATE) - by)
}

/// The owner, 2026-12-25: "needs to be MUCH closer to the original recordings". Each of the gate's, from 6 m before it (the DHD's at one's hand): the two ears together
/// are the recording, and so is each by itself but for what makes it wide; no pitch of it louder or softer.
#[test]
fn what_is_heard_of_the_gate_is_its_recordings() {
    let clips = todays();
    let cues = [
        (CueName::DhdInput, Some(1)),
        (CueName::DhdInput, Some(5)),
        (CueName::DhdOpen, None),
        (CueName::DialFail, None),
        (CueName::DhdChev, Some(1)),
        (CueName::DhdChev, Some(4)),
        (CueName::DhdLock, None),
        (CueName::EarthChev, None),
        (CueName::EarthLock, None),
        (CueName::ChevEnd, None),
        (CueName::GateOpen, None),
        (CueName::GateClose, None),
        (CueName::IrisClose, None),
        (CueName::IrisHit, None),
        (CueName::TravelWormhole, Some(1)),
        (CueName::TravelWormhole, Some(6)),
    ];
    let mut wrong = Vec::new();
    for ears in [Ears::Headphones(HEADS[1]), Ears::Speakers(Layout::Stereo)] {
        for (name, n) in cues {
            let path = of_cue(name, n, 0).1;
            let rec = file(path);
            let mut others = Vec::new();
            let pcm = before_a_gate(&clips, ears, 6.0, (rec.len() as f32 / RATE + 0.3).min(4.0), |h, s, t| {
                if t == 0.0 {
                    events::cue(h, name, n, 0, s);
                }
                others.extend(h.told().iter().filter(|x| x.row.family == Family::Gate && x.row.src == Src::Made).map(|x| x.row.name));
            });
            let (l, r) = (channel(&pcm, 2, 0), channel(&pcm, 2, 1));
            let both: Vec<f32> = l.iter().zip(&r).map(|(a, b)| 0.5 * (a + b)).collect();
            let (all, left, right) = (is_it(&rec, &both), is_it(&rec, &l), is_it(&rec, &r));
            let c = colour(&rec, &both);
            // (Those of its octaves that count: within 25 dB of all of it.)
            let off = OCTAVES.iter().zip(c).filter(|(lo, _)| band(&rec, **lo, 2.0 * **lo, RATE) > level(&rec) - 25.0).map(|x| x.1.abs()).fold(0.0, f32::max);
            println!(
                "{path} ({ears:?}): it is the recording, both {all:.3}, left {left:.2}, right {right:.2}; octaves from 60 Hz {c:.1?}; {:.1} dB, the file {:.1}",
                level(&both),
                level(&rec)
            );
            // (A key at one's hand: the ground under it sends it back too, some 9 dB under it, as it should.)
            let least = if name == CueName::DhdInput { 0.93 } else { 0.97 };
            if all < least || left.min(right) < 0.7 || off > 3.0 || !others.is_empty() {
                wrong.push(format!("{path} ({ears:?}): {all:.3} {left:.2} {right:.2} {off:.1} {others:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Its water open and calm: the pitches of its one recording, and wide, from three moments of it at once.
#[test]
fn the_open_water_is_its_recording_and_as_wide_as_the_ring() {
    let clips = todays();
    let rec = file("stargate/wormholeLoop");
    for ears in [Ears::Headphones(HEADS[1]), Ears::Speakers(Layout::Stereo)] {
        let mut g = GateLoops::default();
        g.side = Frame::at(AT, [1.0, 0.0, 0.0]).planet_way(Vec3::X);
        let pcm = before_a_gate(&clips, ears, 6.0, 20.0, |h, s, _| g.set(h, &GateNow { at: s.gate, wormhole: true, iris: false, alarm: None, ring: None }));
        let one = channel(&pcm[2 * RATE as usize..], 2, 0);
        let (c, same) = (colour(&rec, &one), alike(&pcm[2 * RATE as usize..]));
        println!("{ears:?}: octaves from 60 Hz against the recording's {c:.1?}; the ears alike {same:.2}; {:.1} dB", level(&one));
        let off = OCTAVES.iter().zip(c).filter(|(lo, _)| band(&rec, **lo, 2.0 * **lo, RATE) > level(&rec) - 25.0).map(|x| x.1.abs()).fold(0.0, f32::max);
        assert!(off < 3.0 && same < 0.8, "{off} {same}");
        assert!(longest_gap(&one, RATE) < 0.02 && worst_click(&one) < 24.0, "{} {}", longest_gap(&one, RATE), worst_click(&one));
    }
}
