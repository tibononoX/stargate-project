//! The low cacti (docs/plant-maker-plan/04-cacti.md, "Drawn, culled, tested"; 08, slice 2): a world's kinds, four at most, never two of a form,
//! none too cold for them; each within its form's sizes and triangles; old barrels 2 to 6 times as tall as wide, leaning to the sun's side; a
//! globe's tubercles never overlapping; the same seed the same kinds and models to the bit, two seeds apart; each form askable on its own.
use std::time::Instant;

use forms::flora::{Plant, STRIDE};
use forms::flora::cacti::{CHOLLA_MOST, FULL_MOST, HABITS, LOW_FORMS, LowCactus, LowForm, MID_MOST, PADS_MOST, RANGES, low_cacti, pull};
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

/// A kind within its form's ranges, its model within its triangles and its sizes. Its plants, for who asks more of them: grown once, as growing them is nearly all
/// of these tests' time.
fn holds(k: &LowCactus, w: &TreeWorld, what: &str) -> Vec<Plant> {
    let f = k.form.ranges();
    let g = pull(w.gravity);
    let plants = k.plants();
    let most = match k.form {
        LowForm::Cholla => CHOLLA_MOST,
        LowForm::Pads => PADS_MOST,
        _ => [FULL_MOST, MID_MOST],
    };
    assert_eq!(plants.len(), k.stands(), "{what}: {}", k.name());
    for p in &plants {
        let (full, mid) = (triangles(&p.full), triangles(&p.mid));
        assert!(full <= most[0] && mid <= most[1] && full > mid && mid > 0, "{what}: {} {full} full, {mid} middle", k.name());
    }
    // (Its model, `made`: a cholla's grown plant, the others' only one.)
    let p = &plants[usize::from(k.cholla.is_some())];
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
            // (A barrel a little to 6 times as tall along its axis as it is wide; its upper fifth over its lower fifth to the sun's side, +z; aside, no more than its ribs
            // begin on, the wider it is the more.)
            let ratio = k.long / k.part;
            assert!((1.25..=6.0).contains(&ratio), "{what}: a barrel {ratio} times as tall as wide");
            let mean = |lo: f64, hi: f64| {
                let (mut sum, mut n) = ([0f64; 3], 0.0);
                for c in p.full.chunks_exact(STRIDE).filter(|c| (lo..hi).contains(&(f64::from(c[1]) / k.tall)) && c[9] != 34.0) {
                    (sum[0], sum[1], sum[2], n) = (sum[0] + f64::from(c[0]), sum[1] + f64::from(c[1]), sum[2] + f64::from(c[2]), n + 1.0);
                }
                sum.map(|v| v / n)
            };
            let (low, high) = (mean(0.0, 0.2), mean(0.8, 1.01));
            let (dz, dx, dy) = (high[2] - low[2], high[0] - low[0], high[1] - low[1]);
            assert!(dz > 0.5 * (0.12f64).tan() * dy && dx.abs() < 0.02 * (dy + k.part), "{what}: its top {dz} m to the sun's side, {dx} m aside, over {dy} m");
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
            // (No pad of a prickly pear hangs, as the real ones' never do: each rises from the ground or from an older one.)
            for (i, (foot, tip, from)) in k.pads().iter().enumerate() {
                assert!(tip[1] > foot[1] && from.is_none_or(|f| f < i), "{what}: pad {i} from {foot:?} to {tip:?}");
            }
            assert!(k.parts as f64 >= f.parts[0] && k.parts as f64 <= f.parts[1], "{what}: {} parts", k.parts);
        }
    }
    plants
}

