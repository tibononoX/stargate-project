//! What a person costs, for docs/rust-plan/30-the-person: the card, by how many of them are drawn (all in one place, each worked out whole), from near, from
//! the middle distance and through one's own eyes; their shadows; the processor, by how many walk. A timing, alone: `--ignored --nocapture`, in a turn of
//! `--timing`.
use super::common::shared::on_3000;
use desk::bench;
use desk::flown::Flown;
use desk::personed::Personed;
use desk::start::From;
use sim::beat::{Asked, VIEW};
use sim::foot::{Ground, Input, Mover, Pace, moved};
use sim::person::holds::Figure;
use std::time::Instant;

const SIZE: [u32; 2] = [2560, 1440];
const BEAT: f64 = 1.0 / 60.0;

fn beats(f: &mut Flown, does: u8, foot: [f64; 2]) {
    f.step(&Asked { walks: true, foot, yaw: f.at.yaw, pitch: f.at.pitch, does, ..Asked::default() });
}

#[test]
#[ignore = "a timing: by itself, in a turn of --timing"]
fn what_a_person_costs() {
    for who in [Figure::Man, Figure::Woman] {
        on_the_processor(who);
    }
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [0.0, 9.0, 1.7, 0.0, 0.0], ..From::default() };
    on_3000(from, SIZE, |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        // (Through his eyes, then the view key: near, middle.)
        for view in ["his eyes", "his eyes, looking down", "near", "middle"] {
            f.at.pitch = if view.ends_with("down") { 80.0_f64.to_radians() } else { 0.0 };
            for k in 0..90 {
                beats(f, if k == 1 && !view.starts_with("his eyes") { VIEW } else { 0 }, [0.0; 2]);
                f.frame(card, pool, scene, BEAT).expect("a frame");
            }
            // The passes of a frame drawn over and over, he told again to be there or not: his shadow is not in them.
            let mut base = Vec::new();
            for people in [0_u32, 1, 8, 24] {
                scene.person.more = people.saturating_sub(1);
                f.frame(card, pool, scene, BEAT).expect("a frame");
                if people == 0 {
                    scene.person_told(&card.queue, None, draw::person::Shows::Not);
                }
                let t = bench::timed(card, scene, 400).expect("timed");
                let all: Vec<(&str, f64)> = t.passes.iter().map(|(n, v)| (*n, middle(v))).collect();
                let whole: f64 = all.iter().map(|(_, ms)| ms).sum();
                if people == 0 {
                    base = all;
                    println!("{view}: nobody, {whole:.3} ms of the card");
                } else {
                    let more: Vec<String> = all.iter().zip(&base).filter(|((_, a), (_, b))| (a - b).abs() > 0.01).map(|((n, a), (_, b))| format!("{n} {:+.3}", a - b)).collect();
                    println!("{view}: {people}, {:+.3} ms ({})", whole - base.iter().map(|(_, ms)| ms).sum::<f64>(), more.join(", "));
                }
            }
            scene.person.more = 0;
        }
    });
}

/// His shadow, by how many cast it: the sun's maps are drawn before the view, in no pass that `bench::timed` tells, so each beat is waited for whole, the
/// view left out. They are drawn at every beat for it (`Suns::every`); in play only as the
/// eye has gone some 3 m or something that stands there changes. In turns, so that whatever else the beats do is the same for all.
#[test]
#[ignore = "a timing: by itself, in a turn of --timing"]
fn what_his_shadow_costs() {
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), place: [0.0, 9.0, 1.7, 0.0, 0.0], ..From::default() };
    on_3000(from, SIZE, |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        f.over.suns.every = true;
        const PEOPLE: [u32; 4] = [1, 9, 25, 97];
        let mut took: [Vec<f64>; PEOPLE.len()] = Default::default();
        for k in 0..2200_usize {
            let n = k % PEOPLE.len();
            scene.person.more = PEOPLE[n] - 1;
            let turn = k as f64 * 0.02;
            card.device.poll(wgpu::PollType::wait_indefinitely()).expect("the card");
            let from = Instant::now();
            beats(f, if k == 1 { VIEW } else { 0 }, [0.6 * turn.sin(), 0.6 * turn.cos()]);
            f.frame(card, pool, scene, BEAT).expect("a frame");
            card.device.poll(wgpu::PollType::wait_indefinitely()).expect("the card");
            if k >= 200 {
                took[n].push(from.elapsed().as_secs_f64() * 1e3);
            }
        }
        let one = middle(&took[0]);
        for (n, took) in PEOPLE.iter().zip(&took) {
            println!("shadows: {n}, a beat and the sun's maps {:.3} ms, {:+.4} for each more", middle(took), (middle(took) - one) / f64::from(n - 1).max(1.0));
        }
    });
}
fn middle(v: &[f64]) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

/// Their rules and their bodies, a beat, by how many: standing, walking, running.
fn on_the_processor(who: Figure) {
    let from = Instant::now();
    let mut people: Vec<(Personed, Mover)> = (0..24).map(|k| (Personed::new(who).expect("the person"), Mover::standing([f64::from(k) * 3.0, 0.0, 0.0], 0.0))).collect();
    println!("{who:?}: read in {:.2} s", from.elapsed().as_secs_f64() / 24.0);
    let earth = |x: f64, z: f64| 0.05 * (0.3 * x).sin() + 0.05 * (0.2 * z).cos();
    let ground = Ground { earth: &earth, solids: &[], blocks: &[] };
    for (name, much, pace) in [("standing", 0.0, Pace::Walk), ("walking", 1.0, Pace::Walk), ("running", 1.0, Pace::Run)] {
        for n in [1, 8, 24] {
            let took: Vec<f64> = (0..900)
                .map(|beat| {
                    let turn = f64::from(beat) * 0.004;
                    let asked = Input { x: much * turn.sin(), z: much * turn.cos(), pace, jump: false, crouch: false, faces: None };
                    let from = Instant::now();
                    for (p, m) in &mut people[..n] {
                        *m = moved(&p.drive(m), &asked, &ground, BEAT, 1.0);
                        p.walk(m, &ground, BEAT);
                    }
                    from.elapsed().as_secs_f64() * 1e3
                })
                .collect();
            let (mean, worst) = (took[120..].iter().sum::<f64>() / 780.0, took[120..].iter().fold(0.0_f64, |a, b| a.max(*b)));
            println!("{who:?}, {n} {name}: {mean:.3} ms a beat, the worst {worst:.3}");
        }
    }
}
