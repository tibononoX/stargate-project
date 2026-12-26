//! The place behind an open gate's water, heard: soft, no two sides of it alike, a rush as the wormhole nears; the world all but gone in there, one's own steps not; the
//! water touched each way; then the ride, with no hole and no click from the one to the other.
use std::path::Path;
use std::sync::Arc;

use sound::beyond::{Behind, Beyond, Water};
use sound::clips::Clips;
use sound::ears::{Ears, HEADS, Layout};
use sound::loudness::Range;
use sound::made::{Drive, Gen};
use sound::render::{band, channel, level, longest_gap, worst_click};
use sound::score::Hearing;
use sound::{BLOCK, RATE};

mod through;
use through::{AGAIN, IN, LONG, OUT, TAKEN, THERE, WHITE, gone_through, led_out};

fn made(near: f32, seed: u32, seconds: f32) -> Vec<f32> {
    let (mut g, clips) = (Gen::Beyond(Beyond::new(seed)), Clips::default());
    let mut x = vec![0.0; (seconds * RATE) as usize / BLOCK * BLOCK];
    for out in x.chunks_exact_mut(BLOCK) {
        g.drive(Drive { a: 1.0, b: near, ..Drive::default() });
        assert!(g.fill(out, &clips, RATE));
    }
    x
}
#[test]
fn it_is_soft_and_rushes_as_the_wormhole_nears() {
    let (rest, other, rush) = (made(0.0, 5, 40.0), made(0.0, 982, 40.0), made(1.0, 5, 40.0));
    let of = |x: &[f32]| [[30.0, 120.0], [120.0, 500.0], [500.0, 2000.0], [2000.0, 8000.0]].map(|[a, b]| band(x, a, b, RATE).round());
    let (a, b) = (level(&rest[RATE as usize..]), level(&rush[RATE as usize..]));
    println!("at rest {a:.1} dBFS, by its pitches {:?}; rushing {b:.1}, {:?}", of(&rest), of(&rush));
    let secs: Vec<f32> = rest[RATE as usize..].chunks(RATE as usize / 2).map(|x| band(x, 300.0, 8000.0, RATE)).collect();
    let (least, most) = secs.iter().fold((0.0f32, -99.0f32), |m, x| (m.0.min(*x), m.1.max(*x)));
    println!("its air each half second, dB: {least:.0} to {most:.0}");
    assert!((-15.0..-8.0).contains(&a) && (5.0..12.0).contains(&(b - a)) && most - least > 3.0 && most - least < 14.0);
    let dot = |x: &[f32], y: &[f32]| x.iter().zip(y).map(|(x, y)| f64::from(x * y)).sum::<f64>();
    let high = |x: &[f32]| {
        let mut f = sound::dsp::Biquad::new(sound::dsp::Kind::High, 150.0, 0.7, RATE);
        x.iter().map(|v| f.run(*v)).collect::<Vec<f32>>()
    };
    let (x, y) = (high(&rest), high(&other));
    assert!(dot(&x, &y).abs() < 0.1 * (dot(&x, &x) * dot(&y, &y)).sqrt(), "no two sides alike");
    for x in [&rest, &rush] {
        assert!(longest_gap(&x[BLOCK..], RATE) < 0.01 && worst_click(&x[RATE as usize..]) < 30.0, "{}", worst_click(&x[RATE as usize..]));
    }
}

