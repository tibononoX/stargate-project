//! The real sounds in takes, as the game reads them (`sound/recordings`): whole, clean, each as loud as the made one it takes the place of, none twice running.
use std::path::Path;
use std::sync::Arc;

use sound::RATE;
use sound::boots;
use sound::clips::Clips;
use sound::ears::{Ears, HEADS};
use sound::foley::{GROUNDS, Ground};
use sound::loudness::Range;
use sound::made::Gen;
use sound::mixer::Order;
use sound::score::{Hearing, Trod};
use sound::takes::{Cut, EVEN, TAKES, weighed};
use sound::treads::{ACTS, Act};

fn read() -> Clips {
    let began = std::time::Instant::now();
    let (clips, wrong) = Clips::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recordings"));
    assert!(wrong.is_empty(), "{wrong:?}");
    let s: f32 = (0..clips.names.len()).map(|k| clips.seconds(k)).sum();
    println!("{} recordings, {s:.0} s, read in {:.0} ms", clips.names.len(), began.elapsed().as_secs_f32() * 1000.0);
    clips
}
fn played(cut: Cut, clips: &Clips) -> Vec<f32> {
    let (mut g, mut x) = (Gen::Cut(cut), vec![0.0; ((cut.length() + 0.1) * RATE) as usize / 128 * 128]);
    x.chunks_mut(128).for_each(|c| {
        if !g.fill(c, clips, RATE) {
            g = Gen::Silent;
        }
    });
    x
}
fn hearing(clips: &Arc<Clips>) -> (Hearing, rtrb::Consumer<Order>) {
    let (tx, rx) = rtrb::RingBuffer::new(4096);
    (Hearing::new(tx, Ears::Headphones(HEADS[1]), Range::Normal, clips.clone()), rx)
}

#[test]
fn every_take_is_whole_clean_and_of_one_level() {
    let clips = read();
    // (With them, those made ourselves as recordings are: the jumper's.)
    for (k, name) in clips.names.iter().enumerate().filter(|(_, n)| n.starts_with(TAKES)) {
        let n = clips.takes[k].parts.len();
        let all: Vec<Vec<f32>> = (0..n).filter_map(|i| Cut::new(&clips, k, i, 1.0)).map(|c| played(c, &clips)).collect();
        let loud: Vec<f32> = all.iter().map(|x| weighed(x, RATE)).collect();
        let mean = 10.0 * (loud.iter().map(|d| 10f32.powf(d / 10.0)).sum::<f32>() / n as f32).log10();
        let peak = all.iter().flatten().fold(0.0f32, |a, b| a.max(b.abs()));
        let (least, most) = loud.iter().fold((0.0f32, -99.0f32), |(a, b), d| (a.min(*d), b.max(*d)));
        println!("{name}: {n} takes, {mean:.1} dB ({least:.0} to {most:.0}), peak {peak:.2}");
        assert!(n >= 2 && (mean - EVEN).abs() < 1.5 && most - least < 14.0 && peak < 4.0, "{name}: {n} takes, {mean:.1} dB, {least:.0} to {most:.0}, peak {peak:.2}");
        for (i, x) in all.iter().enumerate() {
            let top = x.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            assert!(x[0].abs() < 0.05 * top && x[x.len() - 64..].iter().all(|v| v.abs() < 0.01 * top), "{name}, {i}: begins or ends with a click");
        }
    }
}

#[test]
fn a_real_step_is_loud_as_it_is_struck() {
    let clips = read();
    for g in GROUNDS {
        for act in [Act::Heel, Act::Run, Act::Land] {
            let Some((name, pitch)) = boots::recorded(g, act) else { continue };
            let k = clips.find(name).unwrap_or_else(|| panic!("{name}: no such recording"));
            let mut late: Vec<f32> = (0..clips.takes[k].parts.len())
                .filter_map(|i| Cut::new(&clips, k, i, pitch))
                .map(|c| {
                    let x = played(c, &clips);
                    let part: Vec<f32> = x.chunks(48).map(|c| c.iter().map(|v| v * v).sum::<f32>()).collect();
                    let most = part.iter().copied().fold(0.0, f32::max);
                    part.iter().position(|p| *p > 0.04 * most).unwrap_or(0) as f32
                })
                .collect();
            late.sort_by(f32::total_cmp);
            println!("{g:?} {act:?}: heard after {:.0} ms, {:.0} at the most", late[late.len() / 2], late[late.len() - 1]);
            assert!(late[late.len() / 2] < 15.0, "{g:?} {act:?}: {late:?}");
        }
    }
}

#[test]
fn a_real_step_is_one_sound_from_heel_to_toes_and_never_the_last_one_again() {
    let clips = Arc::new(read());
    let (mut h, _rx) = hearing(&clips);
    let (mut was, mut same) = (Vec::new(), 0);
    for seed in 0..60 {
        let Trod::Real(cut) = h.trod(Ground::Gravel, Act::Heel, seed) else { panic!("gravel is recorded") };
        let x = played(cut.heard(1.0, 20_000.0, 0.0), &clips);
        same += usize::from(x == was);
        was = x;
        assert!(matches!(h.trod(Ground::Gravel, Act::Ball, seed), Trod::Heard), "its ball is in it");
        assert!(matches!(h.trod(Ground::Gravel, Act::Push, seed), Trod::Heard), "its toes too");
    }
    assert_eq!(same, 0);
    // (No heel before it: a foot let down on its ball.)
    assert!(matches!(h.trod(Ground::Gravel, Act::Ball, 1), Trod::Real(_)));
    let made: Vec<Ground> = GROUNDS.into_iter().filter(|g| ACTS.iter().all(|a| boots::recorded(*g, *a).is_none())).collect();
    println!("made by rule, all of it: {made:?}");
    assert!(made.iter().all(|g| matches!(h.trod(*g, Act::Heel, 1), Trod::Made)));
}

#[test]
fn a_leg_through_real_grass_is_as_loud_as_through_the_made() {
    let clips = read();
    let k = clips.find(boots::BRUSHED).expect("a leg through grass");
    let mean = |all: Vec<f32>| 10.0 * (all.iter().map(|d| 10f32.powf(d / 10.0)).sum::<f32>() / all.len() as f32).log10();
    let real = mean((0..clips.takes[k].parts.len()).filter_map(|i| Cut::new(&clips, k, i, 1.15)).map(|c| weighed(&played(c, &clips), RATE)).collect());
    let made = mean(
        (0..12)
            .map(|s| {
                let (mut t, mut x) = (sound::worn::brush(s, RATE), vec![0.0; 24_064]);
                x.chunks_mut(128).for_each(|c| {
                    t.fill(c, RATE);
                });
                weighed(&x, RATE)
            })
            .collect(),
    );
    println!("through real grass {real:.1} dB, the made {made:.1}: {:.2} times", 10f32.powf((made - real) / 20.0));
    assert!((real + sound::dsp::db(sound::events::BRUSHED) - made).abs() < 1.5);
}
