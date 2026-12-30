//! A world's stones, where they lie and how its block tells them (the plant maker's slice 5, docs/plant-maker-plan/06-stones.md, 13).
use std::sync::Arc;

use base::jobs::Pool;
use forms::rocks::kinds::{MOST, Stone, Way};
use forms::rocks::laws::FLOOR;
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::crew::Crew;
use world::map::{gate_orbit, globe_plan};
use world::numbers::covers::{COVERS, covers_of};
use world::numbers::{Whose, sown, stones};
use world::patch::trees::What;
use world::strewn::Strewn;
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

/// Every world has its own: some kinds, sixteen at the most; the same seed the same, no two worlds alike; no river's nor shore's where no water is, none
/// polished by a wind where there is no air, no rust without oxygen; its block's rows read back as they were made, its sizes by their own law.
#[test]
fn a_world_s_stones_are_its_grounds_and_its_block_tells_them() {
    let pool = Pool::for_this_computer();
    let made: Vec<Vec<Stone>> = Crew(Some(&pool)).few(16, |k| {
        let seed = k as u32 + 1;
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, 24, &gate_orbit(&env, seed), None).0;
        let whose = Whose { seed, env: &env, system: &system, body: &system.planet, saved: &world::numbers::UNSAVED };
        let block = world::numbers::of(&whose, &map);
        let all = stones::of_map(&map, &whose);
        assert!(all == stones::of_map(&map, &whose), "{seed}");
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
        all
    });
    made.iter().zip(1..).for_each(|(all, seed)| println!("{seed}: {}", all.iter().map(Stone::name).collect::<Vec<_>>().join(", ")));
    assert!(made.windows(2).all(|two| two[0] != two[1]), "two worlds alike");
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

/// How far places keep the step of cells so many to a unit, 0 (anywhere in them) to 1 (each at the same place in its own).
fn in_rows(at: &[[f64; 2]], step: f64) -> f64 {
    let along = |k: usize| {
        let (s, c) = at.iter().fold((0.0, 0.0), |(s, c), a| (s + (std::f64::consts::TAU * step * a[k]).sin(), c + (std::f64::consts::TAU * step * a[k]).cos()));
        f64::hypot(s, c) / at.len() as f64
    };
    along(0).max(along(1))
}
/// How many pairs of these, each at a place (m) and so large, lie in one another.
fn met_in(all: &[([f64; 3], f64)]) -> usize {
    let near = |a: &([f64; 3], f64), b: &([f64; 3], f64)| (0..3).map(|k| (a.0[k] - b.0[k]).powi(2)).sum::<f64>().sqrt() < 0.39 * (a.1 + b.1);
    all.iter().enumerate().map(|(i, a)| all[..i].iter().filter(|b| near(a, b)).count()).sum()
}

/// Counted as the game lists them, round two places in every cover of each of two worlds: each kind on ground its way has;
/// none under the least size, none in rows as its cells are, none in another; as many as its law and no more than the caps.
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
            // (Each cover's places by whichever thread is free, its ground held anew.)
            let said = Crew(Some(&pool)).few(by_cover.len(), |of| {
                let (cover, cells) = &by_cover[of];
                let mut strewn = Strewn::new(n, what);
                let (mut count, mut most, mut others, mut by) = (Vec::new(), 0f64, 0, vec![0usize; kinds.len()]);
                let (mut gather, mut rows, mut met) = (Vec::new(), 0f64, 0);
                let began = std::time::Instant::now();
                for i in 0..2.min(cells.len()) {
                    let c = cells[(2 * i + 1) * cells.len() / 4];
                    let middle = |v: usize| (v as f64 + 0.5) / n as f64;
                    let up = p.globe.from_map(world::map::ways::face_way(c / (n * n), middle(c % n), middle(c / n % n)));
                    assert!(strewn.hold(&p, up, reach, 99));
                    let (mut there, mut at, mut lies) = (0, Vec::new(), Vec::new());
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
                        lies.push((way.map(|v| v * p.globe.radius), t.size));
                    }
                    count.push((f64::from(there) / hectares).round());
                    // (None in rows as their cells are: how far their places keep the cells' own step, 1 all in rows; by chance some 1 over the root of how many.)
                    let step = if what == What::Small { 4.0 } else { 1.0 };
                    rows = rows.max(if at.len() < 100 { 0.0 } else { in_rows(&at, step) - 3.0 / (at.len() as f64).sqrt() });
                    // (Of the small, none in another but by a tile's edge.)
                    met += if what == What::Small { met_in(&lies) } else { 0 };
                    gather.push((10.0 * gathered(&at, if what == What::Small { (1.0, 6) } else { (4.0, 5) })).round() / 10.0);
                }
                let named: Vec<String> = by.iter().zip(&kinds).filter(|(n, _)| **n > 0).map(|(n, k)| format!("{n} {}", k.name())).collect();
                let said = format!("  {what:?} {:?}: {count:?} a hectare, {most:.1} m the biggest, {others} others, gathering {gather:?}, {:.0} ms a place; {}", COVERS[*cover], began.elapsed().as_secs_f64() * 500.0, named.join(", "));
                assert!(count.iter().all(|n| *n <= cap * 1.15), "{seed}: past the cap");
                assert!(rows < 0.05 && 100 * met <= by.iter().sum::<usize>() + 100, "{seed}: {rows:.2} in rows, {met} in one another");
                said
            });
            said.iter().for_each(|s| println!("{s}"));
        }
    }
}
