use std::sync::Arc;

use base::glam::Vec3;
use sound::clips::Clips;
use sound::ears::{Ears, HEADS, Layout};
use sound::loudness::{Ear, Range};
use sound::made::{ClipPlay, Drive, Gen, Leaves, Wind};
use sound::mixer::{HERE, Mixer, Order, POINTS, Placing, STREAMS, Sides, bed};
use sound::render::{band, channel, level, longest_gap, render, worst_click};
use sound::shore::{Open, Shore};
use sound::{BLOCK, RATE};

fn mixer(ears: Ears) -> Mixer {
    Mixer::new(ears, RATE, Arc::new(Clips::default()))
}
fn wind(seed: u32) -> Gen {
    Gen::Wind(Wind::new(seed, 8.0))
}
fn at(dir: Vec3) -> Placing {
    Placing { dir, gain: 1.0, ..HERE }
}

#[test]
fn headphones_hear_a_sound_on_the_right_first_and_louder_there() {
    let mut m = mixer(Ears::Headphones(HEADS[1]));
    m.order(Order::Start(0, Gen::Leaves(Leaves::new(3, 10.0, RATE)), at(Vec3::X)));
    let pcm = render(&mut m, 2.0, |_, _| {});
    let (l, r) = (channel(&pcm, 2, 0), channel(&pcm, 2, 1));
    let (hl, hr) = (band(&l, 3000.0, 10000.0, RATE), band(&r, 3000.0, 10000.0, RATE));
    assert!(hr - hl > 8.0, "highs right {hr:.1} left {hl:.1}");
    // (The left ear late by some 0.6 ms: where the two match best.)
    let lag = (0..60).max_by(|a, b| corr(&r, &l, *a).total_cmp(&corr(&r, &l, *b))).unwrap_or(0);
    assert!((20..40).contains(&lag), "left late by {lag} samples");
}
fn corr(a: &[f32], b: &[f32], lag: usize) -> f32 {
    a[48000..90000].iter().zip(&b[48000 + lag..90000 + lag]).map(|(x, y)| x * y).sum()
}

#[test]
fn speakers_place_a_point_between_the_two_nearest_and_lows_go_to_the_deep_one() {
    let mut m = mixer(Ears::Speakers(Layout::Seven1));
    m.order(Order::Start(0, wind(1), Placing { lfe: 1.0, ..at(Vec3::new(-0.6, 0.0, -0.8)) }));
    let pcm = render(&mut m, 2.0, |_, _| {});
    let levels: Vec<f32> = (0..8).map(|c| level(&channel(&pcm, 8, c))).collect();
    let most = (0..8).filter(|c| *c != 3).max_by(|a, b| levels[*a].total_cmp(&levels[*b])).unwrap_or(0);
    assert_eq!(most, 4, "back left loudest: {levels:?}");
    let deep = channel(&pcm, 8, 3);
    assert!(band(&deep, 400.0, 4000.0, RATE) < band(&deep, 20.0, 100.0, RATE) - 20.0, "the deep channel holds lows alone");
    let mut s = mixer(Ears::Speakers(Layout::Stereo));
    s.order(Order::Start(0, wind(1), at(Vec3::Z)));
    let pcm = render(&mut s, 2.0, |_, _| {});
    assert!((level(&channel(&pcm, 2, 0)) - level(&channel(&pcm, 2, 1))).abs() < 0.5, "ahead: even");
}

#[test]
fn a_huge_sound_is_loud_and_then_the_ear_is_used_to_it() {
    let mut ear = Ear::new(Range::Normal);
    let leaf = ear.out(25.0);
    let kawoosh = ear.out(110.0);
    assert!(kawoosh - leaf > 22.0 && kawoosh <= sound::loudness::CEILING, "{leaf} {kawoosh}");
    for _ in 0..100 {
        ear.hear(110.0, 0.1);
    }
    assert!(ear.out(25.0) < -60.0, "a wood faint after: {}", ear.out(25.0));
    for _ in 0..600 {
        ear.hear(25.0, 0.1);
    }
    assert!((ear.out(25.0) - leaf).abs() < 1.0, "and heard again in a minute");
    let night = Ear::new(Range::Night);
    assert!(night.out(90.0) - night.out(40.0) < ear.out(90.0) - ear.out(40.0) + 1.0 && night.out(70.0) - night.out(40.0) < 18.0);
}

