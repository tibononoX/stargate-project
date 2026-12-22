//! The low cacti (docs/plant-maker-plan/04-cacti.md, "Drawn, culled, tested"; 08, slice 2): a world's kinds, four at most, never two of a form,
//! none too cold for them; each within its form's sizes and triangles; old barrels 2 to 6 times as tall as wide, leaning to the sun's side; a
//! globe's tubercles never overlapping; the same seed the same kinds and models to the bit, two seeds apart; each form askable on its own.
use std::time::Instant;

use forms::flora::STRIDE;
use forms::flora::cacti::{FULL_MOST, LOW_FORMS, LowCactus, LowForm, MID_MOST, RANGES, low_cacti, pull};
use forms::place::{TreePlace, TreeWorld};

const SEEDS: u32 = 200;

fn earth(gravity: f64) -> TreeWorld {
    TreeWorld { gravity, pressure: 1.0, mass: 29.0, oxygen: 0.21, co2: 420.0, star: 5778.0, sun: 1.0, harsh: 0.0 }
}
/// Places, from its summer on: a hot desert (Sonoran), thorn scrub, a cold desert (the Great Basin), a high cold steppe, one too cold for any.
fn places() -> [(&'static str, TreePlace); 5] {
    let p = |warmth: [f64; 4], rain: [f64; 4], drying: f64| TreePlace { warmth, rain, drying, wind: 3.0, open: 0.9 };
    [
        ("hot desert", p([32.0, 24.0, 13.0, 22.0], [0.2, 0.1, 0.15, 0.05], 2.2)),
        ("thorn scrub", p([29.0, 26.0, 20.0, 27.0], [0.7, 0.4, 0.1, 0.2], 1.6)),
        ("cold desert", p([22.0, 9.0, -1.0, 9.0], [0.15, 0.2, 0.25, 0.25], 1.0)),
        ("cold steppe", p([17.0, 5.0, -14.0, 5.0], [0.4, 0.3, 0.15, 0.3], 0.7)),
        ("too cold", p([10.0, -5.0, -25.0, -5.0], [0.3, 0.3, 0.2, 0.3], 0.5)),
    ]
}
fn triangles(mesh: &[f32]) -> usize {
    mesh.len() / STRIDE / 3
}

/// A kind within its form's ranges, its model within its triangles and its sizes.
fn holds(k: &LowCactus, w: &TreeWorld, what: &str) {
    let f = k.form.ranges();
    let g = pull(w.gravity);
    let p = k.made();
    let (full, mid) = (triangles(&p.full), triangles(&p.mid));
    assert!(full <= FULL_MOST && mid <= MID_MOST, "{what}: {} {full} full, {mid} middle", k.name());
    assert!(full > mid && mid > 0, "{what}: {} {full} full, {mid} middle", k.name());
    let (lo, hi) = (f.tall[0] * g, f.tall[1] * g);
    assert!(k.tall >= lo * 0.999 && k.tall <= hi * 1.001, "{what}: {} {} m, not {lo} to {hi}", k.name(), k.tall);
    assert!(k.sized[0] >= lo * 0.999 && k.sized[0] + k.sized[1] <= hi * 1.001 && k.sized[1] >= 0.0, "{what}: {} sized {:?}", k.name(), k.sized);
    assert!((k.scale * k.tall - 1.0).abs() < 1e-9 && k.room > 0.0 && k.ball.radius > 0.4, "{what}: {} {:?}", k.name(), (k.scale, k.room, k.ball));
    assert!((0.0..=0.7).contains(&k.spines) && (0.06..=0.15).contains(&k.deep), "{what}: {}", k.name());
    assert!(k.skin.iter().chain(&k.spine).chain(&k.flower).all(|c| (0.0..=1.0).contains(c)), "{what}: {} colours", k.name());
    assert!(k.year.iter().any(|l| l.bloom.is_some()) && k.year.iter().any(|l| l.fruit.is_some()), "{what}: {} year", k.name());
    match k.form {
        LowForm::Barrel => {
            assert!((f.ribs[0]..=f.ribs[1]).contains(&k.ribs), "{what}: barrel's {} ribs", k.ribs);
            // (An old barrel 2 to 6 times as tall along its axis as it is wide; its upper fifth over its lower fifth to the sun's side, +z.)
            let ratio = k.long / k.part;
            assert!((2.0..=6.0).contains(&ratio), "{what}: a barrel {ratio} times as tall as wide");
            let mean = |lo: f64, hi: f64| {
                let (mut sum, mut n) = ([0f64; 3], 0.0);
                for c in p.full.chunks_exact(STRIDE).filter(|c| (lo..hi).contains(&(f64::from(c[1]) / k.tall)) && c[9] != 34.0) {
                    (sum[0], sum[1], sum[2], n) = (sum[0] + f64::from(c[0]), sum[1] + f64::from(c[1]), sum[2] + f64::from(c[2]), n + 1.0);
                }
                sum.map(|v| v / n)
            };
            let (low, high) = (mean(0.0, 0.2), mean(0.8, 1.01));
            let (dz, dx, dy) = (high[2] - low[2], high[0] - low[0], high[1] - low[1]);
            assert!(dz > 0.5 * (0.12f64).tan() * dy && dx.abs() < 0.02 * dy, "{what}: its top {dz} m to the sun's side, {dx} m aside, over {dy} m");
            assert!(k.lean >= f.lean[0] && k.lean <= f.lean[1], "{what}: leaning {}", k.lean);
        }
        LowForm::Globes => {
            assert!((3..=100).contains(&k.parts), "{what}: {} heads", k.parts);
            assert!(k.part >= f.part[0] * g * 0.999 && k.part <= f.part[1] * g * 1.001, "{what}: heads {} m wide", k.part);
            assert!(k.ribs == 0 || (f.ribs[0]..=f.ribs[1]).contains(&k.ribs), "{what}: a hedgehog's {} ribs", k.ribs);
            for head in k.tubercles() {
                for (i, (a, ra)) in head.iter().enumerate() {
                    for (b, rb) in &head[..i] {
                        let d = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
                        assert!(d >= (ra + rb) * (1.0 - 1e-9), "{what}: tubercles {d} apart, {} wide", ra + rb);
                    }
                }
            }
        }
        LowForm::Cholla | LowForm::Pads => {
            assert!(k.part >= f.part[0] * g * 0.999 && k.part <= f.part[1] * g * 1.001, "{what}: its part {} m", k.part);
            joints_hold(k, what);
            assert!(k.parts as f64 >= f.parts[0] && k.parts as f64 <= f.parts[1], "{what}: {} parts", k.parts);
        }
    }
}

/// A cholla's joints read stout, not as sticks: each at least a seventh as thick as long as it is seen, its coat of spines with it, a fifth on the
/// whole (a tall cane's joints, some 40 cm by 9); its trunk by what it carries no thinner than its tips in their coat, no thicker than the largest canes' (25 cm, F176).
fn joints_hold(k: &LowCactus, what: &str) {
    let joints = k.joints();
    if joints.is_empty() {
        return;
    }
    let long = |(a, b, _): &([f64; 3], [f64; 3], f64)| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
    let stout: Vec<f64> = joints.iter().map(|j| 2.0 * j.2 / long(j)).collect();
    let mean = stout.iter().sum::<f64>() / stout.len() as f64;
    assert!(stout.iter().all(|s| *s > 1.0 / 7.0) && mean > 0.2, "{what}: joints {mean:.2} as thick as long, the thinnest {:.2}", stout.iter().fold(9.0f64, |a, b| a.min(*b)));
    // (Not a bare trunk under a tuft, as a small tree: what stands off its trunk's line, by its joints' lengths, begins low, as much of it in its lower
    // half as makes it seen there.)
    let off = |j: &&([f64; 3], [f64; 3], f64)| j.1[1] > 0.12 * k.tall && (j.1[0] - joints[0].0[0]).hypot(j.1[2] - joints[0].0[2]) > 0.06 * k.tall;
    let all: f64 = joints.iter().filter(off).map(&long).sum();
    let low: f64 = joints.iter().filter(off).filter(|j| 0.5 * (j.0[1] + j.1[1]) < 0.55 * k.tall).map(&long).sum();
    assert!(low > if k.tall > 1.0 { 0.3 } else { 0.12 } * all, "{what}: {:.2} of its branches in its lower half, {:.1} m high", low / all, k.tall);
    let (trunk, tip) = (joints[0].2, joints.iter().fold(9.0f64, |a, j| a.min(j.2)));
    assert!(trunk > 0.95 * tip && trunk < 0.125 && tip < 0.075, "{what}: a trunk {:.0} cm thick, its thinnest joint {:.0}", 200.0 * trunk, 200.0 * tip);
}

#[test]
fn a_world_s_low_cacti_are_its_places() {
    let w = earth(1.0);
    let mut seen = [0usize; 4];
    for (what, place) in places() {
        for seed in 1..=SEEDS {
            let kinds = low_cacti(seed, &place, &w, 4);
            if what == "too cold" {
                assert!(kinds.is_empty(), "{what}: {seed}");
                continue;
            }
            assert!(!kinds.is_empty() && kinds.len() <= 4, "{what}: {seed}: {}", kinds.len());
            for (i, k) in kinds.iter().enumerate() {
                assert!(kinds[..i].iter().all(|o| o.form != k.form), "{what}: {seed}: two {}", k.name());
                assert!(k.cold >= k.form.ranges().cold[0] && k.cold <= k.form.ranges().cold[1], "{what}: {seed}: {} to {} °C", k.name(), k.cold);
                assert!(k.form.ranges().cold[0] <= place.coldest() - forms::flora::cacti::FROST, "{what}: {seed}: {} too cold", k.name());
                seen[k.form as usize] += 1;
                holds(k, &w, what);
            }
            assert!(low_cacti(seed, &place, &w, 1).len() == 1 && low_cacti(seed, &place, &w, 0).is_empty(), "{what}: {seed}: room");
        }
    }
    println!("kinds by form on {SEEDS} seeds × 4 places: {seen:?}");
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
    // (Only pads live through the steppe's −27 °C.)
    assert!(low_cacti(5, &places()[3].1, &w, 4).iter().all(|k| k.form == LowForm::Pads));
}

#[test]
fn they_stand_taller_in_a_low_pull() {
    let (low, high) = (earth(0.4), earth(2.0));
    let place = places()[0].1;
    for seed in 1..=40 {
        for (k, w) in low_cacti(seed, &place, &low, 4).iter().map(|k| (k, &low)).chain(low_cacti(seed, &place, &high, 4).iter().map(|k| (k, &high))) {
            holds(k, w, "low or high pull");
        }
        let (a, b) = (low_cacti(seed, &place, &low, 4), low_cacti(seed, &place, &high, 4));
        for (x, y) in a.iter().zip(&b).filter(|(x, y)| x.form == y.form && x.form != LowForm::Globes) {
            assert!(x.tall > y.tall, "{seed}: {} {} m in a low pull, {} m in a high one", x.name(), x.tall, y.tall);
        }
    }
}

#[test]
fn the_same_seed_the_same_cacti() {
    let w = earth(1.0);
    for (what, place) in places().into_iter().take(3) {
        for seed in [1, 77, 3000, 123_456] {
            let (a, b) = (low_cacti(seed, &place, &w, 4), low_cacti(seed, &place, &w, 4));
            assert_eq!(a, b, "{what}: {seed}");
            for (x, y) in a.iter().zip(&b) {
                let (p, q) = (x.made(), y.made());
                assert!(p.full.iter().zip(&q.full).all(|(u, v)| u.to_bits() == v.to_bits()) && p.full.len() == q.full.len(), "{what}: {seed}");
                assert!(p.mid.iter().zip(&q.mid).all(|(u, v)| u.to_bits() == v.to_bits()) && p.mid.len() == q.mid.len(), "{what}: {seed}");
            }
            // (Two seeds apart: a form both have is another kind of it.)
            let c = low_cacti(seed + 1, &place, &w, 4);
            for x in &a {
                if let Some(y) = c.iter().find(|y| y.form == x.form) {
                    assert!(x.part != y.part || x.shape != y.shape || x.skin != y.skin, "{what}: {seed}: {} twins", x.name());
                }
            }
        }
    }
}

#[test]
fn each_form_is_askable_on_its_own() {
    let w = earth(1.0);
    let mut most = [[0usize; 2]; 4];
    let mut sizes = [[f64::INFINITY, 0.0]; 4];
    for (what, place) in places() {
        for seed in 1..=SEEDS {
            for (name, form) in LOW_FORMS {
                let k = LowCactus::of(form, seed, &place, &w);
                assert!(k.form == form && k.name() == name, "{what}: {seed}: {name}");
                holds(&k, &w, what);
                let p = k.made();
                let f = form as usize;
                most[f] = [most[f][0].max(triangles(&p.full)), most[f][1].max(triangles(&p.mid))];
                sizes[f] = [sizes[f][0].min(k.tall), sizes[f][1].max(k.tall)];
            }
        }
    }
    for (name, form) in LOW_FORMS {
        let f = form as usize;
        println!("{name}: at most {} triangles in full, {} at its middle level; {:.2} to {:.2} m", most[f][0], most[f][1], sizes[f][0], sizes[f][1]);
    }
    assert_eq!(RANGES.len(), LOW_FORMS.len());
}

#[test]
fn four_are_made_in_some_milliseconds() {
    let (w, place) = (earth(1.0), places()[0].1);
    let mut worst = 0f64;
    for seed in 1..=20 {
        let start = Instant::now();
        let kinds: Vec<LowCactus> = LOW_FORMS.iter().map(|(_, form)| LowCactus::of(*form, seed, &place, &w)).collect();
        let made: usize = kinds.iter().map(|k| k.made().full.len()).sum();
        worst = worst.max(start.elapsed().as_secs_f64() * 1000.0);
        assert!(made > 0);
    }
    println!("four kinds drawn and made (each twice: measured, then made): at most {worst:.1} ms");
    assert!(worst < 200.0, "{worst} ms");
}
