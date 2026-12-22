//! The column cacti's maker (docs/plant-maker-plan/04, slice 2 of part 08), on 200 seeds over a hot desert, a cold highland and a thorn scrub: each age
//! of each is its maker's, nothing grown, within `LIMITS` and its form's aim; its ribs rise one at a time with its girth, never jump; a saguaro's arms
//! only past 2.4 m, arms and stems with fewer ribs than their trunk; each form within its sizes; the same seed, the same column to the bit, two apart.
#![allow(clippy::unwrap_used)]
use std::f64::consts::TAU;

use forms::age::{AGES, Age};
use forms::flora::ribbed::{FORMS, whole, Laid, COLUMN_FORMS, ColumnForm, Ribbed, laid};
use forms::mesh::tree::{LIMITS, made, made_in};
use forms::place::{TreePlace, TreeWorld};
use forms::species::{Build, Form, Sort, Want, Whole, whole_of};

fn world(gravity: f64) -> TreeWorld {
    TreeWorld { gravity, pressure: 1.0, mass: 28.97, oxygen: 0.21, co2: 420.0, star: 5772.0, sun: 1.0, harsh: 0.0 }
}
/// A hot desert, a cold highland, a thorn scrub.
const PLACES: [TreePlace; 3] = [
    TreePlace { warmth: [32.0, 22.0, 12.0, 22.0], rain: [0.15, 0.3, 0.2, 0.1], drying: 2.0, wind: 4.0, open: 0.95 },
    TreePlace { warmth: [14.0, 8.0, 0.0, 8.0], rain: [0.3, 0.2, 0.1, 0.2], drying: 1.0, wind: 5.0, open: 0.95 },
    TreePlace { warmth: [30.0, 26.0, 20.0, 26.0], rain: [1.2, 0.4, 0.1, 0.5], drying: 1.6, wind: 3.0, open: 0.8 },
];
fn column(s: u32, gravity: f64) -> (Whole, Ribbed) {
    let w = whole_of(3000 + 7 * s, &PLACES[(s % 3) as usize], &world(gravity), Want::a(Sort::Ribbed));
    let Build::Ribbed { ribbed } = w.build else { panic!("{}: not ribbed", w.seed) };
    (w, ribbed)
}
fn columns() -> Vec<(Whole, Ribbed)> {
    (0..200).map(|s| column(s, 1.0)).collect()
}
fn triangles(corners: &[f32]) -> f64 {
    (corners.len() / 36) as f64
}
/// Each form's triangles grown, full and middle, and each age's share of them (the plan's, part 04, "Its aims").
const AIM: [[f64; 2]; 5] = [[4600.0, 500.0], [5000.0, 500.0], [4400.0, 500.0], [2600.0, 350.0], [3200.0, 300.0]];
const SHARE: [f64; 7] = [0.3, 0.6, 1.0, 1.25, 1.25, 0.42, 0.58];

