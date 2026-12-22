//! A world's low cacti, where they grow and how its block tells them (the plant maker's slice 2, docs/plant-maker-plan/04-cacti.md).

use rules::environment::{Environment, seeded_planet};
use rules::system::{StarSystem, star_system};
use world::map::{GlobeMap, gate_orbit_as_today, globe_plan};
use world::numbers::covers::covers_of;
use world::numbers::trees::{roles_by, trees_by};
use world::numbers::{Whose, own_forms};

struct Made {
    seed: u32,
    env: Environment,
    system: StarSystem,
    map: GlobeMap,
}
impl Made {
    fn new(seed: u32, size: usize) -> Made {
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, size, &gate_orbit_as_today(&env, seed), None).0;
        Made { seed, env, system, map }
    }
    fn whose(&self) -> Whose<'_> {
        Whose { seed: self.seed, env: &self.env, system: &self.system, body: &self.system.planet, saved: &world::numbers::UNSAVED }
    }
}

/// A world's low cacti (the plant maker's slice 2, docs/plant-maker-plan/04-cacti.md): none without the cacti's form or a desert; four at most, no
/// two of a form, their things' kinds under 64; the same seed the same; its block's rows read back as they were made (`numbers::cacti::low`), the
/// big ones' shares of a desert's grey shrubs and the globes' of its tussocks within the whole.
#[test]
fn a_world_s_low_cacti_are_its_deserts_and_its_block_tells_them() {
    use forms::flora::cacti::{FROST, MOST};
    use world::numbers::cacti::{big, low, low_of};
    use world::numbers::sown::size_of;
    use world::numbers::kinds::Kind;
    use world::numbers::trees::LOW_AT;
    let (mut with, mut without) = (0, 0);
    for seed in 1..=16 {
        let made = Made::new(seed, 24);
        let forms = own_forms::forms_of(seed);
        let roles = roles_by(&made.map, forms, &covers_of(&made.map));
        let Some(t) = trees_by(&roles, (&made.map, forms), seed, &made.env, &made.system, &made.system.planet) else { continue };
        let desert = roles.iter().find(|(k, _)| *k == Kind::ColumnCactus).map(|(_, r)| &r.place);
        let block = world::numbers::with(&made.whose(), &made.map, Some(&t), None);
        assert_eq!(block.lowMany_, t.low.len() as f32, "{seed}");
        if forms & own_forms::CACTUS == 0 || desert.is_none() {
            assert!(t.low.is_empty(), "{seed}: low cacti without the form or a desert");
            without += 1;
            continue;
        }
        with += usize::from(!t.low.is_empty());
        assert!(t.low.len() <= MOST && LOW_AT + MOST <= 64, "{seed}: {} kinds", t.low.len());
        assert!(t.low.iter().enumerate().all(|(i, k)| t.low[..i].iter().all(|o| o.form != k.form)), "{seed}: two of a form");
        assert!(low_of(seed, forms, desert, &t.world) == t.low, "{seed}: the same seed, the same cacti");
        let mut shares = [0.0; 2];
        for (i, k) in t.low.iter().enumerate() {
            let l = low(&block, LOW_AT + i).expect("its row");
            let near = |a: f64, b: f64| (a - b).abs() <= 1e-6 * b.abs().max(1.0);
            assert_eq!(l.form, k.form, "{seed}");
            assert!(near(l.sized[0], k.sized[0]) && near(l.sized[1], k.sized[1]) && near(l.winter, k.cold + FROST) && near(l.lean, k.lean), "{seed}: {l:?}");
            assert_eq!(l.room.is_some(), big(k.form), "{seed}: {l:?}");
            assert!(l.room.is_none_or(|r| near(r, k.room)) && l.share > 0.0, "{seed}: {l:?}");
            assert!(near(size_of(&block, LOW_AT + i, 0), l.sized[0]) && near(size_of(&block, LOW_AT + i, 127), l.sized[0] + l.sized[1]), "{seed}: its sizes as the processor reads them");
            shares[usize::from(big(k.form))] += l.share;
        }
        assert!(shares.iter().all(|s| *s <= 1.0 + 1e-6), "{seed}: {shares:?}");
        assert!(low(&block, LOW_AT + t.low.len()).is_none() && low(&block, LOW_AT - 1).is_none(), "{seed}");
    }
    println!("{with} worlds with low cacti, {without} without the form or a desert");
    assert!(with >= 2 && without >= 2, "{with} with, {without} without");
}
