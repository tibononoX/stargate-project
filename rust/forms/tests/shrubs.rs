//! The bushes (docs/plant-maker-plan/09-bushes.md, "Tested"): a world's kinds, eight at most, never two of a form, each for places its world has; each within
//! its form's ranges, its model within its triangles, on its ground, none over 6 m; its dead stems and its year as its form's; the same seed the same
//! kinds and models to the bit, two seeds apart; each form askable on its own.
use std::time::Instant;

use forms::flora::STRIDE;
use forms::flora::shrubs::{Blade, FORMS, FULL_MOST, Form, Grounds, HOMES, Home, MID_MOST, MOST, Shrub, shrubs};
use forms::place::{TreePlace, TreeWorld};
use forms::year::Habit;

const SEEDS: u32 = 1000;
const EARTH: TreeWorld = TreeWorld { gravity: 1.0, pressure: 1.0, mass: 29.0, oxygen: 0.21, co2: 420.0, star: 5778.0, sun: 1.0, harsh: 0.0 };

fn place(warmth: [f64; 4], rain: [f64; 4], drying: f64) -> TreePlace {
    TreePlace { warmth, rain, drying, wind: 4.0, open: 0.6 }
}
/// A place of each sort, after the Earth's.
fn of(home: Home) -> TreePlace {
    match home {
        Home::Mild => place([17.0, 9.0, 1.0, 9.0], [0.8; 4], 0.6),
        Home::Cold => place([12.0, -2.0, -18.0, -2.0], [0.45; 4], 0.3),
        Home::Wet => place([18.0, 10.0, 2.0, 10.0], [1.2; 4], 0.6),
        Home::Savanna => place([28.0, 26.0, 21.0, 26.0], [1.9, 0.9, 0.05, 0.6], 1.6),
        Home::Desert => place([31.0, 21.0, 10.0, 20.0], [0.2, 0.1, 0.15, 0.05], 2.1),
        Home::DrySummer => place([25.0, 16.0, 9.0, 17.0], [0.1, 0.6, 1.2, 0.6], 1.1),
        Home::Heath => place([14.0, 9.0, 4.0, 9.0], [1.1; 4], 0.5),
        Home::Jungle => place([27.0, 26.0, 25.0, 26.0], [2.4; 4], 1.4),
    }
}
/// A world with some of them: which, a bit each; the first the widest.
fn grounds(which: u32) -> Grounds {
    core::array::from_fn(|i| (which >> i & 1 == 1).then(|| (of(HOMES[i]), 1.0 / (i + 1) as f64)))
}

/// A kind within its form's ranges, its model whole, on its ground, within its triangles.
fn holds(k: &Shrub, what: &str) {
    let (f, what) = (k.form.ranges(), format!("{what}: {}", k.name()));
    let within = |v: f64, r: [f64; 2]| v >= r[0] - 1e-9 && v <= r[1] + 1e-9;
    assert!(within(k.high, f.tall) && within(k.wide, f.wide) && within(k.dead, f.dead) && within(k.drop, f.drop), "{what}: {} m, {} wide", k.high, k.wide);
    assert!(f64::from(k.stems) >= f.stems[0] && f64::from(k.stems) <= f.stems[1] && k.high <= 6.0, "{what}: {} stems", k.stems);
    if let Blade::Own { long, ratio, .. } = f.blade {
        assert!(within(k.leaf.long, long) && within(k.leaf.ratio, ratio), "{what}: a leaf of {} m", k.leaf.long);
    }
    let p = k.made();
    let (full, mid) = (p.full.len() / STRIDE / 3, p.mid.len() / STRIDE / 3);
    assert!(full <= FULL_MOST && mid <= MID_MOST && mid * 2 < full, "{what}: {full} and {mid} triangles");
    let (mut far, mut low) = (0f64, 0f64);
    for c in p.full.chunks_exact(STRIDE).chain(p.mid.chunks_exact(STRIDE)) {
        assert!(c.iter().all(|v| v.is_finite()), "{what}: a corner");
        let n = f64::from(c[3] * c[3] + c[4] * c[4] + c[5] * c[5]).sqrt();
        assert!((n - 1.0).abs() < 1e-3, "{what}: a way out {n} long");
        (far, low) = (far.max(f64::from(c[0]).hypot(f64::from(c[2]))), low.min(f64::from(c[1])));
    }
    let leads = if f.leaders > 0 { 2.6 } else { 1.0 };
    assert!(low > -0.3 * k.high - 0.03, "{what}: {low} m under its ground");
    // (A spray at the end of a shoot, past its outline.)
    let past = k.high * (1.4 * f.shoot + 1.3 * f.spray) + 1.3 * f.flowers.long;
    assert!(far <= 0.5 * k.wide * k.high + past, "{what}: {far} m out for {}", 0.5 * k.wide * k.high);
    let over = (1.0 + f.arch) * leads * k.high + past;
    assert!(k.tall > 0.6 * k.high && k.tall <= over && (k.scale * k.tall - 1.0).abs() < 1e-9 && k.ball.radius > 0.3, "{what}: {} m of {}, {:?}", k.tall, k.high, k.ball);
    assert!((k.sized[0] + k.sized[1] - k.tall).abs() < 1e-9 && k.mean.iter().all(|c| (0.0..=1.0).contains(c)), "{what}: {:?}", k.mean);
}