/// Every point, every bed, the echoes: a minute of it takes under 5 % of a core, and has no gap and no click.
#[test]
fn a_full_scene_plays_with_no_gap_under_a_twentieth_of_a_core() {
    for ears in [Ears::Headphones(HEADS[1]), Ears::Speakers(Layout::Seven1)] {
        let most = if cfg!(debug_assertions) { 30.0 } else { 3.0 };
        // (The least of five at the most, as `examples/cost`: other sessions share this machine, and it takes 4.8 % by itself.)
        let mut took = f32::MAX;
        for _ in 0..5 {
            took = took.min(full_minute(ears));
            if took < most {
                break;
            }
        }
        println!("{ears:?}: a minute in {took:.2} s");
        assert!(took < most, "{ears:?}: a minute in {took:.2} s");
    }
}
fn full_minute(ears: Ears) -> f32 {
    {
        let mut m = mixer(ears);
        for i in 0..POINTS {
            let a = i as f32 * 0.7;
            m.order(Order::Start(i, Gen::Wind(Wind::new(i as u32 + 1, 5.0)), Placing { send: 0.3, lfe: 0.1, ..at(Vec3::new(a.sin(), 0.1, a.cos())) }));
        }
        for b in 0..8 {
            let gens: [Gen; STREAMS] = std::array::from_fn(|k| {
                let seed = (b * 4 + k) as u32;
                if b % 2 == 0 { Gen::Open(Open::new(seed, 9.0, 9.0, RATE)) } else { Gen::Shore(Shore::new((seed, 11), 0.5, 9.0, 0.0, RATE)) }
            });
            let sides = std::array::from_fn(|k| (Vec3::new((k as f32).sin(), 0.0, (k as f32).cos()), 0.5));
            bed(b, gens, Sides { sides, spread: 0.3, gain: 0.3, cut: 8000.0, send: 0.2, lfe: 0.1 }).for_each(|o| m.order(o));
        }
        let mut room = sound::echoes::OPEN;
        room.tail = 1.5;
        room.tail_gain = 0.3;
        m.order(Order::Room(room));
        let start = std::time::Instant::now();
        let pcm = render(&mut m, 60.0, |m, t| {
            let q = base::glam::Quat::from_rotation_y(t * 0.8);
            m.order(Order::Head(q));
            m.order(Order::Drive(0, Drive { a: 5.0 + t.sin(), ..Drive::default() }));
        });
        let took = start.elapsed().as_secs_f32();
        let ch = ears.channels();
        assert!(pcm.iter().all(|v| v.is_finite()));
        for c in 0..ch.min(2) {
            let x = channel(&pcm, ch, c);
            assert!(longest_gap(&x[BLOCK * 400..], RATE) < 0.01, "a gap in {c}");
            assert!(worst_click(&x) < 40.0, "a click in {c}: {}", worst_click(&x));
        }
        took
    }
}

#[test]
fn silenced_it_goes_quiet_with_no_click_and_comes_back_from_where_it_was() {
    let mut m = mixer(Ears::Headphones(HEADS[1]));
    m.order(Order::Start(0, wind(5), at(Vec3::Z)));
    let (mut off, mut on) = (false, false);
    let pcm = render(&mut m, 4.0, |m, t| {
        if t >= 1.5 && !off {
            off = true;
            m.order(Order::Out(0.0));
        }
        if t >= 2.5 && !on {
            on = true;
            m.order(Order::Out(1.0));
        }
    });
    let left = channel(&pcm, 2, 0);
    let s = |t: f32| (t * RATE) as usize;
    assert!(left[s(1.6)..s(2.49)].iter().all(|x| *x == 0.0), "nothing while it is silenced");
    let (before, after) = (level(&left[s(0.5)..s(1.5)]), level(&left[s(2.6)..]));
    assert!(before > -60.0 && (before - after).abs() < 4.0, "before {before:.1} dB, after {after:.1}");
    // (The step from one sample to the next as it goes and comes back, against the wind's own.)
    let step = |a: f32, b: f32| left[s(a)..s(b)].windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    assert!(step(1.49, 1.6) < 2.0 * step(0.5, 1.4) && step(2.49, 2.6) < 2.0 * step(0.5, 1.4));
    // (Down to nothing and up from it, not cut a little over it.)
    let loud = left[s(0.5)..s(1.4)].iter().fold(0.0f32, |a, v| a.max(v.abs()));
    let last = left[..s(1.6)].iter().rposition(|x| *x != 0.0).unwrap_or(0);
    let first = s(2.0) + left[s(2.0)..].iter().position(|x| *x != 0.0).unwrap_or(0);
    assert!(left[last].abs() < 1e-3 * loud && left[first].abs() < 1e-3 * loud, "cut at {:.1e} and {:.1e} of {loud:.1e}", left[last], left[first]);
}