/// A cholla's four plants stand as their way of growing has them: every joint from another's end or from the ground, none under it; as many as its form
/// allows, fewer on its young one; a joint as thick as its habit's, its old wood thicker the lower, a trunk no thicker than the largest (25 cm, F233), no
/// thinner than what it carries; its crown as wide as its habit's, never a bare pole under a tuft but where its habit's trunk is bare.
fn joints_hold(k: &LowCactus, what: &str) {
    let Some(c) = &k.cholla else { return };
    let (h, what) = (c.habit(), format!("{what}: {} {}", c.habit().name, k.seed));
    // (How far p is off a joint, from its foot to its end.)
    let off = |p: [f64; 3], (a, b): ([f64; 3], [f64; 3])| {
        let (d, v): ([f64; 3], [f64; 3]) = (core::array::from_fn(|i| b[i] - a[i]), core::array::from_fn(|i| p[i] - a[i]));
        let t = ((0..3).map(|i| v[i] * d[i]).sum::<f64>() / (0..3).map(|i| d[i] * d[i]).sum::<f64>()).clamp(0.0, 1.0);
        (0..3).map(|i| (v[i] - t * d[i]).powi(2)).sum::<f64>().sqrt()
    };
    let all: Vec<_> = (0..k.stands()).map(|nth| k.joints(nth)).collect();
    assert!((1..all.len()).all(|nth| !all[..nth].contains(&all[nth])), "{what}: two plants alike");
    let mut stood = Vec::new();
    for (nth, joints) in all.iter().enumerate() {
        let up: Vec<_> = joints.iter().filter(|j| j.1[1] > 0.08 * k.tall).collect();
        stood.push((up.len(), up.iter().map(|j| j.1[1]).fold(0.0, f64::max)));
        assert!(joints.len() <= RANGES[2].parts[1] as usize + 100, "{what}: {} joints", joints.len());
        assert!(joints.iter().all(|j| j.0[1] > -0.02 && j.1[1] > -0.02), "{what}: a joint under the ground");
        // (Borne: from the ground, or somewhere along another.)
        for (i, j) in joints.iter().enumerate() {
            // (Those laid just before it first: what bears it is most often one of them.)
            let borne = j.0[1] < 0.08 || joints[..i].iter().rev().chain(&joints[i + 1..]).any(|b| off(j.0, (b.0, b.1)) < 1e-6);
            assert!(borne, "{what}: a joint hangs in the air at {:?}", j.0);
        }
        // (Its joints as long as its kind's, the crown's: none drawn out to make up its height.)
        let mut long: Vec<f64> = joints.iter().skip(joints.len() / 4).map(|j| (0..3).map(|i| (j.1[i] - j.0[i]).powi(2)).sum::<f64>().sqrt() / k.part).collect();
        long.sort_by(f64::total_cmp);
        let mean = long[long.len() / 2];
        assert!((0.5..=1.4).contains(&mean), "{what}: its joints {mean:.2} of what its kind's are, plant {nth}, {} of them", joints.len());
        let (trunk, tip) = (joints[0].2[0], joints.iter().fold(9.0f64, |a, j| a.min(j.2[0])));
        assert!(trunk >= 0.99 * tip && trunk < 0.13 && (tip - 0.5 * c.thick).abs() < 1e-9, "{what}: a trunk {:.1} cm thick, its joints {:.1}", 200.0 * trunk, 200.0 * tip);
        assert!(joints.iter().all(|j| (0.2 * c.coat..=1.001 * c.coat).contains(&j.2[1])), "{what}: its coat");
    }
    // (Its young one the smallest with the fewest joints, its old one the tallest.)
    assert!(stood[0].0 < stood[1].0 && stood[0].1 < 0.7 * stood[1].1 && stood[3].1 > stood[1].1, "{what}: {stood:?}");
    // (Its crown's own width: `wide` counts the joints dropped round its foot too.)
    let grown = &all[1];
    let crown = grown.iter().filter(|j| j.1[1] > 0.3 * k.tall).map(|j| 2.0 * (j.1[0].hypot(j.1[2]) + j.2[1])).fold(0.0, f64::max) / k.tall;
    assert!((0.5..=1.5).contains(&crown), "{what}: {:.2} m high, its crown {crown:.2} as wide, asked {:.2}", k.tall, c.wide);
    // (A limb a quarter of the way out to its crown's edge, no higher than that.)
    let lowest = grown.iter().filter(|j| j.0[1] > 0.08 * k.tall && j.1[0].hypot(j.1[2]) > 0.125 * crown * k.tall).map(|j| j.1[1]).fold(k.tall, f64::min);
    assert!(lowest < (h.bare[1] + 0.3) * k.tall, "{what}: a bare pole {lowest:.2} of {:.2} m", k.tall);
}

/// Each way of growing, by its name: its four plants hold at a hundred seeds, a bitter place asks only the hardy; no two of its plants alike.
#[test]
fn a_cholla_grows_five_ways() {
    // (Each way on a thread of its own: five hundred kinds grown whole, a minute and a half one after the other.)
    std::thread::scope(|all| {
        for way in 0..HABITS.len() {
            all.spawn(move || a_way_holds(way));
        }
    });
}
/// A way of growing over a hundred seeds: each its form's, its plants unlike one another; and none where its cold would kill it.
fn a_way_holds(way: usize) {
    let (w, h) = (earth(1.0), &HABITS[way]);
    let (mut most, mut sizes, mut wide) = ([0usize; 2], [f64::INFINITY, 0.0], [f64::INFINITY, 0.0]);
    for seed in 1..=100 {
        let k = LowCactus::cholla_of(way, seed, &places()[0].1, &w, &RANGES[2]);
        assert_eq!(k.cholla.as_ref().map(|c| c.habit), Some(way));
        for p in holds(&k, &w, h.name) {
            (most[0], most[1]) = (most[0].max(triangles(&p.full)), most[1].max(triangles(&p.mid)));
        }
        (sizes[0], sizes[1]) = (k.tall.min(sizes[0]), k.tall.max(sizes[1]));
        (wide[0], wide[1]) = (wide[0].min(k.wide / k.tall), wide[1].max(k.wide / k.tall));
    }
    println!("{}: {:.2} to {:.2} m, {:.2} to {:.2} as wide; at most {} triangles in full, {} at its middle level", h.name, sizes[0], sizes[1], wide[0], wide[1], most[0], most[1]);
    // (A place each lives in, by its cold: the kinds drawn there live through it.)
    for (what, place) in places().into_iter().take(3) {
        let frost = place.coldest() - forms::flora::cacti::FROST;
        for k in (1..=60).map(|seed| LowCactus::of(LowForm::Cholla, seed, &place, &w)) {
            assert!(k.cholla.as_ref().is_some_and(|c| c.habit().cold <= frost), "{what}: {:?} at {frost:.0} °C", k.cholla.map(|c| c.habit().name));
        }
    }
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
                // (Their models on a quarter of them: each form's are looked at place by place by `each_form_is_askable_on_its_own`.)
                if seed % 4 == 0 {
                    holds(k, &w, what);
                }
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
                let f = form as usize;
                for p in holds(&k, &w, what) {
                    most[f] = [most[f][0].max(triangles(&p.full)), most[f][1].max(triangles(&p.mid))];
                }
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
