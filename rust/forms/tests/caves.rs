//! Caves' two sheets, over a thousand seeds: one can walk them from end to end, and each is every player's own same one.
#![allow(clippy::unwrap_used)]
use base::sums::length;
use forms::caves::mesh::Mesh;
use forms::caves::sheets::{Hollowed, STEP, Sheets};
use forms::caves::tube::{Mouth, Tube};

/// A tube of each seed: on the Earth, on the Moon, in between; from a hillside, or where its roof fell in, as deep under the land as a world has them.
fn tubes() -> impl Iterator<Item = (u32, Tube)> {
    (0..1000).map(|seed| {
        let pull = [9.81, 1.62, 3.7, 14.0][seed as usize % 4];
        let mouth = if seed % 3 == 0 { Mouth::Fallen { deep: 1.15 * Tube::high_of(seed, pull) + 2.3 + 0.18 * f64::from(seed % 9), leans: [0.0; 2] } } else { Mouth::Hillside { face: 11.0, aside: 0.0 } };
        (seed, Tube::new(seed, pull, mouth))
    })
}
fn there(t: &Tube, along: f64, right: f64) -> Option<Sheets> {
    t.at(t.line.place([along, right]))
}

/// Room to stand the whole way along its middle, or to stoop in one short place at the most; no floor there steeper than 25 degrees, along it or across; its
/// blocks out of the way; and sizes as lava's own.
#[test]
fn a_tube_is_walked_from_end_to_end() {
    let (mut low, mut steepest, mut wide, mut long) = (0, (0.0f64, 0), Vec::new(), Vec::new());
    for (seed, t) in tubes() {
        let end = t.line.long() - 1.2 * t.half - STEP;
        let steps = |far: f64| (0..(end / far) as usize).map(move |k| k as f64 * far);
        let stoops: Vec<f64> = steps(0.25).filter(|s| there(&t, *s, 0.0).unwrap_or_else(|| panic!("{seed}: no room at all {s} m in")).room() < 2.2).collect();
        assert!(stoops.iter().all(|s| there(&t, *s, 0.0).unwrap().room() >= 1.2), "{seed}: too low to pass, at {stoops:?}");
        if let (Some(from), Some(to)) = (stoops.first(), stoops.last()) {
            assert!(to - from < 6.0, "{seed}: one stoops from {from} to {to} m in");
            low += 1;
        }
        for s in steps(0.5) {
            for right in [-0.6, 0.0, 0.6] {
                let floor = |ds: f64, dr: f64| there(&t, s + ds, right + dr).unwrap().floor;
                let lean = length([floor(0.25, 0.0) - floor(-0.25, 0.0), floor(0.0, 0.25) - floor(0.0, -0.25)]) / 0.5;
                if lean > steepest.0 {
                    steepest = (lean, seed);
                }
            }
        }
        for b in &t.blocks {
            let [s, right] = t.line.beside(b.at);
            assert!(right.abs() > 0.8 + b.wide / 2.0, "{seed}: a block of {} m in the way, {s} m in", b.wide);
            assert!(t.at(b.at).is_some_and(|a| a.room() > b.wide), "{seed}: a block through its roof");
        }
        wide.push(2.0 * t.half);
        long.push(t.line.long());
    }
    wide.sort_by(f64::total_cmp);
    long.sort_by(f64::total_cmp);
    println!("{low} have a low place; the steepest way {:.0} degrees ({}); wide {:.1}, {:.1}, {:.1} m; long {:.0}, {:.0}, {:.0}", steepest.0.atan().to_degrees(), steepest.1, wide[0], wide[500], wide[999], long[0], long[500], long[999]);
    assert!(steepest.0 < 25f64.to_radians().tan(), "{} degrees, seed {}", steepest.0.atan().to_degrees(), steepest.1);
    assert!((100..300).contains(&low), "{low}");
    assert!(wide[0] >= 4.0 && wide[999] <= 40.0);
}

/// Where its roof fell in one comes down from the open land: its floor there as high as the land at its first step, no roof over it, and under a roof by its ramp's end.
#[test]
fn a_fallen_roof_is_a_way_in() {
    for (seed, t) in tubes() {
        let Mouth::Fallen { deep, .. } = t.mouth else { continue };
        let (first, last) = (there(&t, 0.0, 0.0).unwrap(), there(&t, t.mouth.ramp(), 0.0).unwrap());
        assert!((first.floor - deep).abs() < 0.3 && first.roof > deep + 1.0, "{seed}: {first:?}, the land at {deep}");
        assert!(last.roof < t.high * 1.4 + 2.5 && last.room() > 2.2, "{seed}: {last:?}");
    }
}

