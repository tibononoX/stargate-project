//! The gate and the DHD as they stand: as wide as they look, the air round them, what is made under their recordings in step with these and under them.
use std::path::Path;
use std::sync::Arc;

use base::glam::Vec3;
use rules::gate::CueName;
use sound::beds::{BARE, Land, Patch};
use sound::clips::Clips;
use sound::ears::{Ears, HEADS, Layout};
use sound::events::{self, GateLoops, GateNow, Stands, of_cue};
use sound::frame::Frame;
use sound::gates::{ALL, Great, Under};
use sound::life::Moment;
use sound::loudness::Range;
use sound::mixer::flanks;
use sound::place::{EARTH, Nothing};
use sound::render::{Between, band, channel, level, longest_gap, worst_click};
use sound::score::Listener;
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
    let way = |v: Vec3| f.planet_way(v);
    let s = Stands { gate: of(Vec3::new(0.0, 1.5, far)), dhd: of(Vec3::new(0.0, -0.6, 0.5)), ways: [way(Vec3::X), way(Vec3::Y), way(-Vec3::Z)] };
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
    assert!(flanks(0.0) == 0.0 && flanks(1.2) > 0.6);
}

#[test]
fn what_is_made_lands_with_its_recording_and_stays_under_it() {
    let clips = todays();
    let tenth = (RATE * 0.05) as usize;
    let loud = |x: &[f32]| x.chunks(tenth).map(level).enumerate().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, -200.0));
    for (name, n, under, after) in [(CueName::DhdChev, Some(0), Under::Chevron, 0.29), (CueName::DhdOpen, None, Under::Dome, 0.0)] {
        let path = of_cue(name, n, 0).1;
        let c = clips.find(path).unwrap_or_else(|| panic!("{path}"));
        let rec = &clips.pcm[c];
        let burst = rec.chunks((clips.rates[c] * 0.05) as usize).map(level).enumerate().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 0.0)).0 as f32 * 0.05;
        let mut g = Great::new(under, after, 1.0, 5);
        let mut x = vec![0.0; BLOCK * (g.length() * RATE / BLOCK as f32) as usize];
        x.chunks_mut(BLOCK).for_each(|b| {
            g.fill(b, RATE);
        });
        let made = loud(&x).0 as f32 * 0.05;
        println!("{name:?}: the recording's burst at {burst:.2} s, what is made under it at {made:.2} s");
        assert!((made - burst).abs() < 0.16, "{name:?}: {made} for {burst}");
    }
}

#[test]
fn each_of_what_is_made_is_as_loud_as_the_others_and_ends_with_no_click() {
    for of in ALL {
        let mut g = Great::new(of, 0.0, 1.0, 9);
        let mut x = Vec::new();
        let mut b = [0.0; BLOCK];
        while g.fill(&mut b, RATE) {
            x.extend_from_slice(&b);
            assert!(x.len() < 12 * RATE as usize, "{of:?} goes on");
        }
        let most = x.chunks((RATE * 0.05) as usize).map(level).fold(-200.0, f32::max);
        let tail = level(&x[x.len() - 480..]);
        println!("{of:?}: {:.2} s, loudest {most:.1} dB, its last hundredth {tail:.0}", x.len() as f32 / RATE);
        assert!((-19.0..-7.0).contains(&most) && tail < -60.0, "{of:?} {most} {tail}");
    }
}

#[test]
fn the_open_wormhole_shimmers_over_its_hum() {
    let clips = todays();
    for ears in [Ears::Headphones(HEADS[1]), Ears::Speakers(Layout::Seven1)] {
        let mut g = GateLoops::default();
        let pcm = before_a_gate(&clips, ears, 10.0, 4.0, |h, s, _| g.set(h, &GateNow { at: s.gate, wormhole: true, iris: false, alarm: None, ring: None }));
        let ch = ears.channels();
        let x: Vec<f32> = pcm.chunks(ch).skip(RATE as usize).map(|f| f.iter().sum()).collect();
        let (hum, highs) = (band(&x, 40.0, 400.0, RATE), band(&x, 1000.0, 8000.0, RATE));
        println!("{ears:?}: the hum {hum:.1} dB, over it from 1 to 8 kHz {highs:.1}");
        assert!(highs > hum - 26.0 && highs < hum - 4.0, "{hum} {highs}");
        assert!(longest_gap(&x, RATE) < 0.02 && worst_click(&x) < 24.0, "{} {}", longest_gap(&x, RATE), worst_click(&x));
    }
}