/// Through headphones what comes round one (the beds, the echoes, the ride) has the pitches it would have as a point from the same side: its lows not piled up
/// by the nine virtual speakers, its highs there.
#[test]
fn what_comes_round_one_has_the_pitches_of_a_point() {
    let noise = || Gen::Wind(Wind::new(7, 14.0));
    let octaves = [62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];
    let mut apart = [0.0f32; 8];
    for k in 0..8 {
        let a = (k as f32 * 45.0 + 11.0).to_radians();
        let d = Vec3::new(a.sin(), 0.0, a.cos());
        let mut both = [[0.0f32; 8]; 2];
        for (way, both) in both.iter_mut().enumerate() {
            let mut m = mixer(Ears::Headphones(HEADS[1]));
            if way == 0 {
                m.order(Order::Start(0, noise(), at(d)));
            } else {
                let mut sides = [(Vec3::Z, 0.0); STREAMS];
                sides[0] = (d, 1.0);
                bed(0, [noise(), Gen::Silent, Gen::Silent, Gen::Silent], Sides { sides, spread: 0.0, gain: 1.0, cut: 20_000.0, send: 0.0, lfe: 0.0 }).for_each(|o| m.order(o));
            }
            let pcm = render(&mut m, 2.0, |_, _| {});
            let (l, r) = (channel(&pcm, 2, 0), channel(&pcm, 2, 1));
            for (o, hz) in both.iter_mut().zip(octaves) {
                let of = |x: &[f32]| 10f32.powf(band(&x[24_000..], hz / 1.41, hz * 1.41, RATE) / 10.0);
                *o = of(&l) + of(&r);
            }
        }
        for (a, o) in apart.iter_mut().zip(0..8) {
            *a += 10.0 * (both[1][o] / both[0][o]).log10() / 8.0;
        }
    }
    println!("round one over a point, dB by octaves from 62 Hz: {:?}", apart.map(|a| (a * 10.0).round() / 10.0));
    let (least, most) = apart.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), x| (a.min(*x), b.max(*x)));
    assert!(most - least < 3.0, "{apart:?}");
}

/// What is heard once lets go of its point once all of it has come, from however far.
#[test]
fn a_sound_that_is_over_leaves_its_point_free() {
    let mut c = Clips::default();
    c.add("a knock".into(), (0..4800).map(|k| (k as f32 * 0.2).sin() * (1.0 - k as f32 / 4800.0)).collect(), RATE);
    for (late, ears) in [(0.0, Ears::Headphones(HEADS[1])), (0.4, Ears::Headphones(HEADS[1])), (0.4, Ears::Speakers(Layout::Stereo))] {
        let mut m = Mixer::new(ears, RATE, Arc::new(c.clone()));
        m.order(Order::Start(3, Gen::Clip(ClipPlay { clip: 0, at: 0.0, pitch: 1.0, looped: false }), Placing { late, ..at(Vec3::X) }));
        let mut freed = None;
        let pcm = render(&mut m, 2.0, |m, t| {
            if t > 0.01 && freed.is_none() && m.free(3) {
                freed = Some(t);
            }
        });
        let x = channel(&pcm, 2, 1);
        let last = x.iter().rposition(|v| v.abs() > 1e-4).unwrap_or(0) as f32 / RATE;
        println!("late by {late} s: heard till {last:.2} s, let go at {freed:?}");
        assert!((last - (late + 0.1)).abs() < 0.03 && freed.is_some_and(|f| f < late + 0.3), "{last} {freed:?}");
    }
}

