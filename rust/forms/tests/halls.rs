//! Limestone's caves over a thousand seeds: one walks them from end to end, their halls are halls, their stones hang and stand where they should.
#![allow(clippy::unwrap_used)]
use base::sums::length;
use forms::caves::drips::laid;
use forms::caves::halls::Halls;
use forms::caves::mesh::Mesh;
use forms::caves::sheets::{Hollowed, Sheets};
use forms::caves::tube::Mouth;

/// One of each seed: on the Earth, on the Moon, in between; from a hillside, or where its roof fell in; dry, or all it can drip.
fn halls() -> impl Iterator<Item = (u32, Halls)> {
    (0..1000).map(|seed| {
        let pull = [9.81, 1.62, 3.7, 14.0][seed as usize % 4];
        let mouth = if seed % 3 == 0 { Mouth::Fallen { deep: 1.3 * Halls::high_of(seed) + 2.0 + f64::from(seed % 6) } } else { Mouth::Hillside };
        (seed, Halls::new(seed, pull, mouth, f64::from(seed % 5) / 4.0))
    })
}
fn there(t: &Halls, s: f64, right: f64) -> Option<Sheets> {
    t.at(t.line.place([s, right]))
}

/// Room to stand along its middle but in one short place; no floor there steeper than 25 degrees; nothing in the way; a hall or two in it.
#[test]
fn one_walks_through_to_its_halls() {
    let (mut low, mut steepest, mut wide, mut long, mut tall) = (0, (0.0f64, 0, 0.0), Vec::new(), Vec::new(), Vec::new());
    for (seed, t) in halls() {
        let end = t.line.long() - 1.3 * t.half;
        let steps = |far: f64| (0..(end / far) as usize).map(move |k| k as f64 * far);
        let stoops: Vec<f64> = steps(0.25).filter(|s| there(&t, *s, 0.0).unwrap_or_else(|| panic!("{seed}: no room at all {s} m in")).room() < 2.1).collect();
        assert!(stoops.iter().all(|s| there(&t, *s, 0.0).unwrap().room() >= 1.1), "{seed}: too low to pass, at {stoops:?}");
        if let (Some(from), Some(to)) = (stoops.first(), stoops.last()) {
            assert!(to - from < 7.0, "{seed}: one stoops from {from} to {to} m in");
            low += 1;
        }
        for s in steps(0.5) {
            for right in [-0.5, 0.0, 0.5] {
                let floor = |ds: f64, dr: f64| t.here([s + ds, right + dr]).unwrap().floor;
                let lean = length([floor(0.25, 0.0) - floor(-0.25, 0.0), floor(0.0, 0.25) - floor(0.0, -0.25)]) / 0.5;
                if lean > steepest.0 {
                    steepest = (lean, seed, s);
                }
            }
        }
        for b in &t.blocks {
            assert!(t.line.beside(b.at)[1].abs() > 0.8 + b.wide / 2.0, "{seed}: a block of {} m in the way", b.wide);
        }
        wide.push(2.0 * steps(1.0).map(|s| t.half_at(s)).fold(0.0, f64::max));
        tall.push(steps(1.0).map(|s| there(&t, s, 0.0).unwrap().room()).fold(0.0, f64::max));
        long.push(t.line.long());
    }
    for (what, v) in [("wide", &mut wide), ("high", &mut tall), ("long", &mut long)] {
        v.sort_by(f64::total_cmp);
        println!("{what}: {:.1}, {:.1}, {:.1} m", v[0], v[500], v[999]);
    }
    println!("{low} have a low place; the steepest way {:.0} degrees ({}, {} m in)", steepest.0.atan().to_degrees(), steepest.1, steepest.2);
    assert!(steepest.0 < 25f64.to_radians().tan(), "{steepest:?}");
    assert!((200..500).contains(&low), "{low}");
    assert!(wide[0] >= 11.0 && wide[999] <= 76.0 && tall[0] > 3.0, "{} {} {}", wide[0], wide[999], tall[0]);
}

/// A place beside its middle line is read as that same place: no hall reaches back over the passage that bends into it.
#[test]
fn a_hall_and_its_passage_do_not_cross() {
    let mut worst = (0.0f64, 0, 0.0);
    for (seed, t) in halls().step_by(3) {
        for s in (4..t.line.long() as usize - 3).map(|s| s as f64) {
            for side in [-0.95, 0.95] {
                let right = side * t.half_at(s);
                let [a, b] = t.line.beside(t.line.place([s, right]));
                // (How much farther from the wall it is taken to lie, where another part of its middle is nearer.)
                let off = right.abs() - b.abs();
                if off > worst.0 && t.here([a, b]).is_none() {
                    worst = (off, seed, s);
                }
            }
        }
    }
    assert!(worst.0 < 0.3, "{worst:?}");
}

