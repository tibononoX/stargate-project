//! The small plants (docs/plant-maker-plan/10-small-plants.md, "Tested"): a world's kinds, twenty-two at most, each place's first two its
//! own, no part taken twice in a place; each within its form's ranges, its model whole, on its ground, within its triangles; its year as its form's; what is like
//! grass in its grass's green; the same seed the same kinds and models to the bit, two seeds apart; each form askable on its own.
use std::time::Instant;

use forms::flora::STRIDE;
use forms::flora::herbs::{End, FORMS, FULL_MOST, Form, Ground, Grounds, HOMES, Head, Herb, Home, MID_MOST, MOST, Turf, herbs};
use forms::place::{TreePlace, TreeWorld};

const SEEDS: u32 = 400;
const EARTH: TreeWorld = TreeWorld { gravity: 1.0, pressure: 1.0, mass: 29.0, oxygen: 0.21, co2: 420.0, star: 5778.0, sun: 1.0, harsh: 0.0 };
const TURF: Turf = Turf { tall: 0.4, green: [0.3, 0.42, 0.16], straw: [0.7, 0.6, 0.38] };

fn place(warmth: [f64; 4], rain: [f64; 4], drying: f64) -> TreePlace {
    TreePlace { warmth, rain, drying, wind: 4.0, open: 0.6 }
}
/// A place of each sort, after the Earth's.
fn of(home: Home) -> Ground {
    let place = match home {
        Home::Woods => place([17.0, 9.0, 1.0, 9.0], [0.8; 4], 0.6),
        Home::Meadow => place([17.0, 9.0, 0.0, 9.0], [0.7; 4], 0.6),
        Home::Dry => place([25.0, 16.0, 9.0, 17.0], [0.2, 0.5, 0.8, 0.5], 1.1),
        Home::Cold => place([10.0, -4.0, -20.0, -4.0], [0.4; 4], 0.3),
        Home::Desert => place([31.0, 21.0, 10.0, 20.0], [0.2, 0.1, 0.15, 0.05], 2.1),
        Home::Jungle | Home::Mangrove => place([27.0, 26.0, 25.0, 26.0], [2.4; 4], 1.4),
        Home::Wet | Home::Salt => place([18.0, 10.0, 2.0, 10.0], [1.2; 4], 0.6),
    };
    Ground { place, area: 1.0, turf: (home != Home::Mangrove).then_some(TURF) }
}
/// A world with some of them: which, a bit each; the first the widest.
fn grounds(which: u32) -> Grounds {
    core::array::from_fn(|i| (which >> i & 1 == 1).then(|| Ground { area: 1.0 / (i + 1) as f64, ..of(HOMES[i]) }))
}

/// A kind within its form's ranges, its model whole, on its ground, within its triangles.
fn holds(k: &Herb, what: &str) {
    let (f, what) = (&k.ranges, format!("{what}: {}", k.name()));
    let within = |v: f64, r: [f64; 2]| v >= r[0] - 0.51 && v <= r[1] + 0.51;
    assert!(k.high >= f.tall[0] - 1e-9 && k.high <= f.tall[1] + 1e-9, "{what}: {} m", k.high);
    assert!(within(f64::from(k.many), f.many) && within(f64::from(k.leaves), f.leaves) && within(f64::from(k.stems), f.stems), "{what}: {k:?}");
    let p = k.made();
    let (full, mid) = (p.full.len() / STRIDE / 3, p.mid.len() / STRIDE / 3);
    assert!(full <= FULL_MOST && mid <= MID_MOST && mid < full, "{what}: {full} and {mid} triangles");
    let (mut far, mut low) = (0f64, 0f64);
    for c in p.full.chunks_exact(STRIDE).chain(p.mid.chunks_exact(STRIDE)) {
        assert!(c.iter().all(|v| v.is_finite()), "{what}: a corner");
        let n = f64::from(c[3] * c[3] + c[4] * c[4] + c[5] * c[5]).sqrt();
        assert!((n - 1.0).abs() < 1e-3, "{what}: a way out {n} long");
        (far, low) = (far.max(f64::from(c[0]).hypot(f64::from(c[2]))), low.min(f64::from(c[1])));
    }
    assert!(low > -0.3 * k.high - 0.06, "{what}: {low} m under its ground");
    let reach = 0.7 * k.wide * k.high + 1.2 * k.leaf * k.high + 0.5 * k.high + k.head[0];
    assert!(far <= reach.max(0.75 * k.wide), "{what}: {far} m out for {reach}");
    assert!(k.tall > 0.35 * k.high && k.tall <= 1.5 * k.high + 0.12, "{what}: {} m of {}", k.tall, k.high);
    assert!((k.scale * k.tall - 1.0).abs() < 1e-9 && k.ball.radius > 0.3, "{what}: {:?}", k.ball);
    for phase in [0.0, 0.2, 0.45, 0.7, 0.95] {
        let l = k.look(phase);
        assert!((0.0..=1.0).contains(&l.leaves) && l.bloom[3] + l.fruit[3] <= 1.0 + 1e-9 && l.bloom[3] >= 0.0 && l.fruit[3] >= 0.0, "{what}: {l:?}");
        assert!(k.far(&l).iter().all(|v| (0.0..=1.6).contains(v)), "{what}: {:?} far off", k.far(&l));
        assert!(matches!(f.end, End::Falls(_)) || l.leaves == 1.0, "{what}: it keeps what it has");
    }
}