#[test]
fn a_world_s_bushes_hold_their_forms() {
    let (mut met, mut n) = ([0usize; FORMS.len()], 0usize);
    let from = Instant::now();
    for seed in 0..SEEDS {
        // (Every mix of places in turn.)
        let which = seed * 37 % 255 + 1;
        let g = grounds(which);
        let all = shrubs(seed, &g, &EARTH);
        let homes = g.iter().flatten().count();
        assert!(!all.is_empty() && all.len() <= MOST && all.len() >= homes.min(5), "{seed}: {} for {homes} places", all.len());
        let mut served = 0u8;
        for (i, k) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|o| o.form != k.form), "{seed}: two of a form");
            assert!(k.homes != 0 && u32::from(k.homes) & !which == 0, "{seed}: {} where its world has no place for it", k.name());
            assert!((0..8).filter(|h| k.homes >> h & 1 == 1).all(|h| HOMES[h].forms().iter().any(|f| f.contains(&k.form))), "{seed}: {}", k.name());
            served |= k.homes;
            met[k.form as usize] += 1;
            n += 1;
            if seed < 60 {
                holds(k, &format!("{seed}"));
            }
        }
        assert_eq!(u32::from(served), which, "{seed}: a place without a bush");
    }
    println!("{n} kinds, {:.2} ms each with their looks; {met:?} of each form", from.elapsed().as_secs_f64() * 1000.0 / n as f64);
    assert!(FORMS.iter().all(|(_, f)| met[*f as usize] > 0 || *f == Form::Krummholz), "every form met but the tree line's: {met:?}");
    assert!(shrubs(1, &Grounds::default(), &EARTH).is_empty(), "none where nothing grows");
}

#[test]
fn the_same_seed_makes_the_same_bushes() {
    let g = grounds(255);
    let (a, b, c) = (shrubs(11, &g, &EARTH), shrubs(11, &g, &EARTH), shrubs(12, &g, &EARTH));
    assert!(a == b && a != c);
    let bits = |k: &Shrub| k.made().full.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    assert!(a.iter().zip(&b).all(|(x, y)| bits(x) == bits(y)));
    for (name, form) in FORMS {
        let home = HOMES.into_iter().find(|h| h.forms().iter().any(|f| f.contains(&form))).unwrap_or(Home::Cold);
        let k = Shrub::of(form, 5, &of(home), &EARTH);
        assert_eq!((k.name(), k.form), (name, form));
        holds(&k, "asked by name");
        let p = k.made();
        println!("{name}: {:.2} m, {} and {} triangles, a leaf of {:.3} m, {:?}", k.tall, p.full.len() / STRIDE / 3, p.mid.len() / STRIDE / 3, k.leaf.long, k.habit);
    }
}

/// Its year: a kind always leafed keeps them; one that sheds stands bare in a hard winter, its twigs' colour then; its flowers at their most in their
/// moment and gone half a year on.
#[test]
fn a_bush_lives_its_year() {
    for (name, form) in FORMS {
        for seed in 0..20 {
            let k = Shrub::of(form, seed, &of(Home::Mild), &EARTH);
            let leaves = |p: f64| k.look(p).leaves;
            if k.ranges.keeps {
                assert!(k.habit == Habit::Keeps && (0..32).all(|i| leaves(f64::from(i) / 32.0) == 1.0), "{name}");
            }
            if k.habit == Habit::Cold {
                assert!(leaves(0.25) > 0.95 && leaves(0.75) < 0.6, "{name} {seed}: {} in summer, {} in winter", leaves(0.25), leaves(0.75));
            }
            let at = k.ranges.flowers.at;
            assert!((k.look(at).bloom[3] - k.ranges.flowers.share).abs() < 1e-9 && k.look(at + 0.5).bloom[3] == 0.0, "{name}");
            let far = k.far(&k.look(at));
            assert!(far.iter().all(|c| (0.0..=1.2).contains(c)), "{name}: {far:?}");
        }
    }
}
