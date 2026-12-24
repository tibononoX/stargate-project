//! The ride through the wormhole, heard: each part as loud as said, in step with what is seen, all round one, no click, the world silent meanwhile and back.
use std::path::Path;
use std::sync::Arc;

use sound::clips::Clips;
use sound::ears::{Ears, HEADS, Layout, decode_gain, virtual_ring};
use sound::made::{ClipPlay, Gen, Wind};
use sound::mixer::{HERE, Mixer, Order, Placing};
use sound::render::{band, channel, level, longest_gap, render, worst_click};
use sound::ride::parts::{COMES, LEAD, PARTS, When};
use sound::ride::{Band, Ride, Riding, STILL, Told};
use sound::{BLOCK, RATE};

/// How loud a round block is, all its ways together, a side of one: half the power eight speakers about one would give.
fn powers(out: &[[f32; BLOCK]; 4]) -> f64 {
    virtual_ring()[..8]
        .iter()
        .map(|u| {
            let d = decode_gain(*u, 8);
            (0..BLOCK).map(|n| f64::from((0..4).map(|c| d[c] * out[c][n]).sum::<f32>()).powi(2)).sum::<f64>()
        })
        .sum::<f64>()
        / (2 * BLOCK) as f64
}
/// Its loudest quarter of a second, RMS, from one time to another of a ride told so.
fn loudest(r: &mut Ride, clips: &Clips, now: Riding, from: f32, to: f32) -> f32 {
    r.told(Told::Goes(Riding { t: from, ..now }));
    let blocks: Vec<f64> = (0..((to - from) * RATE / BLOCK as f32) as usize)
        .map(|_| {
            r.run(clips);
            powers(&r.out)
        })
        .collect();
    let w = (0.24 * RATE / BLOCK as f32) as usize;
    blocks.windows(w.min(blocks.len())).map(|w| w.iter().sum::<f64>() / w.len() as f64).fold(0.0, f64::max).sqrt() as f32
}
fn todays() -> Arc<Clips> {
    Arc::new(Clips::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/sounds")).0)
}

/// Each part's own loudness as made is what `raw` says: so that `loud` is what one hears.
#[test]
fn each_part_is_as_loud_as_said() {
    let clips = Clips::default();
    let mut wrong = Vec::new();
    for (i, p) in PARTS.iter().enumerate() {
        let (now, level) = match p.when {
            When::Entry => (STILL, 10.0),
            When::Stars => (Riding { stars: Some(6.0), ..STILL }, 9.0),
            When::Close => (Riding { stars: Some(6.0), closes: Some(14.0), ..STILL }, 9.0),
            When::End => (Riding { white: Some(20.0), ..STILL }, 0.0),
        };
        let from = match p.when {
            When::Entry => 0.0,
            When::Stars => 6.0 - LEAD,
            When::Close => 14.0,
            When::End => 20.0 - COMES,
        };
        // (Not held in: so far under it that nothing is.)
        let mut r = Ride::new(RATE);
        r.told(Told::Begins(5, None));
        r.alone = Some(i);
        let got = loudest(&mut r, &clips, now, from, from + 6.3) / sound::dsp::gain(level);
        println!("{}: {:.3} of {:.3}, raw {:.3}", p.name, got, p.loud, p.raw * got / p.loud);
        if (0.8..1.25).contains(&(got / p.loud)) {
            continue;
        }
        wrong.push(p.name);
    }
    for (k, name) in ["the roar", "the whooshes", "the sweeps", "the tones"].iter().enumerate() {
        let mut r = Ride::new(RATE);
        r.told(Told::Begins(5, None));
        r.alone = Some(PARTS.len() + k);
        for b in 0..6 {
            r.told(Told::Passes(Band { at: 4.0 + 2.0 * b as f32, goes: -7.0, long: 3.0, bright: 1.0 }));
        }
        println!("{name}: {:.4}", loudest(&mut r, &clips, STILL, 2.5, 16.0));
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// A whole ride: 16 s, its stars at 5.5, all white at 15, bands of light all along; the wind of the world one leaves under it, on the ears asked for.
fn ride(ears: Ears, stalls: bool) -> (Vec<f32>, usize) {
    let clips = todays();
    let mut m = Mixer::new(ears, RATE, clips.clone());
    m.order(Order::Start(0, Gen::Wind(Wind::new(3, 8.0)), Placing { gain: 0.03, ..HERE }));
    let clip = clips.find("stargate/teleport_3").unwrap_or_else(|| panic!("a way through"));
    let at = |b: usize| 1.0 + 1.15 * b as f32;
    let mut told = 0;
    let pcm = render(&mut m, 23.0, |m, s| {
        // (Stepped in at 2 s; told sixty times a second, but for a frame of 0.4 s.)
        let t = s - 2.0;
        if t < 0.0 || t > 16.15 {
            if t > 16.15 {
                m.order(Order::Ride(Told::Over));
            }
            return;
        }
        if told == 0 {
            m.order(Order::Ride(Told::Begins(77, Some((ClipPlay { clip, at: 0.0, pitch: 1.0, looped: false }, 0.28)))));
        }
        let stands = stalls && (2.0..2.4).contains(&t);
        if stands {
            return;
        }
        let seen = if stalls && t >= 2.4 { t - 0.4 } else { t };
        m.order(Order::Ride(Told::Goes(Riding { t: seen, leans: (t * 0.7).sin(), bend: 0.4, white: (t > 11.0).then_some(15.0), stars: (t > 2.1).then_some(5.5), ..STILL })));
        while told < 13 && at(told) < t + 8.0 {
            m.order(Order::Ride(Told::Passes(Band { at: at(told), goes: if told % 3 == 0 { 9.0 } else { -7.5 }, long: 2.6, bright: 0.9 })));
            told += 1;
        }
    });
    (pcm, ears.channels())
}

#[test]
fn a_ride_rises_over_the_world_ends_on_its_white_and_gives_the_world_back() {
    let (pcm, ch) = ride(Ears::Headphones(HEADS[1]), false);
    let (l, r) = (channel(&pcm, ch, 0), channel(&pcm, ch, 1));
    let s = RATE as usize;
    let of = |a: f32, b: f32| level(&l[(a * s as f32) as usize..(b * s as f32) as usize]);
    println!("each half second, dB: {:?}", l.chunks(s / 2).map(|x| level(x).round()).collect::<Vec<_>>());
    let (before, steps, tunnel, white, after) = (of(1.0, 2.0), of(2.0, 3.2), of(4.2, 6.5), of(17.0, 17.4), of(21.5, 23.0));
    println!("the world {before:.1}, stepping in {steps:.1}, its tunnel {tunnel:.1}, all white {white:.1}, the world again {after:.1}");
    assert!(tunnel > before + 8.0 && steps > tunnel + 3.0 && white > tunnel + 1.5 && (after - before).abs() < 2.0);
    assert!((-25.0..-18.0).contains(&tunnel) && l.iter().chain(&r).all(|x| x.abs() <= 1.0));
    for x in [&l, &r] {
        assert!(longest_gap(x, RATE) < 0.01 && worst_click(x) < 34.0, "{} {}", longest_gap(x, RATE), worst_click(x));
    }
    // (Its white: the loudest twentieth of a second of the end begins on it.)
    let end = &l[16 * s..18 * s];
    let steps: Vec<f32> = end.chunks(s / 100).map(level).collect();
    let jump =
        (10..steps.len() - 3).max_by(|a, b| (steps[a + 1] + steps[a + 2] - steps[a - 1] - steps[a - 2]).total_cmp(&(steps[b + 1] + steps[b + 2] - steps[b - 1] - steps[b - 2])));
    println!("the end's blow comes at {:.2} s for 1.00", jump.unwrap_or(0) as f32 / 100.0);
    assert!(jump.is_some_and(|j| (97..=106).contains(&j)));
    // (Pitches: all of it, not its lows alone.)
    let tunnel = &l[(4.2 * s as f32) as usize..(6.5 * s as f32) as usize];
    let bands: Vec<f32> = [[30.0, 120.0], [120.0, 500.0], [500.0, 2000.0], [2000.0, 8000.0]].map(|[a, b]| band(tunnel, a, b, RATE).round()).to_vec();
    println!("the tunnel by its pitches, dB: {bands:?}");
    assert!(bands[3] > bands[1] - 20.0);
}

#[test]
fn a_ride_held_up_a_moment_goes_on_with_no_click_on_every_kind_of_ears() {
    for ears in [Ears::Headphones(HEADS[1]), Ears::Speakers(Layout::Stereo), Ears::Speakers(Layout::Seven1)] {
        let (pcm, ch) = ride(ears, true);
        let levels: Vec<f32> = (0..ch).map(|c| level(&channel(&pcm, ch, c)[5 * RATE as usize..10 * RATE as usize]).round()).collect();
        println!("{ears:?}: {levels:?}");
        for c in (0..ch).filter(|c| !(ch == 8 && *c == 3)) {
            let x = channel(&pcm, ch, c);
            let x = &x[3 * RATE as usize..16 * RATE as usize];
            assert!(longest_gap(x, RATE) < 0.01 && worst_click(x) < 34.0, "{ears:?} {c}: {} {}", longest_gap(x, RATE), worst_click(x));
        }
    }
}

/// A band of light that comes at one is heard ahead, then all round, then behind; the other way, behind first; its loudest as it passes.
#[test]
fn a_band_of_light_goes_by_from_ahead_to_behind() {
    let clips = Clips::default();
    for goes in [-8.0, 8.0] {
        let mut r = Ride::new(RATE);
        r.told(Told::Begins(5, None));
        r.alone = Some(PARTS.len() + 1);
        r.told(Told::Passes(Band { at: 4.0, goes, long: 2.0, bright: 1.0 }));
        r.told(Told::Goes(Riding { t: 3.0, ..STILL }));
        let (mut ahead, mut loud) = ([0.0f64; 2], (0.0, 0.0));
        for k in 0..(2.0 * RATE / BLOCK as f32) as usize {
            r.run(&clips);
            let t = 3.0 + k as f32 * BLOCK as f32 / RATE;
            // (How much of it is ahead: its way ahead against all of it.)
            let sum = |a: usize, b: usize| (0..BLOCK).map(|n| f64::from(r.out[a][n] * r.out[b][n])).sum::<f64>();
            ahead[usize::from(t > 4.0)] += sum(3, 0);
            if sum(0, 0) > loud.1 {
                loud = (t, sum(0, 0));
            }
        }
        println!("going {goes}: before it passes {:.3}, after {:.3}, its loudest at {:.2} s", ahead[0], ahead[1], loud.0);
        assert!((loud.0 - 4.0).abs() < 0.22);
        assert!(if goes < 0.0 { ahead[0] > 0.0 && ahead[1] < 0.0 } else { ahead[0] < 0.0 && ahead[1] > 0.0 });
    }
}

/// A trip that is let go of before its end dies away at once, and the world is heard again.
#[test]
fn a_ride_let_go_of_gives_the_world_back_at_once() {
    let mut m = Mixer::new(Ears::Headphones(HEADS[1]), RATE, Arc::default());
    m.order(Order::Start(0, Gen::Wind(Wind::new(3, 8.0)), Placing { gain: 0.05, ..HERE }));
    let mut told = 0;
    let pcm = render(&mut m, 5.0, |m, s| {
        if s >= 1.0 && told == 0 {
            told = 1;
            m.order(Order::Ride(Told::Begins(3, None)));
        }
        if s >= 3.0 && told == 1 {
            told = 2;
            m.order(Order::Ride(Told::Over));
        }
    });
    let l = channel(&pcm, 2, 0);
    let s = RATE as usize;
    let (before, after) = (level(&l[s / 2..s]), level(&l[4 * s..5 * s]));
    assert!((before - after).abs() < 2.0 && !m.ride.live(), "{before} {after}");
}