#[test]
fn every_age_of_a_column_is_its_maker_s_within_its_triangles() {
    for (w, g) in columns() {
        assert!(w.form == Form::Column && w.matter.kept && w.matter.frond.is_none(), "{}", w.seed);
        for age in AGES {
            let m = made(&w, 0, age);
            let at = format!("{} ({:?}) {age:?}", w.seed, g.form);
            assert!(m.tries == 0 && m.perch.is_none() && m.end.is_none(), "{at}: grown");
            // (Its skin alive, mat 35; dead, its ribs' wood.)
            let own = if age.dead() { 56 } else { 35 };
            assert!(m.tree.full.chunks_exact(12).chain(m.tree.mid.chunks_exact(12)).all(|c| c[9].round() as u32 == own), "{at}: another material");
            for (mid, corners) in [(false, &m.tree.full), (true, &m.tree.mid)] {
                let (n, lvl) = (triangles(corners), usize::from(mid));
                let most = (AIM[g.form as usize][lvl] * SHARE[age as usize]).min(LIMITS[age as usize][lvl]);
                assert!(n > 0.0 && n <= most, "{at}: {n} triangles {}, over {most}", if mid { "at its middle level" } else { "in full" });
            }
            assert!(triangles(&m.tree.mid) < triangles(&m.tree.full), "{at}: {} at its middle level, {} in full", triangles(&m.tree.mid), triangles(&m.tree.full));
            assert_eq!(made_in(&w, 0, age, 2.0).tree.full, m.tree.full, "{at}: sagging");
            let p = m.packed();
            assert_eq!(p.full.index.len() as f64, 3.0 * triangles(&m.tree.full), "{at}");
            let fine = |v: &[f64]| v.iter().all(|x| x.is_finite());
            assert!(fine(&p.centre) && fine(&p.crown) && fine(&p.crown_size) && fine(&p.fit) && fine(&p.squash), "{at}: {:?} {:?}", p.crown, p.squash);
            assert!(p.radius > 0.0 && p.foot > 0.0 && (p.top - m.tall).abs() < 1e-3, "{at}: radius {}, foot {}, top {} of {}", p.radius, p.foot, p.top, m.tall);
        }
    }
}

/// Each stem's rings, foot to tip, as its full level has them.
fn every_ring(l: &Laid) -> impl Iterator<Item = &forms::flora::ribbed::Ring> {
    l.stems.iter().flat_map(|s| s.rings.iter())
}
#[test]
fn a_column_s_ribs_rise_one_at_a_time_with_its_girth() {
    for (_, f) in COLUMN_FORMS {
        let ribs = FORMS[f as usize].ribs;
        let mut last = ribs.of(0.05);
        for k in 1..4000 {
            let now = ribs.of(0.05 + 0.001 * f64::from(k));
            assert!(now == last || now == last + 1, "{f:?}: {last} then {now}");
            last = now;
        }
    }
    for (w, g) in columns() {
        let mut foot = (0.0, 0);
        for age in [Age::Young, Age::Half, Age::Grown, Age::Old, Age::Ancient] {
            let l = laid(&g, w.seed, 0, age);
            for s in &l.stems {
                for pair in s.rings.windows(2) {
                    assert!(pair[0].ribs.abs_diff(pair[1].ribs) <= 1, "{} {age:?}: {} ribs then {}", w.seed, pair[0].ribs, pair[1].ribs);
                }
            }
            // (Where the trunk does not narrow, as many as its girth bears, give or take the one a ring may lag.)
            let trunk = &l.stems[0].rings;
            for r in trunk.iter().take(trunk.len() / 2) {
                assert!(r.ribs.abs_diff(FORMS[g.form as usize].ribs.of(TAU * r.r)) <= 1, "{} {age:?}: {} ribs at {:.3} m", w.seed, r.ribs, r.r);
            }
            // (Older, wider at its foot: never fewer ribs there.)
            let at = (trunk[1].r, trunk[1].ribs);
            assert!(at.0 > foot.0 && at.1 >= foot.1, "{} {age:?}: {at:?} after {foot:?}", w.seed);
            foot = at;
        }
    }
}

#[test]
fn arms_only_past_2_4_m_and_fewer_ribs_than_their_trunk() {
    let mut armed = 0;
    for (w, g) in columns() {
        for age in AGES {
            let l = laid(&g, w.seed, 0, age);
            if age == Age::Young {
                assert_eq!(l.stems.len(), 1, "{} {:?}: a post", w.seed, g.form);
            }
            for s in &l.stems {
                let Some((k, high)) = s.from else { continue };
                if g.form == ColumnForm::Saguaro {
                    assert!(high >= 2.4 && !matches!(age, Age::Young | Age::Half), "{} {age:?}: an arm at {high:.2} m", w.seed);
                    armed += 1;
                }
                let trunk = l.stems[k].rings.iter().min_by(|a, b| (a.at[1] - high).abs().total_cmp(&(b.at[1] - high).abs())).unwrap();
                let most = s.rings.iter().map(|r| r.ribs).max().unwrap();
                assert!(most < trunk.ribs, "{} {:?} {age:?}: a stem of {most} ribs on a trunk of {}", w.seed, g.form, trunk.ribs);
            }
            let _ = every_ring(&l).count();
        }
    }
    assert!(armed > 50, "{armed} arms");
}

