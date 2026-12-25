//! What climbs and hangs (docs/plant-maker-plan/11-vines-and-lianas.md; `forms::climbers`): each form by its name within its ranges; none where it is dry,
//! open or cold but beards and shelves; no liana on a needled tree; a climbed tree within `LIMITS`, its climbers within its ball; what is laid kept off the twigs, which stay last; twiners at their angle, 92 of 100 the right way; the same seed the same to the bit.
#![allow(clippy::unwrap_used)]
use forms::age::{AGES, Age};
use forms::climbers::{Climber, Climbers, FORMS, Form, Host, climbers, twining};
use forms::mesh::tree::{LIMITS, Made, made_in};
use forms::place::{TreePlace, TreeWorld};
use forms::species::{Sort, Want, Whole, whole_of};

const EARTH: TreeWorld = TreeWorld { gravity: 1.0, pressure: 1.0, mass: 28.97, oxygen: 0.21, co2: 420.0, star: 5772.0, sun: 1.0, harsh: 0.0 };
const fn place(warmth: [f64; 4], rain: [f64; 4], open: f64) -> TreePlace {
    TreePlace { warmth, rain, drying: 1.0, wind: 3.0, open }
}
const RAINFOREST: TreePlace = place([27.0, 26.0, 25.0, 26.0], [2.4, 2.0, 1.4, 2.0], 0.2);
const MONSOON: TreePlace = place([28.0, 26.0, 21.0, 26.0], [3.0, 1.4, 0.2, 0.9], 0.3);
const MILD: TreePlace = place([18.0, 10.0, 3.0, 10.0], [1.1, 1.2, 1.4, 1.2], 0.3);
const COLD: TreePlace = place([14.0, 3.0, -9.0, 2.0], [1.3, 1.1, 1.0, 1.1], 0.3);
const DRY: TreePlace = place([27.0, 20.0, 12.0, 20.0], [0.2, 0.3, 0.6, 0.3], 0.3);
const OPEN: TreePlace = place([27.0, 25.0, 22.0, 25.0], [2.0, 1.0, 0.4, 1.0], 0.9);
/// The first of what climbs, by its material (`mesh::mat::ROPE`).
const ROPE: f32 = 63.9;

fn forms_at(seed: u32, p: &TreePlace, host: Host) -> Vec<Form> {
    climbers(seed, (p, &EARTH), host, 3).map_or_else(Vec::new, |c| c.all.iter().flatten().map(|c| c.form).collect())
}
fn climbed(sort: Sort, p: &TreePlace, seed: u32, c: Option<Climber>) -> Whole {
    let mut w = whole_of(seed, p, &EARTH, Want::a(sort));
    w.matter.climbers = c.map(|c| Climbers { all: [Some(c), None, None] });
    w
}
fn laid(m: &[f32]) -> usize {
    m.chunks_exact(36).filter(|t| t[9] > ROPE).count()
}

/// Each form asked for by its name, 60 seeds: its numbers within its ranges, on every tree; the same seed the same, another another.
#[test]
fn each_form_is_drawn_within_its_ranges() {
    let mut right = 0;
    for (k, form) in FORMS.into_iter().enumerate() {
        assert_eq!(form as usize, k);
        let r = form.ranges();
        for seed in 0..60 {
            let c = Climber::of(form, seed, &RAINFOREST, &EARTH);
            for (name, v, [lo, hi]) in [("girth", c.girth, r.girth), ("many", c.many, r.many), ("high", c.high, r.high), ("long", c.long, r.long), ("cover", c.cover, r.cover)] {
                assert!((lo..=hi).contains(&v), "{} {seed}: {name} {v}", form.name());
            }
            assert!(c.load == 1.0 && (r.leaves.is_empty() || r.leaves.contains(&c.leaf)) && (r.sections.is_empty() || r.sections.contains(&c.section)));
            assert_eq!(c, Climber::of(form, seed, &RAINFOREST, &EARTH));
            assert_ne!(c, Climber::of(form, seed + 1, &RAINFOREST, &EARTH));
            right += usize::from(c.hand > 0.0);
        }
    }
    let share = right as f64 / (60 * FORMS.len()) as f64;
    println!("{:.1} of 100 twine the right way", 100.0 * share);
    assert!((0.87..0.97).contains(&share), "{share}");
    let [thin, thick] = [0.01, 0.04].map(|s| twining(s).to_degrees());
    assert!((thin - 71.0).abs() < 1.0 && (thick - 53.0).abs() < 1.5 && twining(0.5) == twining(0.2), "{thin} {thick}");
}

