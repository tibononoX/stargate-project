//! A lake with no way out has its rivers run down to it, and none leaves over its rim; no river's bed is under the next one's down (docs/rust-plan/24, RW2).
#![allow(clippy::unwrap_used)]

use base::jobs::Pool;
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::{MapPlan, gate_orbit_as_today, globe_plan};

fn plan(seed: u32, pool: &Pool) -> MapPlan {
    let env = seeded_planet(seed);
    let s = star_system(&env, seed);
    globe_plan(&env, seed, &s.planet, s.star.age, 96, &gate_orbit_as_today(&env, seed), Some(pool)).1
}

#[test]
fn a_closed_lake_s_rivers_run_down_to_it() {
    let pool = Pool::for_this_computer();
    let (mut lakes, mut dry, mut raised) = (0, 0, 0);
    for seed in [3000, 66, 41, 86, 114, 161] {
        let p = plan(seed, &pool);
        let (w, v) = (&p.water, &p.valleys);
        // (The flood's order still has each place after the one its water goes to.)
        let mut at = vec![0; w.order.len()];
        w.order.iter().enumerate().for_each(|(k, c)| at[*c as usize] = k);
        assert!((0..at.len()).all(|c| w.next(c).is_none_or(|d| at[d] < at[c])), "world {seed}: a place before the one its water goes to");
        let level = |d: usize, l: &world::map::water::Lake| if w.stands(d) { l.level } else { f64::from(v.bed[d]) };
        for (id, l) in w.lakes.iter().enumerate().filter(|(_, l)| l.closed && !l.frozen) {
            lakes += 1;
            for c in l.cells.iter().map(|c| *c as usize) {
                let Some(d) = w.next(c) else {
                    assert!(w.channels[4 * c + 1] > 0.0, "world {seed}, lake {id}: a river ends on dry land, at {c}");
                    continue;
                };
                assert_eq!(w.lake[d], id as i32, "world {seed}, lake {id}: a river over its rim, from {c}");
                let (from, to) = (f64::from(v.bed[c]), level(d, l));
                assert!(from >= to - 0.01, "world {seed}, lake {id}: up from {from:.1} m to {to:.1}, at {c}");
                (dry, raised) = (dry + 1, raised + usize::from(p.raised[c] > 0.0));
            }
        }
    }
    println!("{lakes} lakes with no way out, {dry} places of dry land in their hollows, {raised} of them filled");
    assert!(lakes > 0 && dry > 0);
}