/// Over four hundred worlds of every mix of places.
#[test]
fn a_world_s_small_plants_hold() {
    let (mut kinds, mut seen) = (0, vec![0; FORMS.len()]);
    let (mut took, mut parts, mut bare) = (0.0, 0, 0);
    for seed in 0..SEEDS {
        let which = if seed % 4 == 0 { 511 } else { seed.wrapping_mul(2_654_435_761) >> 20 & 511 };
        let g = grounds(which);
        let start = Instant::now();
        let all = herbs(seed, &g, &EARTH);
        took += start.elapsed().as_secs_f64();
        assert!(all.len() <= MOST, "{seed}: {} kinds", all.len());
        // (Each place has something for its first two needs; no part of it taken twice, none it has not asked for.)
        for (i, h) in HOMES.iter().enumerate() {
            let taken: Vec<u8> = all.iter().flat_map(|k| &k.takes).filter(|t| t.0 == i).map(|t| t.1).collect();
            let asked: Vec<u8> = h.needs().iter().map(|n| n.0).collect();
            assert!(taken.iter().enumerate().all(|(n, p)| !taken[..n].contains(p) && asked.contains(p)), "{seed}: {h:?}: {taken:?}");
            if which >> i & 1 == 1 {
                assert!(asked.iter().take(2).all(|p| taken.contains(p)), "{seed}: {h:?} has {taken:?} alone");
                (parts, bare) = (parts + asked.len(), bare + asked.len() - taken.len());
            } else {
                assert!(taken.is_empty(), "{seed}: {h:?} is not there");
            }
        }
        for k in &all {
            seen[k.form as usize] += 1;
            holds(k, &format!("{seed}"));
        }
        assert_eq!(all, herbs(seed, &g, &EARTH), "{seed}: the same");
        kinds += all.len();
    }
    println!("{kinds} kinds, {:.2} ms each; {seen:?}; {bare} of {parts} parts with none", 1000.0 * took / kinds as f64);
    assert!(seen.iter().all(|n| *n > 0), "every form on some world: {seen:?}");
    assert!(herbs(3000, &Grounds::default(), &EARTH).is_empty());
    assert_ne!(herbs(1, &grounds(511), &EARTH), herbs(2, &grounds(511), &EARTH));
}

/// Each form by its name, five seeds: its triangles told.
#[test]
fn each_form_is_made_by_its_name() {
    for (i, (name, form)) in FORMS.iter().enumerate() {
        assert_eq!((*form as usize, form.name()), (i, *name));
        let home = HOMES.into_iter().find(|h| h.needs().iter().any(|n| n.1.contains(form))).unwrap_or_else(|| panic!("{name}: no place"));
        let (mut full, mut mid, mut wide) = ([usize::MAX, 0], [usize::MAX, 0], [f64::INFINITY, 0.0f64]);
        for seed in 0..5 {
            let k = Herb::of(*form, seed, &of(home), &EARTH);
            holds(&k, name);
            let p = k.made();
            (full, mid) = ([full[0].min(p.full.len() / 36), full[1].max(p.full.len() / 36)], [mid[0].min(p.mid.len() / 36), mid[1].max(p.mid.len() / 36)]);
            wide = [wide[0].min(k.tall), wide[1].max(k.tall)];
            if form.grassy() {
                assert!((k.cols[0][1] - (0.9 * TURF.green[1] + 0.1 * (TURF.green[0] + TURF.green[1] + TURF.green[2]) / 3.0)).abs() < 1e-9, "{name}: its grass's green");
            }
            assert_eq!(k.painted().0[8] >= 0.0, k.ranges.flowers.head != Head::None);
        }
        println!("{name}: {:.2} to {:.2} m, {full:?} triangles, {mid:?} at the middle", wide[0], wide[1]);
    }
    // (A meadow's flowers are open at some time of its year and not at another.)
    let k = Herb::of(Form::Daisy, 3, &of(Home::Meadow), &EARTH);
    let open: Vec<f64> = (0..20).map(|i| k.look(f64::from(i) / 20.0).bloom[3]).collect();
    assert!(open.iter().any(|o| *o > 0.8) && open.contains(&0.0), "{open:?}");
}