#[test]
fn each_form_within_its_sizes() {
    let mut seen = [0; 5];
    for (w, g) in columns() {
        let f = &FORMS[g.form as usize];
        seen[g.form as usize] += 1;
        let m = made(&w, 0, Age::Grown);
        let at = format!("{} ({:?})", w.seed, g.form);
        assert!(m.tall >= 0.97 * f.tall[0] && m.tall <= f.tall[1] + 0.01, "{at}: {:.2} m", m.tall);
        assert!(g.trunk >= f.trunk[0] && g.trunk <= f.trunk[1] && g.stems <= f.stems[1], "{at}: {g:?}");
        assert!((0.04..=0.25).contains(&g.deep) && (0.0..=0.8).contains(&g.wool), "{at}: {g:?}");
        // (What the world reads of it: its whole width and its foot, as it is drawn.)
        assert!((w.genes.foot - m.foot).abs() < 1e-9 && w.genes.foot > 0.05 && w.genes.wide > 2.0 * w.genes.foot, "{at}: {:?}", w.genes);
        assert!(g.form != ColumnForm::OrganPipe || w.genes.wide <= 3.6, "{at}: a clump {:.2} m wide", w.genes.wide);
        // (A heavier world's are no taller.)
        let (_, heavy) = column(w.seed.wrapping_sub(3000) / 7, 2.5);
        assert!(heavy.tall <= g.tall + 1e-9, "{at}: {} by 2.5 g, {} by 1", heavy.tall, g.tall);
    }
    assert!(seen.iter().all(|n| *n > 5), "{seen:?}");
}

/// What a viewer asks: each form by its name, whatever the seed would draw, its other genes the seed's.
#[test]
fn each_form_asked_is_that_form() {
    for (k, (name, form)) in COLUMN_FORMS.into_iter().enumerate() {
        assert_eq!(form as usize, k, "{name}: out of `FORMS`' order");
        for s in 0..12u32 {
            let place = &PLACES[(s % 3) as usize];
            let w = whole(3000 + 7 * s, place, &world(1.0), Want::a(Sort::Ribbed), Some(form));
            let Build::Ribbed { ribbed } = w.build else { panic!("{name}: not ribbed") };
            assert_eq!(ribbed.form, form, "{name} of {}", w.seed);
            let drawn = whole_of(w.seed, place, &world(1.0), Want::a(Sort::Ribbed));
            let Build::Ribbed { ribbed: own } = drawn.build else { panic!() };
            assert!(own.form != form || w == drawn, "{name} of {}: asked, not as its seed draws it", w.seed);
            for age in AGES {
                assert!(!made(&w, 0, age).tree.full.is_empty(), "{name} of {} {age:?}", w.seed);
            }
        }
    }
}

#[test]
fn the_same_seed_the_same_column_two_seeds_apart() {
    let (a, _) = column(7, 1.0);
    let (b, _) = column(7, 1.0);
    let (c, _) = column(10, 1.0);
    assert_eq!(a, b);
    for age in AGES {
        let (x, y) = (made(&a, 0, age), made(&b, 0, age));
        assert!(x.tree.full == y.tree.full && x.tree.mid == y.tree.mid, "{age:?}");
        assert!(made(&c, 0, age).tree.full != x.tree.full, "{age:?}: two seeds alike");
        assert!(made(&a, 1, age).tree.full != x.tree.full, "{age:?}: two of a kind alike");
    }
}
