//! What is left on a world's ground (docs/plant-maker-plan/19-what-is-left.md): a kind of each its ground calls for and none it does not; each four
//! plants apart, within its triangles, its faces out, its foot in the ground, as big as its place leaves room for; no stump sawn level; a termites'
//! mound built as its rain lets it, a blade's faces east and west; the same seed the same to the bit.
use forms::flora::STRIDE;
use forms::flora::remains::{EACH, FORMS, Form, Ground, MOST, NESTS, Nest, Remains, Wood, earth_of, remains};
use forms::place::{TreePlace, TreeWorld};

fn earth(gravity: f64) -> TreeWorld {
    TreeWorld { gravity, pressure: 1.0, mass: 29.0, oxygen: 0.21, co2: 420.0, star: 5778.0, sun: 1.0, harsh: 0.0 }
}
/// A savanna's year, its rain so many times this one's.
fn savanna(wet: f64) -> TreePlace {
    TreePlace { warmth: [28.0, 26.0, 21.0, 26.0], rain: [1.0, 0.6, 0.1, 0.4].map(|r| r * wet), drying: 1.6, wind: 3.0, open: 0.8 }
}
fn ground() -> Ground {
    Ground { savanna: Some(savanna(1.0)), wood: Some(Wood { thick: 0.31, bark: [0.34, 0.29, 0.24], under: [0.58, 0.46, 0.33] }), earth: earth_of(25.0, true), green: [0.3, 0.4, 0.16] }
}
type P = [f64; 3];
fn at(c: &[f32], from: usize) -> P {
    core::array::from_fn(|i| f64::from(c[from + i]))
}
fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn less(a: P, b: P) -> P {
    core::array::from_fn(|i| a[i] - b[i])
}
/// Every form, and each way termites build, at so many seeds.
fn each(seeds: u32, world: &TreeWorld, check: impl Fn(&Remains, &str)) {
    for seed in 1..=seeds {
        for (name, form) in FORMS.into_iter().filter(|f| !f.1.nest()) {
            check(&Remains::of(form, None, seed, &ground(), world), &format!("{name} {seed}"));
        }
        for (name, nest) in NESTS {
            let form = if nest.small() { Form::SmallNest } else { Form::Nest };
            check(&Remains::of(form, Some(nest), seed, &ground(), world), &format!("{name} {seed}"));
        }
    }
}

#[test]
fn each_holds_together() {
    let mut most = [0usize; 2];
    let seen = std::cell::RefCell::new(&mut most);
    each(40, &earth(1.0), |k, what| {
        let all = k.plants();
        assert_eq!(all.len(), EACH, "{what}");
        for (nth, p) in all.iter().enumerate() {
            for (level, mesh) in [&p.full, &p.mid].into_iter().enumerate() {
                let many = mesh.len() / STRIDE / 3;
                assert!(many > 20 && many <= MOST[level], "{what}, its {nth}: {many} triangles at level {level}");
                let mut seen = seen.borrow_mut();
                seen[level] = seen[level].max(many);
                assert!(mesh.iter().all(|v| v.is_finite()), "{what}, its {nth}");
                // (Each face to the side its corners are lit from: what is drawn from its back is not seen.)
                let mut away = 0;
                for t in mesh.chunks_exact(3 * STRIDE) {
                    let (a, b, c) = (at(t, 0), at(&t[STRIDE..], 0), at(&t[2 * STRIDE..], 0));
                    let way = cross(less(b, a), less(c, a));
                    let lit: P = core::array::from_fn(|i| (0..3).map(|k| f64::from(t[k * STRIDE + 3 + i])).sum());
                    away += usize::from(dot(way, lit) < 0.0);
                    for k in 0..3 {
                        let n = at(&t[k * STRIDE..], 3);
                        assert!((dot(n, n) - 1.0).abs() < 1e-3, "{what}, its {nth}: a way {n:?} long");
                    }
                }
                assert!(away * 25 <= many, "{what}, its {nth}, level {level}: {away} faces of {many} lit from behind");
                let low = mesh.chunks_exact(STRIDE).map(|c| c[1]).fold(f32::INFINITY, f32::min);
                // (Driftwood lies half sunk in the sand, its butt's swell deeper than its trunk, a short butt the stoutest: no deeper than that.)
                assert!(if k.form == Form::Drift { (-1.2 * k.thick as f32..0.05).contains(&low) } else { low < -0.02 }, "{what}, its {nth}: its foot {low} m");
            }
            assert!((0..nth).all(|o| all[o].full != p.full), "{what}: two alike");
        }
        // (The least, a capped mound: some 30 cm high.)
        assert!(k.ball.radius > 0.1 && k.ball.radius < 8.0 && k.scale > 0.0, "{what}: {:?}", k.ball);
        assert!(k.bark.iter().chain(&k.wood).chain(&k.earth).chain(&k.green).chain(&k.mean).all(|c| (0.0..=1.0).contains(c)), "{what}: its colours");
        assert_eq!(k.foot().is_some(), matches!(k.form, Form::Stump | Form::Nest), "{what}: what stops a walker");
    });
    println!("at most {} triangles whole, {} at the middle level", most[0], most[1]);
}

