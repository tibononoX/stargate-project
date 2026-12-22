//! The mushrooms (docs/plant-maker-plan/05-mushrooms.md, "Drawn, culled, tested"): a world's kinds, four at most, never two of a form, each where it may
//! grow; each within its form's proportions, no cap over a hand; none in another; a mushroom's triangles; the same seed the same kinds and models to the
//! bit, two seeds apart; the most of them in their autumn; each form askable on its own.
use std::time::Instant;

use forms::flora::STRIDE;
use forms::flora::fungi::{FORMS, FULL_MOST, Form, Grounds, HAND, Home, MID_MOST, MOST, Mushroom, laid, mushrooms};
use forms::place::{TreePlace, TreeWorld};

const SEEDS: u32 = 200;
const EARTH: TreeWorld = TreeWorld { gravity: 1.0, pressure: 1.0, mass: 29.0, oxygen: 0.21, co2: 420.0, star: 5778.0, sun: 1.0, harsh: 0.0 };

fn place(warmth: [f64; 4], rain: f64) -> TreePlace {
    TreePlace { warmth, rain: [rain; 4], drying: 0.7, wind: 3.0, open: 0.3 }
}
/// Grounds: a cool oak wood and its meadows, a taiga, a jungle, a steppe alone.
fn grounds() -> [(&'static str, Grounds); 4] {
    let (cool, cold, hot, dry) = (place([17.0, 9.0, 1.0, 9.0], 0.9), place([14.0, 1.0, -14.0, 1.0], 0.5), place([27.0, 26.0, 25.0, 26.0], 2.4), place([20.0, 8.0, -4.0, 8.0], 0.6));
    [
        ("a cool wood", Grounds { woods: Some(cool), needles: 0.1, meadows: Some(cool) }),
        ("a taiga", Grounds { woods: Some(cold), needles: 0.9, meadows: Some(cold) }),
        ("a jungle", Grounds { woods: Some(hot), needles: 0.0, meadows: None }),
        ("a steppe", Grounds { woods: None, needles: 0.0, meadows: Some(dry) }),
    ]
}

/// A kind within its form's proportions, its model within its triangles and its size.
fn holds(k: &Mushroom, what: &str) {
    let (f, what) = (k.form.ranges(), format!("{what}: {}", k.name()));
    let within = |v: f64, r: [f64; 2]| v >= r[0] - 1e-9 && v <= r[1] + 1e-9;
    assert!(within(k.cap, f.cap) && k.cap <= HAND, "{what}: a cap of {} m", k.cap);
    assert!(within(k.high, f.high) && within(k.thick, f.thick), "{what}: {} high, {} thick", k.high, k.thick);
    let all = laid(k);
    assert!(!all.is_empty() && all.len() <= k.many as usize && all.iter().all(|o| o.cap <= k.cap + 1e-9), "{what}: {} of {}", all.len(), k.many);
    for (i, a) in all.iter().enumerate() {
        for b in &all[..i] {
            // (A tuft's caps crowd over one another, their stems apart; the others' caps clear.)
            let (d, near) = ((a.at[0] - b.at[0]).hypot(a.at[1] - b.at[1]), if k.form == Form::WoodTuft { 0.5 * k.thick } else { 0.5 });
            assert!(d >= near * (a.cap + b.cap), "{what}: one in another, {d} m apart");
        }
    }
    let p = k.made();
    let (full, mid) = (p.full.len() / STRIDE / 3, p.mid.len() / STRIDE / 3);
    assert!(full <= FULL_MOST * all.len() && mid <= MID_MOST * all.len() && mid < full, "{what}: {full} and {mid} triangles, {} of them", all.len());
    let (mut far, mut low) = (0f64, 0f64);
    for c in p.full.chunks_exact(STRIDE) {
        assert!(c.iter().all(|v| v.is_finite()), "{what}: a corner");
        let n = (c[3] * c[3] + c[4] * c[4] + c[5] * c[5]).sqrt();
        assert!((n - 1.0).abs() < 1e-3, "{what}: a way out {n} long");
        (far, low) = (far.max(f64::from(c[0]).hypot(f64::from(c[2]))), low.min(f64::from(c[1])));
    }
    assert!(low > -0.06, "{what}: {low} m under its ground");
    assert!(far <= 0.5 * k.spread * k.cap + 1.2 * k.cap, "{what}: {far} m wide");
    assert!(k.tall <= 2.0 * f.high[1] * k.cap && (k.scale * k.tall - 1.0).abs() < 1e-9 && k.ball.radius > 0.3, "{what}: {} m, {:?}", k.tall, k.ball);
    assert!((k.sized[0] + k.sized[1] - k.tall).abs() < 1e-9 && k.sized[1] > 0.0, "{what}: {:?}", k.sized);
    assert!(k.colour.iter().chain(&k.foot).chain(&k.gills).all(|c| (0.02..=0.95).contains(c)), "{what}: {:?}", k.colour);
}

#[test]
fn a_world_s_mushrooms_hold_their_forms() {
    let (mut met, mut n, mut colours) = ([0usize; 7], 0usize, Vec::new());
    let from = Instant::now();
    for (what, g) in grounds() {
        for seed in 0..SEEDS {
            let all = mushrooms(seed, &g, &EARTH);
            assert!(!all.is_empty() && all.len() <= MOST, "{what} {seed}: {}", all.len());
            for (i, k) in all.iter().enumerate() {
                assert!(all[..i].iter().all(|o| o.form != k.form), "{what} {seed}: two of a form");
                assert!(k.form.homes().contains(&k.home) && (if k.home == Home::Woods { g.woods } else { g.meadows }).is_some(), "{what} {seed}: {}", k.name());
                met[k.form as usize] += 1;
                n += 1;
                if seed < 40 {
                    holds(k, &format!("{what} {seed}"));
                }
                if k.form == Form::WoodTuft && what == "a cool wood" {
                    colours.push(k.colour);
                }
            }
        }
    }
    println!("{n} kinds, {:.2} ms each with their looks; {met:?} of each form", from.elapsed().as_secs_f64() * 1000.0 / n as f64);
    assert!(met.iter().all(|m| *m > 0), "every form met: {met:?}");
    assert!(colours.iter().enumerate().all(|(i, a)| colours[..i].iter().all(|b| a != b)), "no two worlds' the same");
    assert!(mushrooms(1, &Grounds::default(), &EARTH).is_empty(), "none on bare ground");
}

#[test]
fn the_same_seed_makes_the_same_mushrooms() {
    let g = grounds()[0].1;
    let (a, b, c) = (mushrooms(11, &g, &EARTH), mushrooms(11, &g, &EARTH), mushrooms(12, &g, &EARTH));
    assert!(a == b && a != c);
    let bits = |k: &Mushroom| k.made().full.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    assert!(a.iter().zip(&b).all(|(x, y)| bits(x) == bits(y)));
    for (name, form) in FORMS {
        let k = Mushroom::of(form, 5, &place([17.0, 9.0, 1.0, 9.0], 0.9), &EARTH);
        assert_eq!((k.name(), k.form), (name, form));
        holds(&k, "asked by name");
        // (The most in its autumn, none in its deepest winter but a tuft's few.)
        let at = |p: f64| k.standing(p);
        assert!((0..32).all(|i| at(f64::from(i) / 32.0) <= at(0.5).max(at(0.625))) && at(0.75) <= 0.4 && (at(0.3) - at(1.3)).abs() < 1e-12, "{name}");
    }
}
