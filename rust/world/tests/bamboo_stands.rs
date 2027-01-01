//! Where a mountain's bamboo stands on its world (docs/plant-maker-plan/03-bamboo.md): in tracts, in its cloud forests.
use std::sync::Arc;

use base::jobs::Pool;
use world::map::covers::QuickBiome as Q;
use world::map::crew::Crew;
use world::numbers::covers::covers_of;
use world::numbers::kinds::{Kind, jungles};
use world::numbers::trees::cooler_up;
use world::woods::Woods;
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

/// World 53's cloud forests, counted as the game lists their trees, 420 m round a dozen places: in tracts, on the higher slopes where the
/// mossy trees stand, fewer than they are.
#[test]
fn a_cloud_forest_has_its_bamboo_in_tracts() {
    let pool = Pool::for_this_computer();
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(53)).expect("known")), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let (map, covers) = (&p.mapped.map, covers_of(&p.mapped.map));
    let n = map.size;
    let way = |c: usize| {
        let m = |v: usize| (v as f64 + 0.5) / n as f64;
        world::map::ways::face_way(c / (n * n), m(c % n), m(c / n % n))
    };
    // (Its jungle's cells with a cloud forest on their slopes, by the map's rule.)
    let at = |list: &[f32], c: usize, k: usize| f64::from(list[4 * c + k]);
    let cloud = |c: usize| jungles(at(&map.cells, c, 1) - cooler_up(at(&map.cells, c, 0)), 1.0)[0];
    let cells: Vec<usize> = (0..covers.len()).filter(|c| covers[*c] == Some(Q::Jungle) && cloud(*c) > 0.6).collect();
    println!("{} cells with cloud forest", cells.len());
    assert!(cells.len() > 9);
    let (mut all, mut squares) = ([0usize; 3], (0, 0));
    for c in cells.iter().step_by(cells.len() / 13) {
        let up = p.globe.from_map(way(*c));
        let mut at = world::moment::At { up, y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let mut chart = world::moment::Chart::default();
        chart.follow(&mut at, p.globe.radius);
        let middle = chart.flat(at.up, p.globe.radius);
        let mut woods = Woods::default();
        assert!(woods.hold(&p, at.up, 420.0, 99));
        // (A square's clumps, its mossy trees, which stand in cloud forests alone, its other trees.)
        let mut stand = [[0f64; 3]; 256];
        for t in woods.standing() {
            let kind = t.tree / forms::age::AGES.len();
            let [x, z] = t.on(&p, &chart).0;
            let (i, j) = (((x - middle[0] + 400.0) / 50.0).floor(), ((z - middle[1] + 400.0) / 50.0).floor());
            if (0.0..16.0).contains(&i) && (0.0..16.0).contains(&j) {
                let which = [(Kind::Bamboo, 0), (Kind::MossyTree, 1)].iter().find(|k| k.0 as usize == kind).map_or(2, |k| k.1);
                stand[16 * j as usize + i as usize][which] += 4.0;
                all[which] += 1;
            }
        }
        // (Its cloud forest, on the higher slopes, the lowland's trees thinning out into it: the squares that have its trees or its bamboo.)
        let clouded = stand.iter().filter(|s| s[0] + s[1] >= 12.0).count();
        let tracts: Vec<f64> = stand.iter().map(|s| s[0]).filter(|b| *b >= 12.0).collect();
        let thick = tracts.iter().sum::<f64>() / tracts.len().max(1) as f64;
        // (Where its bamboo stands thickest, to go and see it.)
        let best = (0..256).max_by(|a, b| stand[*a][0].total_cmp(&stand[*b][0])).unwrap_or(0);
        let there = chart.way([middle[0] - 375.0 + 50.0 * (best % 16) as f64, middle[1] - 375.0 + 50.0 * (best / 16) as f64], p.globe.radius);
        println!(
            "--at={:?}: bamboo in {} squares, {clouded} of cloud forest, {thick:.0} clumps a hectare there; the thickest: {:?} a hectare",
            world::other_world::lat_lon_on_planet(53, p.globe.to_map(there)).map(f64::to_degrees),
            tracts.len(),
            stand[best]
        );
        squares = (squares.0 + tracts.len(), squares.1 + clouded);
    }
    println!("in all: {} of {} squares; {} bamboos, {} mossy trees, {} others", squares.0, squares.1, all[0], all[1], all[2]);
    assert!(squares.0 > 20 && squares.0 < squares.1 && 2 * all[0] < all[1], "in tracts, fewer than the trees it stands among");
}