/// A voice taken from what still sounds, for something louder: the one dies away while the other begins, with no click.
#[test]
fn a_voice_taken_from_a_sound_lets_it_die_away() {
    let mut m = mixer(Ears::Headphones(HEADS[1]));
    let hum = || Gen::Wind(Wind::new(3, 12.0));
    // (As many as a kawoosh takes in one beat, and one more.)
    (0..6).for_each(|v| m.order(Order::Start(v, hum(), at(Vec3::Z))));
    let mut taken = false;
    let pcm = render(&mut m, 2.0, |m, t| {
        if t >= 1.0 && !taken {
            taken = true;
            (0..6).for_each(|v| [Order::Stop(v), Order::Start(v, Gen::Silent, at(Vec3::Z))].into_iter().for_each(|o| m.order(o)));
        }
    });
    let one = channel(&pcm, 2, 0);
    let (r, step) = (RATE as usize, |x: &[f32]| x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max));
    let (hums, goes) = (step(&one[r / 2..r - 500]), step(&one[r - 500..r + r / 4]));
    println!("its biggest step humming {hums:.4}, as it is taken {goes:.4}; {:.0} dB before, {:.0} a moment after", level(&one[r / 2..r]), level(&one[r + r / 4..r + r / 2]));
    assert!(goes < 1.2 * hums, "a click");
    assert!(level(&one[r + r / 4..r + r / 2]) < level(&one[r / 2..r]) - 60.0);
}

/// A wide sound begun again while the one before is still heard (another voice tried, a wood left and come back to): the old one dies away under it, no hole.
/// Through the gate, the world one left is gone: nothing of it under the other's as its white clears.
#[test]
fn nothing_of_the_world_one_left_is_heard_on_the_other_side() {
    use sound::ride::{Riding, STILL, Told};
    let sides = Sides { sides: [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].map(|d| (d, 0.5)), spread: 0.6, gain: 1.0, cut: 20_000.0, send: 0.0, lfe: 0.0 };
    // (Loud there; there, nothing but the ride and a bed of silence.)
    let heard = |left: bool| {
        let mut m = mixer(Ears::Speakers(Layout::Stereo));
        if left {
            bed(0, std::array::from_fn(|k| wind(k as u32 + 1)), sides).for_each(|o| m.order(o));
        }
        let mut did = 0;
        let pcm = render(&mut m, 14.0, |m, t| {
            if t > 2.0 && did == 0 {
                did = 1;
                m.order(Order::Ride(Told::Begins(77, None)));
            }
            if t > 6.0 && did == 1 {
                did = 2;
                bed(0, std::array::from_fn(|_| Gen::Silent), sides).for_each(|o| m.order(o));
            }
            if t > 11.0 && did == 2 {
                did = 3;
                m.order(Order::Ride(Told::Over));
            }
            if did == 1 || did == 2 {
                m.order(Order::Ride(Told::Goes(Riding { t: t - 2.0, white: (t > 8.0).then_some(7.0), ..STILL })));
            }
        });
        channel(&pcm, 2, 0)
    };
    let (with, without) = (heard(true), heard(false));
    let of = |x: &[f32], from: f32, to: f32| level(&x[(from * RATE) as usize..(to * RATE) as usize]);
    let most = (0..60).map(|k| 9.0 + 0.08 * k as f32).map(|a| of(&with, a, a + 0.08) - of(&without, a, a + 0.08).max(-60.0)).fold(f32::MIN, f32::max);
    println!("before it {:.1} dB, after it at the most {most:.1} dB over a ride from nowhere", of(&with, 0.5, 2.0));
    assert!(of(&with, 0.5, 2.0) > -40.0 && most < 1.0, "{most}");
}

#[test]
fn a_wide_sound_begun_again_leaves_no_hole() {
    let sides = |gain: f32| Sides { sides: [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].map(|d| (d, 0.5)), spread: 0.6, gain, cut: 20_000.0, send: 0.0, lfe: 0.0 };
    let mut m = mixer(Ears::Speakers(Layout::Stereo));
    bed(0, std::array::from_fn(|k| wind(k as u32 + 1)), sides(1.0)).for_each(|o| m.order(o));
    let mut again = false;
    let pcm = render(&mut m, 6.0, |m, t| {
        if t > 3.0 && !again {
            again = true;
            m.order(Order::BedStop(0));
            bed(0, std::array::from_fn(|k| wind(k as u32 + 11)), sides(1.0)).for_each(|o| m.order(o));
        }
    });
    let x = channel(&pcm, 2, 0);
    let of = |from: f32, to: f32| level(&x[(from * RATE) as usize..(to * RATE) as usize]);
    let usual = of(1.0, 3.0);
    let least = (0..40).map(|k| of(2.9 + 0.05 * k as f32, 2.95 + 0.05 * k as f32)).fold(f32::MAX, f32::min);
    println!("{usual:.1} dB, at the least {least:.1} as it is begun again; worst step {:.0} dB", worst_click(&x));
    assert!(least > usual - 9.0 && worst_click(&x) < 30.0, "{least} of {usual}");
}
