//! A world's stones, where they lie and how its block tells them (the plant maker's slice 5, docs/plant-maker-plan/06-stones.md, 13).
use std::sync::Arc;

use base::jobs::Pool;
use forms::rocks::kinds::{MOST, Stone, Way};
use forms::rocks::laws::FLOOR;
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::covers::QuickBiome as Q;
use world::map::crew::Crew;
use world::map::{gate_orbit_as_today, globe_plan};
use world::numbers::covers::{COVERS, covers_of};
use world::numbers::{Whose, sown, stones};
use world::patch::trees::What;
use world::strewn::Strewn;
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

/// Every world has its own: some kinds, sixteen at the most; the same seed the same, no two worlds alike; no river's nor shore's where no water is, none
/// polished by a wind where there is no air, no rust without oxygen; its block's rows read back as they were made, its sizes by their own law.
#[test]
fn a_world_s_stones_are_its_grounds_and_its_block_tells_them() {
    let mut before: Vec<Stone> = Vec::new();
    for seed in 1..=16 {
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit_as_today(&env, seed), None).0;
        let whose = Whose { seed, env: &env, system: &system, body: &system.planet, saved: &world::numbers::UNSAVED };
        let block = world::numbers::of(&whose, &map);
        let all = stones::of_map(&map, &whose);
        println!("{seed}: {}", all.iter().map(Stone::name).collect::<Vec<_>>().join(", "));
        assert!(all == stones::of_map(&map, &whose) && all != before, "{seed}");
        assert!(!all.is_empty() && all.len() <= MOST && block.stoneMany_ == all.len() as f32, "{seed}");
        let has = |w: Way| all.iter().any(|k| k.way == w);
        assert!(map.kit.no_water < 0.5 || !(has(Way::River) || has(Way::Shore) || has(Way::Ice) || has(Way::Frost)), "{seed}: water's stones without water");
        assert!(env.atmosphere.pressure >= 0.003 || !has(Way::Wind), "{seed}: the wind's without air");
        for (i, kind) in stones::KINDS.into_iter().enumerate() {
            let Some(k) = all.get(i) else {
                assert!(stones::which(&block, kind).is_none(), "{seed}: a kind it has not");
                continue;
            };
            let near = |a: f64, b: f64| (a / b - 1.0).abs() < 1e-5;
            assert!(near(sown::size_of(&block, kind, 0), k.sized[0]) && near(sown::size_of(&block, kind, 127), k.sized[1]) && kind < 64, "{seed}: {}", k.name());
            assert!(sown::room_of(&block, kind).is_some(), "{seed}");
        }
        before = all;
    }
}