/// Nobody saws trees on these worlds: a stump's rim is torn or rotted, never level.
#[test]
fn no_stump_is_sawn() {
    for seed in 1..=60 {
        let k = Remains::of(Form::Stump, None, seed, &ground(), &earth(1.0));
        for (nth, p) in k.plants().iter().enumerate() {
            let top = |from: f64| p.full.chunks_exact(STRIDE).map(|c| at(c, 0)).filter(|c| (c[0].atan2(c[2]) - from).cos() > 0.8).map(|c| c[1]).fold(0.0, f64::max);
            let tops: Vec<f64> = (0..6).map(|i| top(f64::from(i) * std::f64::consts::TAU / 6.0)).collect();
            let (low, high) = (tops.iter().copied().fold(9.0, f64::min), tops.iter().copied().fold(0.0, f64::max));
            assert!(high - low > 0.06 * high, "{seed}, its {nth}: a rim from {low:.2} to {high:.2} m, as level as a saw's");
            assert!(high < 2.6 && high > 0.15, "{seed}, its {nth}: {high} m high");
        }
    }
}

/// A world has what its ground calls for: no tree, no wood; no savanna, no termites; each its own place in the list. No small builder in
/// the place of a big one, nor a big one in a small one's; every one on some world, open shafts more where it is dry, a blade and mushrooms where it is wet.
#[test]
fn a_world_has_what_its_ground_calls_for() {
    let (w, all) = (earth(1.0), ground());
    let forms = |g: &Ground| remains(7, g, &w).iter().map(|k| k.form).collect::<Vec<_>>();
    assert_eq!(forms(&all), [Form::Stump, Form::Drift, Form::Uprooted, Form::Nest, Form::SmallNest]);
    assert_eq!(forms(&Ground { savanna: None, ..all }), [Form::Stump, Form::Drift, Form::Uprooted]);
    assert_eq!(forms(&Ground { wood: None, ..all }), [Form::Nest, Form::SmallNest]);
    assert!(forms(&Ground { savanna: None, wood: None, ..all }).is_empty());
    let builds = |wet: f64| {
        let mut n = [0usize; 7];
        for seed in 1..=300 {
            let g = Ground { savanna: Some(savanna(wet)), ..ground() };
            for k in remains(seed, &g, &w).into_iter().filter(|k| k.form.nest()) {
                let nest = k.nest.expect("termites");
                assert_eq!(nest.small(), k.form == Form::SmallNest, "{seed}");
                n[nest as usize] += 1;
            }
        }
        n
    };
    let (dry, wet) = (builds(0.6), builds(2.4));
    println!("of 300 worlds, spire, cathedral, columns, blade, shafts, dome, mushrooms: dry {dry:?}, wet {wet:?}");
    assert!(NESTS.iter().all(|(_, n)| dry[*n as usize] + wet[*n as usize] > 30) && dry[Nest::Capped as usize] < wet[Nest::Capped as usize], "{dry:?} {wet:?}");
    assert!(dry[Nest::Shafts as usize] > wet[Nest::Shafts as usize] && dry[Nest::Blade as usize] < wet[Nest::Blade as usize], "{dry:?} {wet:?}");
}

/// A blade shows its edge to the noon sun: long north and south (z), thin east and west (x). A mound stands lower where it weighs more.
#[test]
fn mounds_stand_as_they_are_built() {
    for seed in 1..=30 {
        let of = |nest, g: f64| Remains::of(Form::Nest, Some(nest), seed, &ground(), &earth(g));
        for p in of(Nest::Blade, 1.0).plants() {
            let reach = |i: usize| p.full.chunks_exact(STRIDE).filter(|c| c[1] > 0.5).map(|c| c[i].abs()).fold(0.0, f32::max);
            assert!(reach(2) > 1.6 * reach(0), "{seed}: {} m long, {} thick", reach(2), reach(0));
        }
        for (name, nest) in NESTS {
            assert!(of(nest, 2.0).high < of(nest, 1.0).high && of(nest, 1.0).high < of(nest, 0.5).high, "{name} {seed}");
        }
    }
}

#[test]
fn the_same_seed_the_same_to_the_bit() {
    for seed in [3, 77, 3000] {
        let (a, b) = (remains(seed, &ground(), &earth(1.0)), remains(seed, &ground(), &earth(1.0)));
        assert_eq!(a, b);
        for (x, y) in a.iter().zip(&b) {
            assert!(x.plants().iter().zip(&y.plants()).all(|(p, q)| p.full == q.full && p.mid == q.mid), "{seed}: {}", x.name());
        }
        let other = remains(seed + 1, &ground(), &earth(1.0));
        assert!(a.iter().zip(&other).all(|(x, y)| x.plants()[0].full != y.plants()[0].full), "{seed}: twins on two worlds");
    }
}
