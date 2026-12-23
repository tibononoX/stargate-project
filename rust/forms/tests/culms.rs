//! The bamboos' maker (docs/plant-maker-plan/03, slice 3 of part 08), on 200 seeds over a monsoon forest, warm wet hills and a cloud forest: each age of
//! each is its maker's, nothing grown, within `LIMITS` and its form's aim; the longest internode at 0.35 to 0.5 of their count, the foot's short; what each
//! corner of a culm tells of its nodes is its profile's own, at both levels; never one culm alone, a grove's 1.5 m apart and more; each form within its
//! sizes; none of the tropical ones where frost lasts; the same seed, the same bamboo to the bit, two apart; what stops a walker.
#![allow(clippy::unwrap_used)]
use forms::age::{AGES, Age};
use forms::flora::culms::{BAMBOO_FORMS, BambooForm, COUNT, Culm, Culms, FORMS, Joints, SHORT, laid, whole};
use forms::mesh::tree::{LIMITS, made, made_in};
use forms::names::trees::names_of;
use forms::place::{TreePlace, TreeWorld};
use forms::species::{Build, Form, Sort, Want, Whole, whole_of};

fn world(gravity: f64) -> TreeWorld {
    TreeWorld { gravity, pressure: 1.0, mass: 28.97, oxygen: 0.21, co2: 420.0, star: 5772.0, sun: 1.0, harsh: 0.0 }
}
/// A monsoon forest, warm wet hills, a cloud forest.
const PLACES: [TreePlace; 3] = [
    TreePlace { warmth: [28.0, 26.0, 22.0, 26.0], rain: [3.0, 1.5, 0.6, 1.0], drying: 1.3, wind: 2.0, open: 0.4 },
    TreePlace { warmth: [26.0, 18.0, 7.0, 16.0], rain: [1.8, 1.2, 0.9, 1.3], drying: 1.0, wind: 2.5, open: 0.4 },
    TreePlace { warmth: [15.0, 13.0, 11.0, 13.0], rain: [2.2, 2.0, 1.6, 1.8], drying: 0.7, wind: 3.0, open: 0.4 },
];
fn genes(w: &Whole) -> Culms {
    let Build::Culms { culms } = w.build else { panic!("{}: no bamboo", w.seed) };
    culms
}
fn bamboo(s: u32, gravity: f64) -> (Whole, Culms) {
    let w = whole_of(6000 + 7 * s, &PLACES[(s % 3) as usize], &world(gravity), Want::a(Sort::Culms));
    let g = genes(&w);
    (w, g)
}
fn bamboos() -> impl Iterator<Item = (Whole, Culms)> {
    (0..200).map(|s| bamboo(s, 1.0))
}
fn triangles(corners: &[f32]) -> f64 {
    (corners.len() / 36) as f64
}
fn apart(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
/// Each form's triangles grown, full and middle, and each age's share of them (the plan's, part 03, "Its aims").
const AIM: [[f64; 2]; 5] = [[4000.0, 1500.0], [4000.0, 1500.0], [4000.0, 1400.0], [3500.0, 1200.0], [3200.0, 1200.0]];
const SHARE: [f64; 7] = [0.3, 0.6, 1.0, 1.25, 1.25, 0.42, 0.58];

#[test]
fn every_age_of_a_bamboo_is_its_maker_s_within_its_triangles() {
    let (mut took, mut longest) = (std::time::Duration::ZERO, std::time::Duration::ZERO);
    let mut told = [[(0.0, 0.0, 0.0, 0.0); 7]; 5];
    for (w, g) in bamboos() {
        assert!(w.form == Form::Clump && w.matter.kept && w.matter.frond.is_none(), "{}", w.seed);
        for age in AGES {
            let start = std::time::Instant::now();
            let m = made(&w, 0, age);
            let one = start.elapsed();
            (took, longest) = (took + one, longest.max(one));
            let at = format!("{} ({:?}) {age:?}", w.seed, g.form);
            assert!(m.tries == 0 && m.perch.is_none() && m.end.is_none(), "{at}: grown");
            // (Its culms, mat 59; its branches' bark; its leaves, none on a dead one.)
            for (mid, corners) in [(false, &m.tree.full), (true, &m.tree.mid)] {
                let (n, lvl) = (triangles(corners), usize::from(mid));
                let most = (AIM[g.form as usize][lvl] * SHARE[age as usize]).min(LIMITS[age as usize][lvl]);
                assert!(n > 0.0 && n <= most, "{at}: {n} triangles, over {most} ({})", if mid { "middle" } else { "full" });
                let of = |k: u32| corners.chunks_exact(12).filter(|c| c[9].round() as u32 == k).count();
                assert_eq!(of(59) + of(56) + of(55), corners.len() / 12, "{at}: another material");
                assert!(of(59) > 0 && (of(55) == 0) == age.dead() && (!mid || of(56) == 0), "{at}: {} of culms, {} of bark, {} of leaves", of(59), of(56), of(55));
                assert!(corners.iter().all(|v| v.is_finite()), "{at}: no number");
                if !age.dead() {
                    assert!(n >= 0.9 * most, "{at}: only {n} triangles of {most}");
                }
            }
            assert!(triangles(&m.tree.mid) < triangles(&m.tree.full), "{at}");
            let t = &mut told[g.form as usize][age as usize];
            *t = (t.0 + 1.0, t.1 + triangles(&m.tree.full), t.2 + triangles(&m.tree.mid), t.3 + m.tall);
            let p = m.packed();
            let fine = |v: &[f64]| v.iter().all(|x| x.is_finite());
            assert!(fine(&p.centre) && fine(&p.crown) && fine(&p.crown_size) && fine(&p.fit) && fine(&p.squash) && fine(&p.leaf) && fine(&p.barks), "{at}");
            assert!(p.radius > 0.0 && p.foot > 0.0 && p.feet == m.feet && p.barks[10] == 0.0, "{at}: radius {}, foot {}", p.radius, p.foot);
        }
        assert_eq!(made_in(&w, 0, Age::Grown, 2.0).tree.full, made(&w, 0, Age::Grown).tree.full, "{}: sagging", w.seed);
    }
    for ((name, _), ages) in BAMBOO_FORMS.iter().zip(told) {
        for (age, (n, full, mid, tall)) in AGES.iter().zip(ages) {
            println!("{name} {age:?}: {n} of them, {:.0} full, {:.0} middle, {:.1} m", full / n, mid / n, tall / n);
        }
    }
    println!("made in {:?} an age, {longest:?} at most", took / (200 * 7));
    assert!(took.as_secs_f64() / 1400.0 < 0.076, "{took:?}");
}

#[test]
fn a_culm_s_longest_internode_is_under_its_middle_and_its_foot_s_are_short() {
    let look = |j: &Joints, at: &str| {
        let long: Vec<f64> = j.nodes.windows(2).map(|w| w[1] - w[0]).collect();
        let most = long.iter().copied().fold(0.0, f64::max);
        let k = long.iter().position(|l| *l == most).unwrap() + 1;
        let share = k as f64 / long.len() as f64;
        assert!((0.35..=0.5).contains(&share), "{at}: the longest is number {k} of {}", long.len());
        let short = long.iter().take_while(|l| **l < SHORT * most).count();
        assert!((3..=8).contains(&short) && short == j.short as usize, "{at}: {short} short ones, told {}", j.short);
        assert!((COUNT[0]..=COUNT[1]).contains(&(long.len() as f64)), "{at}: {} internodes", long.len());
        assert!(long.iter().all(|l| *l > 0.0) && j.nodes[0] == 0.0 && *j.nodes.last().unwrap() == 1.0, "{at}");
        for (k, up) in j.nodes.iter().enumerate() {
            assert!((j.below(*up) - k as f64).abs() < 1e-9, "{at}: node {k} at {up} counts {}", j.below(*up));
        }
        assert!(j.less() % 2.0 == 0.0 && (j.less() - 0.5 * f64::from(j.many())).abs() <= 1.0, "{at}: {} taken off {}", j.less(), j.many());
    };
    for (w, g) in bamboos() {
        for age in AGES {
            for c in laid(&g, w.seed, 0, age).culms.iter().filter(|c| !c.shoot()) {
                look(&c.joints, &format!("{} ({:?}) {age:?}", w.seed, g.form));
            }
        }
    }
}

/// Every corner of its culms tells its own place's count: some culm of its has its middle a radius from it, so far up, and that count there.
#[test]
fn a_corner_tells_its_profile_s_own_internode_at_both_levels() {
    for (w, g) in bamboos() {
        let ages = if w.seed % 5 == 0 { &AGES[..] } else { &AGES[2..3] };
        for age in ages {
            let culms = laid(&g, w.seed, 0, *age).culms;
            let m = made(&w, 0, *age);
            for corners in [&m.tree.full, &m.tree.mid] {
                let mut seen = vec![0; culms.len()];
                for c in corners.chunks_exact(12).filter(|c| c[9].round() as u32 == 59) {
                    let v: Vec<f64> = c.iter().map(|x| f64::from(*x)).collect();
                    let (up, below) = (v[8], v[11]);
                    let on = |k: &Culm| {
                        let off = apart([v[0], v[1], v[2]], k.on(up).0);
                        let there = v[1] < 0.0 || off <= 1.01 * k.radius(up.min(k.stands)) + 1e-4;
                        there && (v[6] - k.wax).abs() < 1e-6 && (v[7] - k.dry).abs() < 1e-6 && (k.joints.below(up) - k.joints.less() - below).abs() < 2e-3
                    };
                    let k = culms.iter().position(on);
                    let Some(k) = k else { panic!("{} ({:?}) {age:?}: a corner at {:?} counts {below} at {up}, no culm's", w.seed, g.form, &v[..3]) };
                    seen[k] += 1;
                    assert!((0.0..=1.0).contains(&v[10]) && (0.0..=1.0).contains(&up) && below.abs() <= 40.0, "{}: {:?}", w.seed, &v[6..]);
                }
                assert!(seen.iter().all(|n| *n > 0), "{} {age:?}: a culm not drawn: {seen:?}", w.seed);
            }
        }
    }
}

#[test]
fn never_one_culm_alone_and_a_grove_s_are_apart() {
    for (w, g) in bamboos() {
        let mut young = f64::INFINITY;
        for age in AGES {
            let l = laid(&g, w.seed, 0, age);
            let at = format!("{} ({:?}) {age:?}", w.seed, g.form);
            let culms: Vec<&Culm> = l.culms.iter().filter(|c| !c.shoot()).collect();
            let feet: Vec<[f64; 3]> = culms.iter().map(|c| c.on(0.0).0).collect();
            assert!(culms.len() >= 3, "{at}: {} culms", culms.len());
            let nearest = |k: usize| (0..feet.len()).filter(|q| *q != k).map(|q| apart(feet[k], feet[q])).fold(f64::INFINITY, f64::min);
            assert_eq!(l.grove, g.form == BambooForm::Grove, "{at}");
            for (k, c) in culms.iter().enumerate() {
                let near = nearest(k);
                if l.grove {
                    assert!((1.499..2.6).contains(&near), "{at}: culms {near:.2} m apart");
                } else {
                    assert!(near > 2.0 * c.r && apart(feet[k], [0.0; 3]) <= l.foot, "{at}: culms of {:.3} m, {near:.3} m apart", c.r);
                }
            }
            let shoots = l.culms.len() - culms.len();
            assert!(if age.dead() { shoots == 0 } else { (1..=2).contains(&shoots) }, "{at}: {shoots} shoots");
            assert_eq!(culms.iter().any(|c| c.dry > 0.8), !matches!(age, Age::Young | Age::Half | Age::Grown), "{at}: dead culms");
            if age == Age::Grown {
                assert!((6..=8).contains(&culms.len()) && (1..=2).contains(&culms.iter().filter(|c| c.wax > 0.8).count()), "{at}: {} culms", culms.len());
                assert!(young < 0.6 * culms[0].long, "{at}: its young as tall");
            } else if age == Age::Young {
                young = culms[0].long;
            }
            // (What stops a walker: a clump's one post, a grove's one a culm.)
            let m = made(&w, 0, age);
            assert_eq!(m.foot, l.foot, "{at}");
            if l.grove {
                assert_eq!(m.feet.len(), culms.len(), "{at}");
                assert!(m.feet.iter().zip(&feet).all(|(f, p)| f[0] == p[0] && f[1] == p[2] && f[2] > 0.0 && f[2] < 0.1), "{at}: {:?}", m.feet);
            } else {
                assert_eq!(m.feet, vec![[0.0, 0.0, m.foot]], "{at}");
            }
        }
    }
}

#[test]
fn each_form_within_its_sizes() {
    let mut seen = [0; 5];
    for (w, g) in bamboos() {
        let f = &FORMS[g.form as usize];
        seen[g.form as usize] += 1;
        let m = made(&w, 0, Age::Grown);
        let at = format!("{} ({:?})", w.seed, g.form);
        let within = |v: f64, [lo, hi]: [f64; 2]| v >= lo - 1e-9 && v <= hi + 1e-9;
        assert!(within(g.tall, f.tall) && (m.tall / g.tall - 1.0).abs() < 0.1, "{at}: {:.2} m, told {:.2}", m.tall, g.tall);
        assert!(within(200.0 * g.r, f.girth) && within(g.line, f.line) && within(g.arch, f.arch) && within(g.foot, f.foot) && within(g.apart, f.apart), "{at}: {g:?}");
        assert!(w.genes.tall == g.tall && w.genes.foot == m.foot && w.genes.wide > 2.0 * w.genes.foot, "{at}: {:?}", w.genes);
        let reach = m.tree.full.chunks_exact(12).fold(0f64, |r, c| r.max(f64::from(c[0]).hypot(f64::from(c[2]))));
        assert!((w.genes.wide - 2.0 * reach).abs() < 1e-4, "{at}: {} wide, {reach} its reach", w.genes.wide);
        // (Its leaf long and narrow, whole; its nodes' numbers shares.)
        let l = &w.matter.leaf;
        assert!((0.04..=0.4).contains(&l.long) && (0.005..=0.08).contains(&(l.long * l.ratio)) && l.lobes == 0.0 && l.teeth == 0.0, "{at}: {l:?}");
        // (The last tells its paint is its own: `culms.wgsl`.)
        assert!(m.tree.barks[..11].iter().all(|b| (0.0..=1.0).contains(b)) && m.tree.barks[11] == -1.0, "{at}: {:?}", m.tree.barks);
        // (Its culms 15 % round their middle, its internodes' mean some decimetres.)
        let culms = laid(&g, w.seed, 0, Age::Grown).culms;
        for c in culms.iter().filter(|c| !c.shoot()) {
            let mean = c.long / f64::from(c.joints.many());
            assert!((0.05..0.6).contains(&mean), "{at}: internodes of {mean:.2} m");
        }
        let (_, heavy) = bamboo((w.seed - 6000) / 7, 2.5);
        assert!(heavy.form == g.form && heavy.tall <= g.tall + 1e-9, "{at}: {} by 2.5 g, {} by 1", heavy.tall, g.tall);
        assert!(names_of(&[&w], w.seed)[0].plain.ends_with("bamboo"), "{at}");
    }
    println!("{seen:?} of each form");
    assert!(seen.iter().all(|n| *n > 5), "{seen:?}");
}

#[test]
fn each_form_asked_is_that_form() {
    for (k, (name, form)) in BAMBOO_FORMS.into_iter().enumerate() {
        assert_eq!(form as usize, k, "{name}: out of `FORMS`' order");
        for s in 0..12u32 {
            let place = &PLACES[(s % 3) as usize];
            let w = whole(6000 + 7 * s, place, &world(1.0), Want::a(Sort::Culms), Some(form));
            assert_eq!(genes(&w).form, form, "{name} of {}", w.seed);
            let drawn = whole_of(w.seed, place, &world(1.0), Want::a(Sort::Culms));
            assert!(genes(&drawn).form != form || w == drawn, "{name} of {}: asked, not as its seed draws it", w.seed);
            for age in AGES {
                assert!(!made(&w, 0, age).tree.full.is_empty(), "{name} of {} {age:?}", w.seed);
            }
        }
    }
}

#[test]
fn no_tropical_bamboo_where_frost_lasts() {
    let mut forms = [0; 5];
    for s in 0..600u32 {
        // (Winters from 0 °C down to -20.)
        let cold = -0.1 * f64::from(s % 200);
        let p = TreePlace { warmth: [cold + 24.0, cold + 12.0, cold, cold + 12.0], rain: [1.5; 4], drying: 0.8, wind: 3.0, open: 0.5 };
        let g = Culms::of(9000 + s, &p, &world(1.0), 1.0, None);
        assert!(matches!(g.form, BambooForm::Grove | BambooForm::Mountain), "{:?} at {cold} °C", g.form);
        assert!(g.form != BambooForm::Grove || cold >= FORMS[BambooForm::Grove as usize].cold, "a grove at {cold} °C");
        forms[g.form as usize] += 1;
    }
    assert!(forms[3] > 50 && forms[4] > 50, "{forms:?}");
}

#[test]
fn the_same_seed_the_same_bamboo_two_seeds_apart() {
    let (a, _) = bamboo(7, 1.0);
    let (b, _) = bamboo(7, 1.0);
    let (c, _) = bamboo(10, 1.0);
    assert_eq!(a, b);
    let back: Whole = serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
    assert_eq!(a, back, "told and read back");
    assert!(serde_json::to_string(&a).unwrap().contains("\"as\":\"culms\""));
    for age in AGES {
        let (x, y) = (made(&a, 0, age), made(&b, 0, age));
        assert!(x.tree.full == y.tree.full && x.tree.mid == y.tree.mid, "{age:?}");
        assert!(made(&c, 0, age).tree.full != x.tree.full, "{age:?}: two seeds alike");
        assert!(made(&a, 1, age).tree.full != x.tree.full, "{age:?}: two of a kind alike");
    }
}

#[test]
fn every_other_tree_stands_on_its_one_trunk() {
    for sort in [Sort::Broad, Sort::Spire, Sort::Larch, Sort::Pine, Sort::Cypress, Sort::Palm, Sort::Fern, Sort::Forked, Sort::Ribbed] {
        for (k, p) in PLACES.iter().enumerate() {
            let m = made(&whole_of(500 + k as u32, p, &world(1.0), Want::a(sort)), 0, Age::Grown);
            assert!(m.feet.is_empty() && m.packed().feet.is_empty() && m.foot > 0.0, "{sort:?}: {:?}", m.feet);
        }
    }
}