/// What a place's trees carry: nothing where it is dry or open; beards and shelves alone where it is cold; lianas where it is always warm, on no needled
/// tree; moss on the swamp's and the clouds' trees; every load a share of its trees.
#[test]
fn a_place_has_its_own() {
    let mut seen = std::collections::BTreeMap::<&str, usize>::new();
    for seed in 0..200 {
        for host in [Host::Broad, Host::Giant, Host::Needles, Host::Mossy, Host::Swamp] {
            assert!(forms_at(seed, &DRY, host).is_empty() && forms_at(seed, &OPEN, host).is_empty(), "{seed}: dry or open");
            assert!(forms_at(seed, &COLD, host).iter().all(|f| matches!(f, Form::Beard | Form::Shelf)), "{seed}: cold");
            for p in [&RAINFOREST, &MONSOON, &MILD, &COLD] {
                for c in climbers(seed, (p, &EARTH), host, 3).iter().flat_map(|c| c.all.iter().flatten()) {
                    assert!(c.load > 0.0 && c.load <= 1.0);
                    assert!(host != Host::Needles || matches!(c.form, Form::Beard | Form::Shelf), "{seed}: {}", c.form.name());
                    assert!(p.mean() >= 18.0 || !matches!(c.form, Form::Liana | Form::Shingles | Form::Nest | Form::Cords), "{seed}: {}", c.form.name());
                    *seen.entry(c.form.name()).or_default() += 1;
                }
            }
        }
        for p in [&RAINFOREST, &MONSOON] {
            assert!(forms_at(seed, p, Host::Giant)[0] == Form::Liana && forms_at(seed, p, Host::Swamp) == [Form::Moss], "{seed}");
        }
    }
    println!("{seen:?}");
    assert_eq!(seen.len(), FORMS.len(), "every form somewhere: {seen:?}");
}

fn bounds(m: &Made) -> ([f32; 3], [f32; 3], [f32; 3], f32) {
    (m.tree.crown.map(|v| v as f32), m.tree.crown_size.map(|v| v as f32), m.tree.centre.map(|v| v as f32), m.tree.radius as f32)
}
/// Climbed trees of every age: within `LIMITS`, at each level; its climbers' own there from half-grown on (the shelves when old); its bounds near
/// those of the same tree bare, its climbers within its ball; its twigs last still; made again, the same to the bit.
#[test]
fn a_climbed_tree_holds() {
    let (mut most, mut moved, mut out) = ([0usize; 3], 0f32, [0f32; 3]);
    let mut over = Vec::new();
    for (k, form) in FORMS.into_iter().enumerate() {
        let (sort, p) = if form == Form::Beard { (Sort::Spire, &COLD) } else if matches!(form, Form::Ivy | Form::Twiner | Form::Shelf) { (Sort::Broad, &MILD) } else { (Sort::Broad, &MONSOON) };
        for seed in [11, 12, 13] {
            let (bare, with) = (climbed(sort, p, seed, None), climbed(sort, p, seed, Some(Climber::of(form, seed, p, &EARTH))));
            for age in if k % 3 == seed as usize % 3 { AGES.to_vec() } else { vec![Age::Grown, Age::Old] } {
                let (a, b) = (made_in(&bare, 0, age, 1.0), made_in(&with, 0, age, 1.0));
                let at = format!("{} {seed} {age:?}", form.name());
                let own = [&b.tree.full, &b.tree.mid, &b.tree.far].map(|m| laid(m));
                for (lvl, m) in [&b.tree.full, &b.tree.mid, &b.tree.far].into_iter().enumerate() {
                    let limit = LIMITS[age as usize][lvl];
                    let its = m.len() / 36 - b.tree.ends[lvl] / 3;
                    if its as f64 > limit || own[lvl] as f64 > 0.18 * limit + 1.0 {
                        over.push(format!("{at}, level {lvl}: {its} of {limit}, {} of its climbers'", own[lvl]));
                    }
                    most[lvl] = most[lvl].max(own[lvl]);
                    assert!(m.chunks_exact(12).all(|c| c.iter().all(|v| v.is_finite())), "{at}");
                }
                assert!(age != Age::Young || own == [0; 3], "{at}: a sapling climbed");
                assert!(!matches!(age, Age::Old) || own[0] > 0, "{at}: none laid");
                // (Its leaves have what its climbers leave them of its triangles: a few cards fewer, its box a little other.)
                let ((c, s, _, r), (c2, s2, mid, r2)) = (bounds(&a), bounds(&b));
                let off = (0..3).map(|i| (c[i] - c2[i]).abs().max((s[i] - s2[i]).abs())).fold((r - r2).abs(), f32::max) / r;
                moved = moved.max(off);
                assert!(off < 0.12, "{at}: its bounds moved by {off} of its ball");
                // (What is under the ground is not seen, nor in a ball: a rope's foot, as a root's.)
                let far = |t: &[f32]| (0..3).filter(|k| t[12 * k + 1] >= 0.0).map(|k| (0..3).map(|i| (t[12 * k + i] - mid[i]).powi(2)).sum::<f32>().sqrt()).fold(0f32, f32::max);
                for (lvl, m) in [&b.tree.full, &b.tree.mid, &b.tree.far].into_iter().enumerate() {
                    let furthest = m.chunks_exact(36).filter(|t| t[9] > ROPE).map(far).fold(0f32, f32::max) / r2;
                    out[lvl] = out[lvl].max(furthest);
                    assert!(furthest <= 1.0001, "{at}: its climbers out to {furthest} of its ball, level {lvl}");
                }
                let twig = |t: &[f32]| (t[9] + 0.5).floor() == 20.0;
                let first = b.tree.full.chunks_exact(36).position(twig);
                assert!(first.is_none_or(|f| b.tree.full.chunks_exact(36).skip(f).all(twig)), "{at}: its twigs last");
            }
            let again = made_in(&with, 0, Age::Old, 1.0);
            assert_eq!(again.tree.full, made_in(&with, 0, Age::Old, 1.0).tree.full);
        }
    }
    assert!(over.is_empty(), "{}", over.join("\n"));
    println!("{} triangles of its climbers at the most, {} at the middle level; its bounds moved by {moved:.3} of its ball at the most, its climbers out to {out:.4?} of it", most[0], most[1]);
}