/// What drips hangs from its roof and stands on its floor, none in the way, none through the rock; none where nothing drips; their mesh looks outwards.
#[test]
fn its_stones_hang_and_stand() {
    let (mut many, mut met, mut most) = (0, 0, 0);
    for (seed, t) in halls().step_by(3) {
        assert!(!seed.is_multiple_of(5) || t.drips.is_empty(), "{seed}");
        for (n, d) in t.drips.iter().enumerate() {
            let h = t.at(d.at).unwrap();
            assert!(d.hangs > 0.0 && d.hangs + d.rises <= h.room() + 1e-9, "{seed}: {d:?} {h:?}");
            assert!(d.rises == 0.0 || t.line.beside(d.at)[1].abs() > 0.9 + d.foot / 2.0, "{seed}: in the way, {d:?}");
            met += usize::from(d.hangs + d.rises > h.room() - 0.01);
            let (mut corners, mut faces) = (Vec::new(), Vec::new());
            laid(d, h, n as u32, &mut corners, &mut faces);
            // (Each of them: one in some hundred had a tip that was no number, and its cave was never made.)
            assert!(corners.iter().all(|c| c.at.iter().chain(&c.out).all(|v| v.is_finite())), "{seed}: no number, {d:?}");
            if n % 9 > 0 {
                continue;
            }
            for f in &faces {
                let [a, b, c] = f.map(|k| corners[k as usize].at);
                let (p, q): ([f32; 3], [f32; 3]) = (core::array::from_fn(|k| b[k] - a[k]), core::array::from_fn(|k| c[k] - a[k]));
                let out = [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
                let said = corners[f[0] as usize].out;
                assert!((0..3).map(|k| out[k] * said[k]).sum::<f32>() > -1e-4, "{seed}: turned inside out, {d:?}");
            }
        }
        // (The thin ones round a large one meet nothing.)
        many += t.drips.iter().filter(|d| d.rises > 0.0 || d.wide > 0.09).count();
        most = most.max(t.drips.len());
    }
    println!("{} a cave, {most} at the most; {met} of {many} have met", many / 334);
    assert!(many / 334 > 25 && met > many / 40, "{many} {met}");
}

/// Its mesh is whole but at its mouth, and small enough.
#[test]
fn its_walls_are_whole() {
    let mut most = (0, 0.0f64);
    for (seed, t) in halls().step_by(9) {
        let m = Mesh::of(&t, if t.mouth == Mouth::Hillside { 4.0 * (t.high + 2.0) } else { t.mouth.ramp() });
        let mut one = std::collections::HashMap::new();
        let same: Vec<usize> = m.corners.iter().enumerate().map(|(k, c)| *one.entry(c.at.map(f32::to_bits)).or_insert(k)).collect();
        let mut edges = std::collections::HashMap::new();
        for f in &m.faces {
            let f = f.map(|i| same[i as usize]);
            for (a, b) in [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])].into_iter().filter(|(a, b)| a != b) {
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += if a < b { 1 } else { -1 };
            }
        }
        let torn = edges.iter().filter(|(e, n)| **n != 0 && e.1 >= m.ring).count();
        assert!(torn == 0, "{seed}: {torn} edges with nothing beside them");
        let far = |a: u32, b: u32| length([0, 2].map(|k| f64::from(m.corners[a as usize].at[k] - m.corners[b as usize].at[k])));
        let longest = m.faces.iter().map(|f| far(f[0], f[1]).max(far(f[1], f[2]))).fold(0.0, f64::max);
        most = (most.0.max(m.faces.len()), most.1.max(longest));
    }
    println!("{} triangles at the most, the widest {:.1} m", most.0, most.1);
    assert!(most.0 < 150_000 && most.1 < 4.5, "{most:?}");
}

/// The roof of a hall in three may fall in: open to the sky there, its floor as it was, no stone hanging in the air; as it was a little way off.
#[test]
fn a_roof_falls_in() {
    let (mut opens, mut all) = (0, 0);
    for (seed, was) in halls() {
        all += 1;
        let Some(mut hole) = was.may_open() else { continue };
        opens += 1;
        hole.top = hole.roof + 6.0;
        let mut now = was.clone();
        now.opened(hole);
        let [a, b] = [&was, &now].map(|t| t.at(hole.at).unwrap());
        assert!(a.floor == b.floor && (b.roof - hole.top).abs() < 1e-6, "{seed}: {a:?} {b:?}");
        assert!(hole.wide > 1.5 && was.half_at(hole.on[0]) > 2.0 * hole.wide, "{seed}: {hole:?}");
        for k in 0..8 {
            let (sin, cos) = (f64::from(k) * 0.785).sin_cos();
            let off = [hole.on[0] + 1.6 * hole.wide * sin, hole.on[1] + 1.6 * hole.wide * cos];
            assert!(was.here(off) == now.here(off), "{seed}: its roof is another so far off");
        }
        assert!(now.drips.iter().all(|d| length([d.at[0] - hole.at[0], d.at[1] - hole.at[1]]) > hole.wide), "{seed}");
    }
    println!("{opens} of {all}");
    assert!((250..450).contains(&opens), "{opens}");
}