/// What a ground is painted with under its things, asked of the rule (docs/rust-plan/20, small stones): nothing on ice; more where it is stony than where it
/// is not, more on a steep slope than on level ground; a river's gravel its pebbles, worn round; as much as its kinds' laws have, never more than there is ground.
#[test]
fn a_ground_is_painted_with_the_stones_too_small_to_be_things() {
    use world::stonesUnder::one::State;
    const FAR: f32 = 99.0;
    for seed in [1, 3, 66, 374, 3000] {
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit_as_today(&env, seed), None).0;
        let whose = Whose { seed, env: &env, system: &system, body: &system.planet, saved: &world::numbers::UNSAVED };
        let (block, all, on) = (world::numbers::of(&whose, &map), stones::of_map(&map, &whose), covers_of(&map));
        let ask = |cover: usize, steep: f32, gravel: f32, stony: f32| {
            let v = State::new(&block).stonesUnder_(cover as i32, steep, gravel, base::num::V2::new(stony, 0.0), FAR, 0.4, 1.0);
            assert!([v.x, v.y, v.z, v.w].iter().all(|v| (0.0..=1.0).contains(v)), "{seed} {cover}: {v:?}");
            (f64::from(v.x + v.y + v.z), v)
        };
        println!("\nworld {seed}, % of the ground, large, middle, small:");
        for (c, cover) in COVERS.iter().enumerate() {
            if !on.iter().flatten().any(|q| world::numbers::covers::Cover::Map(*q) == *cover) {
                continue;
            }
            let [level, stony, slope, bar] = [(0.0, 0.0, 0.1), (0.0, 0.0, 2.0), (0.7, 0.0, 0.1), (0.0, 1.0, 1.0)].map(|(a, b, d)| ask(c, a, b, d));
            let told = [level, stony, slope, bar].map(|(_, v)| format!("{:.1} {:.1} {:.1}", 100.0 * v.x, 100.0 * v.y, 100.0 * v.z));
            println!("  {cover:?}: level {}, stony {}, slope {}, by a river {}; round {:.2}, {:.2}", told[0], told[1], told[2], told[3], stony.1.w, bar.1.w);
            assert!(level.0 <= stony.0 && level.0 <= slope.0, "{seed}: {cover:?}");
            if matches!(cover, world::numbers::covers::Cover::Map(Q::Ice | Q::SandSea)) {
                assert!(stony.0 + slope.0 + bar.0 == 0.0, "{seed}: stones on its ice or its dunes");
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
    use world::given::Frame;
    let (frame, block) = (Box::new(<Frame as base::bytemuck::Zeroable>::zeroed()), Box::new(<world::given::World_ as base::bytemuck::Zeroable>::zeroed()));
    let mut groups = world::clusters::one::State::new(&frame);
    let up = base::num::V3::new(0.0, 1.0, 0.0);
    let all: Vec<[f32; 2]> = (0..90_000).map(|i| groups.gathersAt(base::num::V3::new(1.93 * (i % 300) as f32, 0.0, 1.93 * (i / 300) as f32), up)).map(|g| [g.x, g.y]).collect();
    let mut rule = world::stonesUnder::one::State::new(&block);
    // (The small ones' most, the large ones': GROUP_PEAK_.)
    for (k, peak) in [7.234f32, 18.48].into_iter().enumerate() {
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

/// How much what lies at these places gathers: how far its number differs from one square to the next, by its mean, in as many squares each way of their
/// middle, so many cells of 5.6 m wide; 1 by chance alone.
fn gathered(at: &[[f64; 2]], (wide, half): (f64, i32)) -> f64 {
    let n = at.len().max(1) as f64;
    let middle = [0, 1].map(|k| at.iter().map(|a| a[k]).sum::<f64>() / n);
    let side = (2 * half) as usize;
    let mut squares = vec![0f64; side * side];
    for a in at {
        let [i, j] = [0, 1].map(|k| ((a[k] - middle[k]) / wide).floor() as i32 + half);
        if (0..2 * half).contains(&i) && (0..2 * half).contains(&j) {
            squares[i as usize * side + j as usize] += 1.0;
        }
    }
    let mean = squares.iter().sum::<f64>() / squares.len() as f64;
    squares.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / squares.len() as f64 / mean.max(1e-9)
}

/// Counted as the game lists them, round two places in every cover of each of two worlds: each kind on ground its way has;
/// none under the least size, none past its cell; as many as its law and no more than the caps.
#[test]
fn stones_lie_as_many_and_as_big_as_their_laws_have_them() {
    let pool = Pool::for_this_computer();
    for seed in [3000, 66] {
        let facts = Facts::new(Which::gate(seed)).expect("known");
        let p = Placed::new(Arc::new(Mapped::new(Arc::new(facts), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
        let kinds = p.mapped.stones();
        println!("\nworld {seed}: {}", kinds.iter().map(Stone::name).collect::<Vec<_>>().join(", "));
        let (n, on) = (p.mapped.map.size, covers_of(&p.mapped.map));
        let mut by_cover: Vec<(usize, Vec<usize>)> = Vec::new();
        for (c, q) in on.iter().enumerate() {
            let Some(k) = q.and_then(|q| COVERS.iter().position(|o| *o == world::numbers::covers::Cover::Map(q))) else { continue };
            match by_cover.iter_mut().find(|b| b.0 == k) {
                Some(b) => b.1.push(c),
                None => by_cover.push((k, vec![c])),
            }
        }
        for what in [What::Small, What::Big] {
            let (reach, cap) = if what == What::Small { (50.0, 4000.0) } else { (170.0, 250.0) };
            let hectares = std::f64::consts::PI * reach * reach / 1e4;
            let mut strewn = Strewn::new(n, what);
            for (cover, cells) in &by_cover {
                let (mut count, mut most, mut others, mut by) = (Vec::new(), 0f64, 0, vec![0usize; kinds.len()]);
                let mut gather = Vec::new();
                let began = std::time::Instant::now();
                for i in 0..2.min(cells.len()) {
                    let c = cells[(2 * i + 1) * cells.len() / 4];
                    let middle = |v: usize| (v as f64 + 0.5) / n as f64;
                    let up = p.globe.from_map(world::map::ways::face_way(c / (n * n), middle(c % n), middle(c / n % n)));
                    assert!(strewn.hold(&p, up, reach, 99));
                    let (mut there, mut at) = (0, Vec::new());
                    for t in strewn.lying() {
                        let way = t.way(&p);
                        if (0..3).map(|k| (way[k] - up[k]).powi(2)).sum::<f64>().sqrt() * p.globe.radius > reach {
                            continue;
                        }
                        let Some(k) = stones::which(&p.numbers, t.kind) else {
                            others += 1;
                            continue;
                        };
                        there += 1;
                        by[k] += 1;
                        at.push(t.cell);
                        most = most.max(t.size);
                        assert!(t.size >= FLOOR * 0.999 && t.size <= kinds[k].sized[1] * 1.001, "{seed}: {} {} m", kinds[k].name(), t.size);
                        if what == What::Small {
                            // (Wholly in its cell, but for a face's skew.)
                            let off = t.cell.map(|v| (v * 4.0).rem_euclid(1.0) - 0.5);
                            assert!(off.iter().all(|o| o.abs() * 1.4 + t.size / 2.0 < 0.7 + 0.12), "{seed}: {} m, {off:?} off", t.size);
                        }
                    }
                    count.push((f64::from(there) / hectares).round());
                    gather.push((10.0 * gathered(&at, if what == What::Small { (1.0, 6) } else { (4.0, 5) })).round() / 10.0);
                }
                let named: Vec<String> = by.iter().zip(&kinds).filter(|(n, _)| **n > 0).map(|(n, k)| format!("{n} {}", k.name())).collect();
                println!("  {what:?} {:?}: {count:?} a hectare, {most:.1} m the biggest, {others} others, gathering {gather:?}, {:.0} ms a place; {}", COVERS[*cover], began.elapsed().as_secs_f64() * 500.0, named.join(", "));
                assert!(count.iter().all(|n| *n <= cap * 1.15), "{seed}: past the cap");
            }
        }
    }
}