/// Caves near each other have seeds near each other: how wide one is tells nothing of the next, nor how long, nor which way it falls.
#[test]
fn the_next_seed_s_tube_is_nothing_like_it() {
    let all: Vec<Tube> = (0..1000).map(|seed| Tube::new(seed, 9.81, Mouth::Hillside { face: 11.0, aside: 0.0 })).collect();
    let told: [(&str, fn(&Tube) -> f64); 3] = [("wide", |t| t.half), ("long", |t| t.line.long()), ("falls", |t| t.rises)];
    for (what, of) in told {
        let v: Vec<f64> = all.iter().map(of).collect();
        let mean = v.iter().sum::<f64>() / 1000.0;
        let (own, next) = (v.iter().map(|a| (a - mean).powi(2)).sum::<f64>(), v.windows(2).map(|w| (w[0] - mean) * (w[1] - mean)).sum::<f64>());
        assert!((next / own).abs() < 0.12, "{what}: {} alike", next / own);
    }
}

/// The same to the bit twice, and nothing in it but numbers; the next seed's another.
#[test]
fn a_tube_is_every_player_s_own_same_one() {
    let told = |t: &Tube| -> Vec<u64> {
        let all = (0..200).flat_map(|k| (-4..=4).map(move |j| (f64::from(k) * 0.9 - 4.0, f64::from(j) * 0.24)));
        all.flat_map(|(s, r)| there(t, s, r * t.half).map_or([0.0; 2], |a| [a.floor, a.roof])).chain(t.blocks.iter().flat_map(|b| [b.at[0], b.at[1], b.wide])).inspect(|v| assert!(v.is_finite())).map(f64::to_bits).collect()
    };
    for (seed, t) in tubes().take(60) {
        assert!(told(&t) == told(&Tube::new(seed, [9.81, 1.62, 3.7, 14.0][seed as usize % 4], t.mouth)), "{seed}");
    }
    let [a, b] = [1, 2].map(|seed| Tube::new(seed, 9.81, Mouth::Hillside { face: 11.0, aside: 0.0 }));
    assert!((a.half - b.half).abs() > 1e-3 && told(&a) != told(&b));
}

/// Its mesh is whole but at its mouth, looks into the cave everywhere, and lies on its two sheets.
#[test]
fn its_walls_are_whole_and_seen_from_inside() {
    let mut most = 0;
    for (seed, t) in tubes().step_by(9) {
        let open = t.mouth.ramp() + 3.0;
        let m = Mesh::of(&t, open);
        most = most.max(m.faces.len());
        assert!(m.corners.iter().all(|c| c.at.iter().chain(&c.out).all(|v| v.is_finite())), "{seed}");
        // (Two corners in one place are one: a wall of no height.)
        let mut one = std::collections::HashMap::new();
        let same: Vec<usize> = m.corners.iter().enumerate().map(|(k, c)| *one.entry(c.at.map(f32::to_bits)).or_insert(k)).collect();
        let mut edges = std::collections::HashMap::new();
        for f in &m.faces {
            let f = f.map(|i| same[i as usize]);
            for (a, b) in [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])] {
                if a != b {
                    *edges.entry((a.min(b), a.max(b))).or_insert(0) += if a < b { 1 } else { -1 };
                }
            }
        }
        let torn = edges.iter().filter(|(e, n)| **n != 0 && e.1 >= m.ring).count();
        assert!(torn == 0, "{seed}: {torn} edges of its walls have nothing beside them");
        // (Sideways alone: where a roof fell in, its broken edge stands as high as the rock was thick.)
        let far = |a: u32, b: u32| length([0, 2].map(|k| f64::from(m.corners[a as usize].at[k] - m.corners[b as usize].at[k])));
        let longest = m.faces.iter().map(|f| far(f[0], f[1]).max(far(f[1], f[2]))).fold(0.0, f64::max);
        assert!(longest < 3.0, "{seed}: a triangle {longest:.1} m wide");
        // (Its middle at half its height sees the face of all that is round it: its floor looks up, its roof down.)
        for (n, c) in m.corners.iter().enumerate().step_by(7) {
            // (Those of its walls between the two apart.)
            let k = n % m.ring;
            let floor = k <= m.columns;
            if !floor && !(m.roof(0, m.columns)..=m.roof(0, 0)).contains(&k) {
                continue;
            }
            let [x, y, z] = c.at.map(f64::from);
            let [s, right] = t.line.beside([x, z]);
            // (As high as it is there or a hair nearer its middle: by a ledge's edge its floor drops within that.)
            let by: Vec<f64> = (0..=8).filter_map(|j| t.here([s, right * (1.0 - 0.005 * f64::from(j))])).map(|h| if floor { h.floor } else { h.roof }).collect();
            let Some([low, high]) = by.iter().fold(None, |a: Option<[f64; 2]>, v| Some(a.map_or([*v; 2], |[l, h]| [l.min(*v), h.max(*v)]))) else { continue };
            // (Its ledges' upright faces apart.)
            if c.out[1].abs() > 0.6 && right.abs() < 0.6 * t.half && s > open && s < t.line.long() - 2.0 * t.half {
                assert!((c.out[1] > 0.0) == floor && y > low - 0.1 && y < high + 0.1, "{seed}: {c:?} by {low} to {high}");
            }
        }
    }
    println!("{most} triangles at the most");
    assert!(most < 220_000);
}
