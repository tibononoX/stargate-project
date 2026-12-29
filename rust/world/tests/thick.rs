//! How thick a world's own things stand, counted where the game's lists stand them.
use std::sync::Arc;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::patch::trees::What;
use world::strewn::Strewn;
use world::woods::Woods;
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

/// How many of a world's big low cacti stand a hectare of its deserts, counted as the game lists them (world 66: a barrel, a cholla, pads, globes):
/// some tens, as its columns, where the plan asks some 10 cacti a hectare and 44 to 156 in a stand (biomes-plan/08, flora/08). Measured on
/// 2026-12-22 over 24 deserts each, 150 m round: world 66's 40 (6 to 69) with 25 columns, world 6's 37 (0 to 71) with 24. Counted at four places of four of its
/// deserts, for a wash or an old flat may lie at any one of them and has few (washes.wgsl).
#[test]
fn a_desert_s_big_low_cacti_stand_some_tens_a_hectare() {
    let pool = Pool::for_this_computer();
    let facts = Facts::new(Which::gate(66)).expect("known");
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(facts), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let (r, reach) = (p.globe.radius, 150.0);
    let hectares = std::f64::consts::PI * reach * reach / 1e4;
    let mut stood = Vec::new();
    let round = [[0.0, 0.0], [0.01, 0.0], [0.0, -0.012], [-0.02, -0.02]];
    let deserts = [[-48.22121, -8.30903], [-0.60409, -48.21298], [-51.09458, 4.97716], [-41.1107, 82.21862]];
    for [latitude, longitude] in deserts.into_iter().flat_map(|[a, b]| round.map(|[c, d]| [a + c, b + d])) {
        let mut at = world::moment::At { up: p.globe.from_map(world::other_world::way_on_planet(66, latitude, longitude)), y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let mut chart = world::moment::Chart::default();
        chart.follow(&mut at, r);
        let mut strewn = Strewn::new(p.mapped.map.size, What::Big);
        assert!(strewn.hold(&p, at.up, reach, 99));
        let middle = chart.flat(at.up, r);
        let near = |[x, z]: [f64; 2]| (x - middle[0]).hypot(z - middle[1]) < reach;
        let low = strewn.lying().filter(|t| t.kind >= world::numbers::trees::LOW_AT && near(t.on(&p, &chart).0)).count();
        stood.push(low as f64 / hectares);
    }
    let mean = stood.iter().sum::<f64>() / stood.len() as f64;
    println!("a hectare of world 66's deserts: {stood:.0?} big low cacti, {mean:.0} on the mean");
    assert!((15.0..100.0).contains(&mean) && stood.iter().filter(|s| **s > 3.0).count() >= 12, "{stood:?}");
}

/// A savanna's small termites' mounds stand some hundred a hectare, in groups, its big ones a few (docs/plant-maker-plan/25-termite-mounds.md: 698 of all sizes
/// counted on a hectare in Burkina Faso, 0.5 to 5 big ones): counted as the game lists them, at three places of World 27's.
#[test]
fn a_savanna_s_small_mounds_stand_in_groups() {
    let pool = Pool::for_this_computer();
    let facts = Facts::new(Which::gate(27)).expect("known");
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(facts), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let (r, reach) = (p.globe.radius, 60.0);
    let hectares = std::f64::consts::PI * reach * reach / 1e4;
    let mut stood = Vec::new();
    for [latitude, longitude] in [[5.1943, 53.7906], [5.21, 53.80], [5.17, 53.78]] {
        let mut at = world::moment::At { up: p.globe.from_map(world::other_world::way_on_planet(27, latitude, longitude)), y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let mut chart = world::moment::Chart::default();
        chart.follow(&mut at, r);
        let mut strewn = Strewn::new(p.mapped.map.size, What::Small);
        assert!(strewn.hold(&p, at.up, reach, 99));
        let middle = chart.flat(at.up, r);
        let near = |[x, z]: [f64; 2]| (x - middle[0]).hypot(z - middle[1]) < reach;
        let small = strewn.lying().filter(|t| t.kind == world::numbers::remains::kind_of(forms::flora::remains::Form::SmallNest) && near(t.on(&p, &chart).0)).count();
        stood.push(small as f64 / hectares);
    }
    let mean = stood.iter().sum::<f64>() / stood.len() as f64;
    println!("a hectare of world 27's savanna: {stood:.0?} small mounds, {mean:.0} on the mean");
    assert!((40.0..220.0).contains(&mean), "{stood:?}");
}

/// A monsoon forest's bamboo stands in tracts, none between them (world/rules/bamboo.wgsl), counted as the game lists its trees over 800 m a side
/// of world 2's, by squares of 50 m: some 30 clumps a hectare where it stands (40 asked, biomes-plan/08; a giant's clump is 20 m wide), over a
/// third of the forest or so. Measured on 2026-12-22 at five places of worlds 2, 6 and 66: 24 to 34 a hectare, over 25 to 41 %.
#[test]
fn a_monsoon_s_bamboo_stands_in_tracts() {
    let pool = Pool::for_this_computer();
    let facts = Facts::new(Which::gate(2)).expect("known");
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(facts), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let mut at = world::moment::At { up: p.globe.from_map(world::other_world::way_on_planet(2, -18.64206, -134.30561)), y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
    let mut chart = world::moment::Chart::default();
    chart.follow(&mut at, p.globe.radius);
    let middle = chart.flat(at.up, p.globe.radius);
    let mut woods = Woods::new(p.mapped.map.size);
    assert!(woods.hold(&p, at.up, 420.0, 99));
    // (Four times as many a hectare as in a square of 50 m.)
    let mut squares = [0f64; 256];
    for t in woods.standing().filter(|t| t.tree / forms::age::AGES.len() == world::numbers::kinds::Kind::Bamboo as usize) {
        let [x, z] = t.on(&p, &chart).0;
        let (i, j) = (((x - middle[0] + 400.0) / 50.0).floor(), ((z - middle[1] + 400.0) / 50.0).floor());
        if (0.0..16.0).contains(&i) && (0.0..16.0).contains(&j) {
            squares[16 * j as usize + i as usize] += 4.0;
        }
    }
    let (tracts, bare) = (squares.iter().filter(|c| **c >= 12.0).count(), squares.iter().filter(|c| **c == 0.0).count());
    let thick = squares.iter().filter(|c| **c >= 12.0).sum::<f64>() / tracts.max(1) as f64;
    println!("bamboo in {tracts} of 256 squares, {thick:.0} clumps a hectare there; none in {bare}");
    assert!((40..180).contains(&tracts) && bare > 60 && (18.0..50.0).contains(&thick));
}

/// What has a tall bush's place where no bush stands (`afterBush_`, treePlaces.wgsl): a jungle's big leaves, a dry evergreen wood's bracken, a beach's driftwood, counted
/// as the game lists them, 120 m round six places of each cover, a beach's where the map's land meets its sea.
#[test]
fn what_stands_in_a_bush_s_place_stands_where_no_bush_does() {
    use world::map::covers::QuickBiome as Q;
    use world::numbers::covers::{COVERS, Cover, covers_of};
    let pool = Pool::for_this_computer();
    let mut all = std::collections::BTreeMap::<&str, Vec<[f64; 2]>>::new();
    for seed in [3000, 27, 2, 53] {
        let p = Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(seed)).expect("known")), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
        let (n, on, herbs, reach) = (p.mapped.map.size, covers_of(&p.mapped.map), p.mapped.herbs(), 120.0);
        let hectares = std::f64::consts::PI * reach * reach / 1e4;
        let way = |cell: usize, along: f64| {
            let middle = |v: usize| (v as f64 + 0.5) / n as f64;
            p.globe.from_map(world::map::ways::face_way(cell / (n * n), middle(cell % n) + along / n as f64, middle(cell / n % n)))
        };
        println!("{seed} its gate at {:.4?}", world::other_world::lat_lon_on_planet(seed, p.globe.to_map([0.0, 1.0, 0.0])).map(f64::to_degrees));
        let mut strewn = Strewn::new(n, What::Big);
        for (q, name, parts) in [(Q::Jungle, "leaves", &[26, 27][..]), (Q::EvergreenForest, "bracken", &[33]), (Q::Beach, "driftwood", &[])] {
            let c = COVERS.iter().position(|k| *k == Cover::Map(q)).expect("a cover");
            let kinds: Vec<usize> = if q == Q::Beach { vec![28] } else { parts.iter().filter_map(|k| world::numbers::herbs::at(&herbs, COVERS[c], *k)).collect() };
            // (A shore: from a cell of land to the sea beside it, where the map's height is its sea's.)
            let shores = (0..on.len()).filter(|i| q == Q::Beach && i % n + 1 < n && on[*i].is_some() && on[i + 1].is_none());
            let mut ups: Vec<_> = shores.filter_map(|i| (0..200).map(|k| way(i, f64::from(k) / 200.0)).find(|d| p.high(*d) < 1.0)).collect();
            ups.extend((0..on.len()).filter(|i| q != Q::Beach && on[*i] == Some(q)).map(|i| way(i, 0.0)));
            let looked = if q == Q::Beach { 24 } else { 6 };
            for up in (0..looked.min(ups.len())).map(|i| ups[(2 * i + 1) * ups.len() / (2 * looked.min(ups.len()))]) {
                assert!(strewn.hold(&p, up, reach, 99));
                let near = |t: &&world::strewn::Lying| usize::from(t.cover) == c && (0..3).map(|a| (t.way(&p)[a] - up[a]).powi(2)).sum::<f64>().sqrt() * p.globe.radius < reach;
                let many = |of: &dyn Fn(usize) -> bool| strewn.lying().filter(near).filter(|t| of(t.kind)).count() as f64 / hectares;
                let (its, bushes) = (many(&|k| kinds.contains(&k)), many(&|k| [0, 22, 24, 56, 57].contains(&k)));
                if its + bushes > 0.0 {
                    let at = world::other_world::lat_lon_on_planet(seed, p.globe.to_map(up)).map(f64::to_degrees);
                    // (And where to look at them: the one with the most others within 12 m.)
                    let own: Vec<_> = strewn.lying().filter(near).filter(|t| kinds.contains(&t.kind)).map(|t| t.way(&p)).collect();
                    let beside = |w: &[f64; 3]| own.iter().filter(|o| (0..3).map(|a| (o[a] - w[a]).powi(2)).sum::<f64>().sqrt() * p.globe.radius < 12.0).count();
                    let most = own.iter().max_by_key(|w| beside(w)).map_or(up, |w| *w);
                    let see = world::other_world::lat_lon_on_planet(seed, p.globe.to_map(most)).map(f64::to_degrees);
                    println!("{seed} {name} {its:.1} a hectare, bushes {bushes:.1}, at {:.4},{:.4}; {} by {:.6},{:.6}", at[0], at[1], beside(&most), see[0], see[1]);
                    all.entry(name).or_default().push([its, bushes]);
                }
            }
        }
    }
    let mean = |name: &str| all.get(name).map_or(0.0, |v| v.iter().map(|m| m[0]).sum::<f64>() / v.len() as f64);
    println!("on the mean: {:?}", all.iter().map(|(k, v)| (*k, v.len(), (10.0 * mean(k)).round() / 10.0)).collect::<Vec<_>>());
    // (Without them where its bushes do not stand: 6 leaves, 4 of bracken a hectare; measured on 2026-12-29 with them: 14 and 10.)
    assert!((10.0..60.0).contains(&mean("leaves")) && (7.0..60.0).contains(&mean("bracken")) && mean("driftwood") > 0.0, "{all:?}");
    assert!(all["leaves"].iter().map(|m| m[1]).sum::<f64>() / all["leaves"].len() as f64 > 20.0, "its bushes as they were: {all:?}");
}