/// In there the wind is all but gone, the wormhole's hum dulled; one's steps are as clear as ever, and dull while one's body is on the other side.
#[test]
fn the_world_is_all_but_gone_in_there_and_one_s_own_steps_are_not() {
    let clips = Arc::new(Clips::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/sounds")).0);
    let mut heard: Vec<(f32, &str, f32)> = Vec::new();
    gone_through(&clips, Ears::Headphones(HEADS[1]), |h, t| heard.extend(h.told().iter().map(|x| (t, x.row.name, x.spl))));
    let most = |name: &str, from: f32, to: f32| heard.iter().filter(|x| x.1 == name && (from..to).contains(&x.0)).map(|x| x.2).fold(-100.0, f32::max);
    for name in ["wind", "leaves", "wormhole", "horizon from behind", "step", "behind the water", "through"] {
        println!(
            "{name:>16}: before {:.0}, in there {:.0}, out again {:.0}, there {:.0} dB",
            most(name, 1.0, IN),
            most(name, IN + 0.6, OUT - 0.5),
            most(name, OUT + 0.6, AGAIN),
            most(name, THERE + 0.6, LONG)
        );
    }
    assert!(most("wind", 1.0, IN) > most("wind", IN + 0.6, OUT - 0.2) + 20.0);
    assert!(most("wormhole", 1.0, IN) > most("wormhole", IN + 0.6, OUT - 0.2) + 8.0 && most("wormhole", IN + 0.6, OUT - 0.2) > 45.0);
    assert!((most("wormhole", 1.0, IN) - most("wormhole", OUT + 0.3, AGAIN)).abs() < 5.0);
    let steps = (most("step", 0.5, IN), most("step", AGAIN + 0.1, TAKEN));
    assert!((-12.0..3.0).contains(&(steps.1 - steps.0)), "{steps:?}");
    assert!(most("behind the water", 0.0, IN - 0.1) < 0.0 && most("behind the water", IN + 0.2, OUT - 0.1) > 50.0 && most("behind the water", TAKEN + 1.5, WHITE - 0.5) < 0.0);
}

/// Heard once each time one goes through it, not as one is first heard in there, nor as the wormhole takes one.
#[test]
fn the_water_is_touched_each_way_once() {
    let clips = Arc::new(Clips::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/sounds")).0);
    let (tx, _orders) = rtrb::RingBuffer::new(4096);
    let mut h = Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, clips);
    let mut b = Behind::default();
    let mut many = |body: bool, taken: Option<f32>| {
        let count = |h: &Hearing| h.told().iter().filter(|t| t.row.name == "through").count();
        let was = count(&h);
        b.set(&mut h, &Water { ear: f32::from(body), body, near: 0.0, taken, out_in: None }, 9);
        count(&h) - was
    };
    assert_eq!([many(true, None), many(true, None), many(false, None), many(false, None), many(true, None), many(true, Some(0.1)), many(false, None)], [0, 0, 1, 0, 1, 0, 1]);
}

/// Coming out by oneself, the splash of whichever recording it is falls as one's body goes through the water, however slowly the game is drawn; and it is heard once.
#[test]
fn each_way_through_splashes_as_one_comes_out() {
    let clips = Arc::new(Clips::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/sounds")).0);
    let (out, mut off) = (1.03, Vec::new());
    for pick in 0..7 {
        for frames in [60.0, 10.0] {
            let l = channel(&led_out(&clips, pick, frames, out), 2, 0);
            let each: Vec<f32> = l.chunks(RATE as usize / 200).map(|x| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()).collect();
            let most = each.iter().fold(0.0f32, |m, v| m.max(*v));
            let at = |k: f32| each.iter().position(|v| *v > k * most).map_or(f32::INFINITY, |i| i as f32 / 200.0 - out);
            println!("recording {}, {frames} frames a second: its splash from {:+.3} s, half as loud as it gets at {:+.3} s of the water", pick + 1, at(0.25), at(0.5));
            off.push(0.5 * (at(0.25) + at(0.5)));
        }
    }
    assert!(off.iter().all(|s| s.abs() < 0.02), "the middle of its rise, s from the water: {off:.3?}");
}

#[test]
fn one_goes_in_and_out_and_on_into_the_ride_with_no_hole_and_no_click() {
    let clips = Arc::new(Clips::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/sounds")).0);
    for ears in [Ears::Headphones(HEADS[1]), Ears::Speakers(Layout::Stereo)] {
        let pcm = gone_through(&clips, ears, |_, _| {});
        let l = channel(&pcm, 2, 0);
        let quarter = RATE as usize / 4;
        let q: Vec<f32> = l.chunks(quarter).map(level).collect();
        println!("{ears:?}: each quarter of a second, dB: {:?}", q.iter().map(|x| x.round()).collect::<Vec<_>>());
        let of = |a: f32, b: f32| level(&l[(a * RATE) as usize..(b * RATE) as usize]);
        let (outside, crossing, rest, again, rush, torn, tunnel) =
            (of(1.5, 2.8), of(IN, IN + 0.8), of(IN + 1.5, OUT - 0.5), of(OUT, OUT + 0.8), of(TAKEN - 0.3, TAKEN), of(TAKEN + 0.5, TAKEN + 1.2), of(TAKEN + 3.0, TAKEN + 6.0));
        println!("outside {outside:.1}, going in {crossing:.1}, in there {rest:.1}, out again {again:.1}, the rush {rush:.1}, torn {torn:.1}, the tunnel {tunnel:.1}");
        assert!(crossing > outside + 1.0 && rest < outside - 2.0 && again > rest + 3.0 && rush > rest + 2.0 && torn > rush, "{ears:?}");
        // (From the rush to the tunnel nothing falls away: each quarter against the one before.)
        let from = (TAKEN * 4.0) as usize - 1;
        assert!(q[from..from + 14].windows(2).all(|w| w[1] > w[0] - 6.0), "{:?}", &q[from..from + 14]);
        assert!(longest_gap(&l[quarter..], RATE) < 0.01 && worst_click(&l) < 34.0 && l.iter().all(|x| x.abs() <= 1.0), "{}", worst_click(&l));
    }
}
