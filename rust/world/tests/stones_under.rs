//! The stones too small to be things, which a ground is painted with (world/rules/stonesUnder.wgsl; docs/rust-plan/20, small stones), and how a ground's gather:
//! asked of the rule alone.
use base::bytemuck::Zeroable;
use base::num::{V3, V4};
use forms::rocks::kinds::{MOST, Way};
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::clusters;
use world::given::{Frame, World_};
use world::map::covers::QuickBiome as Q;
use world::map::{gate_orbit_as_today, globe_plan};
use world::numbers::covers::{COVERS, Cover, covers_of};
use world::numbers::{Whose, stones};
use world::stonesUnder::one::State;

/// What a ground is painted with under its things, asked of the rule (docs/rust-plan/20, small stones): nothing on ice; more where it is stony than where it
/// is not, more on a steep slope than on level ground; a river's gravel its pebbles, worn round; as much as its kinds' laws have, never more than there is ground.
#[test]
fn a_ground_is_painted_with_the_stones_too_small_to_be_things() {
    const FAR: f32 = 99.0;
    for seed in [1, 3, 66, 374, 3000] {
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit_as_today(&env, seed), None).0;
        let whose = Whose { seed, env: &env, system: &system, body: &system.planet, saved: &world::numbers::UNSAVED };
        let (block, all, on) = (world::numbers::of(&whose, &map), stones::of_map(&map, &whose), covers_of(&map));
        let by = |cover: usize, steep: f32, gravel: f32, by: V4<f32>| {
            let v = State::new(&block).stonesUnder_(cover as i32, steep, gravel, by, FAR, 0.4).mean;
            assert!([v.x, v.y, v.z, v.w].iter().all(|v| (0.0..=1.0).contains(v)), "{seed} {cover}: {v:?}");
            (f64::from(v.x + v.y + v.z), v)
        };
        let ask = |cover: usize, steep: f32, gravel: f32, stony: f32| by(cover, steep, gravel, V4::new(stony, 0.0, 0.0, 0.0));
        println!("\nworld {seed}, % of the ground, large, middle, small:");
        for (c, cover) in COVERS.iter().enumerate() {
            if !on.iter().flatten().any(|q| Cover::Map(*q) == *cover) {
                continue;
            }
            let [level, stony, slope, bar] = [(0.0, 0.0, 0.1), (0.0, 0.0, 2.0), (0.7, 0.0, 0.1), (0.0, 1.0, 1.0)].map(|(a, b, d)| ask(c, a, b, d));
            let told = [level, stony, slope, bar].map(|(_, v)| format!("{:.1} {:.1} {:.1}", 100.0 * v.x, 100.0 * v.y, 100.0 * v.z));
            println!("  {cover:?}: level {}, stony {}, slope {}, by a river {}; round {:.2}, {:.2}", told[0], told[1], told[2], told[3], stony.1.w, bar.1.w);
            assert!(level.0 <= stony.0 && level.0 <= slope.0, "{seed}: {cover:?}");
            if matches!(cover, Cover::Map(Q::Ice | Q::SandSea)) {
                assert!(stony.0 + slope.0 + bar.0 == 0.0, "{seed}: stones on its ice or its dunes");
                // (But the bits of what stands on its ice, round it: iceStands.wgsl.)
                let bits = by(c, 0.1, 0.0, V4::new(1.0, 0.0, 0.6, 1.0)).0;
                assert!((bits > 0.005) == (matches!(cover, Cover::Map(Q::Ice)) && all.iter().any(|k| k.way == Way::Block)), "{seed}: {cover:?}, {bits} of its ice's bits");
            } else if all.iter().any(|k| k.way == Way::River) && all.len() < MOST {
                assert!(bar.0 > 0.15 && bar.1.w > 0.7, "{seed}: {cover:?}: {bar:?}");
            }
        }
        assert!((all.len()..MOST).all(|i| block.stoneUnder_[i].x == 0.0) && (0..all.len()).any(|i| block.stoneUnder_[i].x > 0.0), "{seed}");
    }
}

/// Gathered in their groups, as many stones lie as their laws have, however full the ground: never more than one to a cell, where nothing gathers no more
/// than so many, and the fuller the ground the less they gather.
#[test]
fn a_ground_loses_no_stone_by_gathering_them() {
    let (frame, block) = (Box::new(Frame::zeroed()), Box::new(World_::zeroed()));
    let mut groups = clusters::one::State::new(&frame);
    let up = V3::new(0.0, 1.0, 0.0);
    let all: Vec<[f32; 2]> = (0..90_000).map(|i| groups.gathersAt(V3::new(1.93 * (i % 300) as f32, 0.0, 1.93 * (i / 300) as f32), up)).map(|g| [g.x, g.y]).collect();
    let mut rule = State::new(&block);
    // (The small ones' most, the large ones': GROUP_PEAK_.)
    for (k, peak) in [6.136f32, 13.414].into_iter().enumerate() {
        let mut before = f64::MAX;
        for many in [0.02f32, 0.08, 0.14, 0.25, 0.49, 0.78, 1.3] {
            for even in [0.0f32, 0.2] {
                let there: Vec<f64> = all.iter().map(|g| f64::from(rule.stoneGathered_(even, many, g[k], peak))).collect();
                let mean = there.iter().sum::<f64>() / there.len() as f64 / f64::from(many);
                let spread = (there.iter().map(|t| (t / f64::from(many) / mean - 1.0).powi(2)).sum::<f64>() / there.len() as f64).sqrt();
                println!("{}: {many} of 1, {even} beside: {mean:.3} of them, spread {spread:.2}", ["small", "large"][k]);
                assert!((mean - 1.0).abs() < 0.08, "{many}, {even}: {mean}");
                assert!(many + even > 1.0 || there.iter().all(|t| (0.0..=1.0 - f64::from(even) + 1e-5).contains(t)), "{many}, {even}: more than its cell holds");
                if even == 0.0 {
                    assert!(spread <= before + 1e-3, "{many}: gathers more, fuller");
                    before = spread;
                }
            }
        }
        assert!(before < 1e-3, "a full ground is even");
    }
}
