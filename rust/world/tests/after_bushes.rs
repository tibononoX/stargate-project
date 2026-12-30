//! What stands in a tall bush's place and is none, counted where the game's lists stand it.
use std::sync::Arc;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::patch::trees::What;
use world::strewn::Strewn;
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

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
        for (q, name, parts) in [(Q::Jungle, "leaves", &[26, 27][..]), (Q::EvergreenForest, "bracken", &[33]), (Q::Beach, "driftwood", &[])] {
            let c = COVERS.iter().position(|k| *k == Cover::Map(q)).expect("a cover");
            let kinds: Vec<usize> = if q == Q::Beach { vec![28] } else { parts.iter().filter_map(|k| world::numbers::herbs::at(&herbs, COVERS[c], *k)).collect() };
            // (A shore: from a cell of land to the sea beside it, where the map's height is its sea's.)
            let shores = (0..on.len()).filter(|i| q == Q::Beach && i % n + 1 < n && on[*i].is_some() && on[i + 1].is_none());
            let mut ups: Vec<_> = shores.filter_map(|i| (0..200).map(|k| way(i, f64::from(k) / 200.0)).find(|d| p.high(*d) < 1.0)).collect();
            ups.extend((0..on.len()).filter(|i| q != Q::Beach && on[*i] == Some(q)).map(|i| way(i, 0.0)));
            let looked = if q == Q::Beach { 24 } else { 6 };
            let places: Vec<_> = (0..looked.min(ups.len())).map(|i| ups[(2 * i + 1) * ups.len() / (2 * looked.min(ups.len()))]).collect();
            // (Each place by whichever thread is free, its ground held anew.)
            let met = Crew(Some(&pool)).few(places.len(), |k| {
                let (up, mut strewn) = (places[k], Strewn::new(n, What::Big));
                assert!(strewn.hold(&p, up, reach, 99));
                let near = |t: &&world::strewn::Lying| usize::from(t.cover) == c && (0..3).map(|a| (t.way(&p)[a] - up[a]).powi(2)).sum::<f64>().sqrt() * p.globe.radius < reach;
                let many = |of: &dyn Fn(usize) -> bool| strewn.lying().filter(near).filter(|t| of(t.kind)).count() as f64 / hectares;
                let (its, bushes) = (many(&|k| kinds.contains(&k)), many(&|k| [0, 22, 24, 56, 57].contains(&k)));
                (its + bushes > 0.0).then(|| {
                    let at = world::other_world::lat_lon_on_planet(seed, p.globe.to_map(up)).map(f64::to_degrees);
                    // (And where to look at them: the one with the most others within 12 m.)
                    let own: Vec<_> = strewn.lying().filter(near).filter(|t| kinds.contains(&t.kind)).map(|t| t.way(&p)).collect();
                    let beside = |w: &[f64; 3]| own.iter().filter(|o| (0..3).map(|a| (o[a] - w[a]).powi(2)).sum::<f64>().sqrt() * p.globe.radius < 12.0).count();
                    let most = own.iter().max_by_key(|w| beside(w)).map_or(up, |w| *w);
                    let see = world::other_world::lat_lon_on_planet(seed, p.globe.to_map(most)).map(f64::to_degrees);
                    (format!("{seed} {name} {its:.1} a hectare, bushes {bushes:.1}, at {:.4},{:.4}; {} by {:.6},{:.6}", at[0], at[1], beside(&most), see[0], see[1]), [its, bushes])
                })
            });
            for (said, m) in met.into_iter().flatten() {
                println!("{said}");
                all.entry(name).or_default().push(m);
            }
        }
    }
    let mean = |name: &str| all.get(name).map_or(0.0, |v| v.iter().map(|m| m[0]).sum::<f64>() / v.len() as f64);
    println!("on the mean: {:?}", all.iter().map(|(k, v)| (*k, v.len(), (10.0 * mean(k)).round() / 10.0)).collect::<Vec<_>>());
    // (Without them where its bushes do not stand: 6 leaves, 4 of bracken a hectare; measured on 2026-12-29 with them: 14 and 10.)
    assert!((10.0..60.0).contains(&mean("leaves")) && (7.0..60.0).contains(&mean("bracken")) && mean("driftwood") > 0.0, "{all:?}");
    assert!(all["leaves"].iter().map(|m| m[1]).sum::<f64>() / all["leaves"].len() as f64 > 20.0, "its bushes as they were: {all:?}");
}
