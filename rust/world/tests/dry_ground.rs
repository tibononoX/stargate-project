//! The ground of worlds without water, their craters and their hollows: inside what its pieces are bounded by, never cut down to a hollow's floor, no crater cut off.
#![allow(clippy::unwrap_used)]

use std::time::Duration;

use base::jobs::{Need, Pool};
use world::worlds::{Which, Worlds};

/// No ground of a world stands out of what its pieces are bounded by, or they are left out in full view: a small moon's widest craters are on none of its map
/// and up to 16 km deep, and by its highest peak its land was not drawn (ticket 285).
#[test]
fn no_ground_stands_out_of_its_pieces_bounds() {
    use world::map::ways::{aside, face_way, way_face};
    use world::pieces::bounds::Bounds;
    use world::pieces::nodes::across;
    use world::tiles::{SIDE, TILE, TileKey, level_size};
    use world::worlds::{Ground, Own};
    let pool = Pool::for_this_computer();
    for moon in ["planet-3000-3-moon-3", "planet-3000-3-moon-2"] {
        let mut worlds = Worlds::new(1, 128, pool.threads());
        let id = worlds.ask(Which::named(3000, moon).unwrap(), Need::Ahead, &pool).unwrap();
        while worlds.get(id).unwrap().placed().is_none() {
            worlds.beat(&[], &pool);
            std::thread::sleep(Duration::from_millis(1));
        }
        let p = worlds.get(id).unwrap().placed().unwrap().clone();
        let (bounds, mut own, mut room) = (Bounds::new(&p), Own::default(), [f64::INFINITY; 2]);
        Ground::lent(&p, |ground| {
            for k in 0..300 {
                let (y, turn) = (1.0 - (f64::from(k) + 0.5) / 150.0, 2.399963 * f64::from(k));
                let round = (1.0 - y * y).sqrt();
                let q = [round * turn.cos(), y, round * turn.sin()];
                let d = p.globe.from_map(q);
                assert!(ground.hold_own(&p, d, &mut own));
                let high = ground.here(&p, d).bed - p.globe.land[0];
                let ((face, s, t), n) = (way_face(q), across(12));
                let of = |c: f64| ((c * f64::from(n)) as u32).min(n - 1);
                let [low, top] = bounds.of(world::pieces::Node { face: face as u8, depth: 12, i: of(s), j: of(t) });
                assert!(low <= high && high <= top, "{moon}: {high:.0} m high at {q:?}, its piece from {low:.0} to {top:.0}");
                room = [room[0].min(high - low), room[1].min(top - high)];
            }
        });
        println!("{moon}: its ground no nearer than {room:.0?} m to its pieces' lowest and highest");
        // (Nor does any river of a world without water cut its land down to the floor of a hollow it crossed: its squares stood up to 27.9 km under its map.)
        let map = &p.mapped.map;
        let cut = (0..6 * map.size * map.size).step_by(1201).map(|c| {
            let (n, face) = (map.size, c / map.size / map.size);
            let way = face_way(face, ((c % n) as f64 + 0.5) / n as f64, ((c / n % n) as f64 + 0.5) / n as f64);
            let ((face, s, t), all) = (way_face(aside(way, map.radius_km)), f64::from(level_size(1)));
            let (i, j) = ((s * all) as u32, (t * all) as u32);
            let square = p.mapped.square(TileKey { level: 1, face: face as u32, i: i / TILE, j: j / TILE });
            map.cells[4 * c] - square.land[4 * ((j % TILE + 1) as usize * SIDE + (i % TILE + 1) as usize)]
        });
        let cut = cut.fold(0.0, f32::max);
        println!("{moon}: its squares up to {cut:.0} m under its map");
        assert!(cut < 6000.0, "{moon}: its squares {cut:.0} m under its map");
    }
}
/// A crater is whole where a dry world's young plains turn into its old high ground: there or not by the ground's age at each place, one ended in a wall 1,770 m high along that height's line
/// (ticket 290). A small moon's craters at 200 places, its land there told higher by 25 m at a time across the whole of where the two meet.
#[test]
fn no_crater_is_cut_off_where_two_grounds_meet() {
    use base::{bytemuck::Zeroable, num::V3};
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(1, 128, pool.threads());
    let id = worlds.ask(Which::named(3000, "planet-3000-3-moon-1").unwrap(), Need::Ahead, &pool).unwrap();
    while worlds.get(id).unwrap().placed().is_none() {
        worlds.beat(&[], &pool);
        std::thread::sleep(Duration::from_millis(1));
    }
    let p = worlds.get(id).unwrap().placed().unwrap().clone();
    let mut lattices = world::given::Lattices::zeroed();
    p.globe.lattices_at(p.globe.point([0.0, 1.0, 0.0]), &mut lattices);
    let mut state = world::land::one::State::new(&p.numbers, &lattices);
    let (r, parts) = (p.globe.radius, p.numbers.craterAges_.z);
    let (mut most, mut apart) = (0.0_f32, 0.0_f32);
    for k in 0..200 {
        // (Even over its sphere.)
        let (up, round) = (1.0 - (2.0 * f64::from(k) + 1.0) / 200.0, 2.399_963 * f64::from(k));
        let flat = (1.0 - up * up).sqrt();
        let way = [flat * round.cos(), up, flat * round.sin()];
        let narrow = |v: [f64; 3]| V3::new(v[0] as f32, v[1] as f32, v[2] as f32);
        let q = narrow([r * way[0], r * (way[1] - 1.0), r * way[2]]);
        let deep: Vec<f32> = (0..=240).map(|n| state.cratersHere(q, narrow(way), parts + 25.0 * (n as f32 - 120.0), 100.0, 7)).collect();
        most = deep.windows(2).map(|w| (w[1] - w[0]).abs()).fold(most, f32::max);
        apart = apart.max((deep[240] - deep[0]).abs());
    }
    println!("its craters up to {apart:.0} m apart from the one ground to the other, {most:.1} m at most in 25 m of height");
    assert!(apart > 1000.0 && most < 0.04 * apart, "{most:.1} m in one step of {apart:.0}");
}
