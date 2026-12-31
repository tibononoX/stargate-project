//! The pieces of land an eye sees, and those its shadow is drawn from: that they come, each once, and are let go.
#![allow(clippy::unwrap_used)]

use std::collections::HashSet;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::table::Id;
use world::pieces::air_shade::AirShade;
use world::pieces::shade::{By, Shade};
use world::pieces::{Detail, Land, Quarter, Seen};
use world::worlds::{Eye, Placed, Which, World, Worlds};

/// What tells a quarter from all others: its depth, its piece's middle, which quarter it is.
fn whose(q: &Quarter) -> [i64; 5] {
    let near = |v: f32| (f64::from(v) * 2e6).round() as i64;
    [q[3] as i64 & 63, near(q[0]), near(q[1]), near(q[2]), q[7] as i64]
}

/// Behind a loading screen: what is made is there at once in its own shape, its pages many a beat, and its shadow's pieces too, whatever the clock of who asks
/// for the shadow says (they were told by two clocks until 2026-12-23: its shadow's came as many seconds late as the one was behind the other).
#[test]
fn a_land_that_nobody_sees_comes_whole_at_once() {
    let drawn = comes_whole(500.0, [[1.0, 0.0, -1.0, 0.0], [-1.0, 0.0, -1.0, 0.0], [0.0, 1.0, -1.0, 0.0], [0.0, -1.0, -1.0, 0.0]], 120);
    assert!(drawn > 0, "none of it drawn");
}
/// From high up its pieces are finer, and more are seen: there are pages for all of them, the ground under the eye too (a page a quarter, it had none from
/// 12 km up until 2026-12-24).
#[test]
fn the_ground_seen_from_high_up_has_all_its_pages() {
    // (And from 40 and 60 km, where over half of the land read a coarser page than its own: ticket 109.)
    for high in [12_000.0, 40_000.0, 60_000.0] {
        assert!(comes_whole(high, [[1.0, 0.0, -1.0, 0.0], [-1.0, 0.0, -1.0, 0.0], [0.0, 1.0, -1.0, 0.0], [0.0, -1.0, -1.0, 0.0]], 120) > 0, "none of it drawn");
    }
}
/// While some of what is seen has not come, or still turns into its own shape, walls hang from its edges; once all has, none
/// (ticket 162: black cracks across a moon just turned to).
#[test]
fn walls_hang_from_its_edges_till_all_has_come() {
    let pool = Pool::for_this_computer();
    let (mut worlds, id, p) = opened(&pool);
    let (eye, on) = over(&p, 25_000.0, [[1.0, 0.0, -1.0, 0.0], [-1.0, 0.0, -1.0, 0.0], [0.0, 1.0, -1.0, 0.0], [0.0, -1.0, -1.0, 0.0]]);
    let (mut land, from, mut now, mut hung) = (Land::new(&p, Detail::default()), Instant::now(), 100.0, 0);
    loop {
        worlds.beat(&[(id, on)], &pool);
        now += 1.0 / 60.0;
        land.beat(&p, &worlds.get(id).unwrap().squares, &eye, now, 4);
        worlds.also(id, &land.wanted);
        let turns = land.quarters.iter().any(|q| q[11] < 1.0);
        assert!(land.hung > 0.0 || !turns, "one turns into its own shape with no wall by it");
        hung += u32::from(land.hung > 0.0 && !land.quarters.is_empty());
        // (A piece may count as turning for a beat more than its share here tells, a number half as long: its walls gone too, or never.)
        if land.waiting() == 0 && !turns && land.hung == 0.0 {
            break;
        }
        assert!(from.elapsed() < Duration::from_secs(60), "walls of {} m, {}", land.hung, land.told());
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(hung > 10, "{hung} beats with walls");
}
/// With no land in sight there is nothing to wait for: an eye turned to the sky, from space and from over the mountains, waited for its shadow for ever (2026-12-23:
/// a game opened so stayed two minutes behind its loading screen).
#[test]
fn a_sky_alone_keeps_nobody_waiting() {
    let to_the_sky = [[1.0, 1.0, 0.0, 0.0], [-1.0, 1.0, 0.0, 0.0], [0.0, 1.0, 1.0, 0.0], [0.0, 1.0, -1.0, 0.0]];
    for high in [3_000_000.0, 20_000.0] {
        assert_eq!(comes_whole(high, to_the_sky, 120), 0, "some land in sight from {high} m");
    }
}
/// A picture's land, made again from nothing for its eye at a share of its detail: the same whatever was seen before, its shadow too, which from high up took the finer
/// pieces another eye had left (the new light's views, 2026-12-24).
#[test]
fn a_land_made_again_is_the_same_whatever_was_seen_before() {
    let pool = Pool::for_this_computer();
    let (mut worlds, id, p) = opened(&pool);
    let down = [[1.0, 0.0, -1.0, 0.0], [-1.0, 0.0, -1.0, 0.0], [0.0, 1.0, -1.0, 0.0], [0.0, -1.0, -1.0, 0.0]];
    let mut drawn = |before: Option<f64>| {
        let (mut land, mut now) = (Land::new(&p, Detail::default()), 100.0);
        land.hurried = true;
        let mut shade = Shade::default();
        for high in before.into_iter().chain([40_000.0]) {
            let (eye, on) = over(&p, high, down);
            land.hold_share(Some(0.5));
            land.afresh();
            shade = Shade::default();
            let from = Instant::now();
            loop {
                worlds.beat(&[(id, on)], &pool);
                now += 1.0 / 60.0;
                land.beat(&p, &worlds.get(id).unwrap().squares, &eye, now, 16);
                shade.beat(&mut land, &p, &eye, &By { sun: [0.6, 0.6, 0.529], bright: 1.0, pixel: 1.0, now });
                worlds.also(id, &land.wanted);
                if land.waiting() == 0 && !shade.owes && land.all_there() {
                    break;
                }
                assert!(from.elapsed() < Duration::from_secs(40), "from {high} m: {}", land.told());
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        assert_eq!(land.share(), 0.5);
        [&land.quarters, &shade.quarters].map(|q| q.iter().map(whose).collect::<HashSet<_>>())
    };
    let alone = drawn(None);
    assert!(alone.iter().all(|q| !q.is_empty()) && drawn(Some(3_000.0)) == alone);
}
/// The far air's shade is of the land as it came: once nothing of it is owed, all its pieces are in their own shape, none left as it was while it turned from its
/// parent's, and it is drawn no more while nothing moves; and it is drawn at once by a scene that had none.
#[test]
fn the_far_air_s_shade_is_of_the_land_as_it_came() {
    let pool = Pool::for_this_computer();
    let (mut worlds, id, p) = opened(&pool);
    let (eye, on) = over(&p, 8_000.0, [[1.0, 0.0, -1.0, 0.0], [-1.0, 0.0, -1.0, 0.0], [0.0, 1.0, -1.0, 0.0], [0.0, -1.0, -1.0, 0.0]]);
    let (mut land, mut air, star) = (Land::new(&p, Detail::default()), AirShade::default(), [0.9, 0.3, 0.316]);
    air.on = true;
    let (from, mut now, mut drawn, mut last) = (Instant::now(), 100.0, 0, Vec::new());
    loop {
        worlds.beat(&[(id, on)], &pool);
        now += 1.0 / 60.0;
        land.beat(&p, &worlds.get(id).unwrap().squares, &eye, now, 16);
        air.beat(&mut land, &p, &eye, (star, true, now));
        if air.draws {
            (drawn, last) = (drawn + 1, air.quarters.clone());
        }
        worlds.also(id, &land.wanted);
        if land.waiting() == 0 && land.all_there() && !air.owes {
            break;
        }
        assert!(from.elapsed() < Duration::from_secs(120), "{}", land.told());
        std::thread::sleep(Duration::from_millis(1));
    }
    println!("drawn {drawn} times in {:.1} s of it, {} quarters", now - 100.0, last.len());
    assert!(!last.is_empty() && last.iter().all(|q| q[11] == 1.0), "one is as it was while it came");
    assert!(f64::from(drawn) < 4.0 * (now - 100.0) + 2.0, "drawn {drawn} times");
    for _ in 0..90 {
        now += 1.0 / 60.0;
        land.beat(&p, &worlds.get(id).unwrap().squares, &eye, now, 16);
        let (_, shows) = air.beat(&mut land, &p, &eye, (star, true, now));
        assert!(!air.draws && shows == 1.0, "drawn again, nothing moved");
    }
    air.on = false;
    assert_eq!(air.beat(&mut land, &p, &eye, (star, true, now)).1, 0.0);
    air.on = true;
    air.beat(&mut land, &p, &eye, (star, true, now));
    assert!(air.draws && air.quarters.len() == last.len(), "a scene that had none is given it at once");
}
fn opened(pool: &Pool) -> (Worlds, Id<World>, std::sync::Arc<Placed>) {
    opened_of(3000, pool)
}
fn opened_of(seed: u32, pool: &Pool) -> (Worlds, Id<World>, std::sync::Arc<Placed>) {
    let mut worlds = Worlds::new(1, 128, pool.threads());
    let id = worlds.ask(Which::gate(seed), Need::Ahead, pool).unwrap();
    while !worlds.get(id).unwrap().ready() {
        worlds.beat(&[], pool);
        std::thread::sleep(Duration::from_millis(1));
    }
    let p = worlds.get(id).unwrap().placed().unwrap().clone();
    (worlds, id, p)
}
/// By world 7's gate its land takes nearly all the room there is: whichever way one looks, its shadow comes to an end with what there is
/// (ticket 213: some of it was lacked for ever, and drawn again four times a second).
#[test]
fn a_shadow_is_whole_whichever_way_one_looks() {
    let pool = Pool::for_this_computer();
    let (mut worlds, id, p) = opened_of(7, &pool);
    let chart = world::moment::Chart::default();
    let up = [0.0, 1.0, 0.0];
    let ground = p.high(up);
    let axes = chart.frame(up);
    let (mut now, from, mut never) = (100.0, Instant::now(), 0);
    for sun in [[0.42, 0.561, -0.713], [-0.6, 0.6, 0.529], [0.8, 0.2, 0.566]] {
        let (mut land, mut shade) = (Land::new(&p, Detail::default()), Shade::default());
        for k in 0..12 {
            let (s, c) = (f64::from(k) * std::f64::consts::TAU / 12.0).sin_cos();
            // (Turned about its own up: right and back.)
            let axes = [core::array::from_fn(|n| c * axes[0][n] - s * axes[2][n]), axes[1], core::array::from_fn(|n| s * axes[0][n] + c * axes[2][n])];
            let sides = [[1.0, 0.0, -1.03, 0.0], [-1.0, 0.0, -1.03, 0.0], [0.0, 1.0, -0.58, 0.0], [0.0, -1.0, -0.58, 0.0]];
            let eye = Seen { up, high: ground + 1.7, ground, axes, sides, pixel: 1e-3 };
            let on = Eye { at: p.globe.to_map(up).map(|v| v * (1.0 + eye.high / p.globe.radius)), high: eye.high, reach: 4.2353 };
            let (mut began, mut beats) = (now, 0);
            let sun = [c * sun[0] - s * sun[2], sun[1], s * sun[0] + c * sun[2]];
            while beats < 3 || land.waiting() > 0 || shade.owes {
                worlds.beat(&[(id, on)], &pool);
                now += 1.0 / 60.0;
                land.beat(&p, &worlds.get(id).unwrap().squares, &eye, now, 16);
                shade.beat(&mut land, &p, &eye, &By { sun, bright: 1.0, pixel: 1.0, now });
                worlds.also(id, &land.wanted);
                beats += 1;
                // (Its squares are made on their own time, all else by its beats: so long after the last of what is in sight.)
                if land.waiting() > 0 {
                    began = now;
                    std::thread::sleep(Duration::from_millis(1));
                } else if now - began > 20.0 {
                    never += 1;
                    break;
                }
                assert!(from.elapsed() < Duration::from_secs(120), "{}", land.told());
            }
            println!("sun {:.1}, heading {k}: {:.1} s, {}, {}", sun[1], now - began, if shade.owes { "never" } else { "whole" }, land.told());
        }
    }
    assert!(never == 0, "{never} of 36 never whole");
}
/// So high over the ground at its map's top, through those sides.
fn over(p: &Placed, high: f64, sides: [[f64; 4]; 4]) -> (Seen, Eye) {
    let ground = p.globe.land[0].max(0.0);
    let (up, axes) = ([0.0, 1.0, 0.0], [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    let eye = Seen { up, high: ground + high, ground, axes, sides, pixel: 1e-3 };
    let on = Eye { at: p.globe.to_map(up).map(|v| v * (1.0 + eye.high / p.globe.radius)), high: eye.high, reach: 4.2353 };
    (eye, on)
}
/// The beats of a land and its shadow, seen from so high through those sides, till nothing of them is waited for; how many quarters are drawn then.
/// `most` seconds are for a wait that has no end alone: some 3 s by itself, up to 31 beside the nine other tests here (2026-12-31).
/// What makes them comes after 30 beats, as a page's programs do: nothing is asked for before, all of it after (flat white ground, 2026-12-23).
fn comes_whole(high: f64, sides: [[f64; 4]; 4], most: u64) -> usize {
    let pool = Pool::for_this_computer();
    let (mut worlds, id, p) = opened(&pool);
    let (eye, on) = over(&p, high, sides);
    let (mut land, mut shade) = (Land::new(&p, Detail::default()), Shade::default());
    land.hurried = true;
    let (from, mut beats, mut asked) = (Instant::now(), 0u32, 0);
    loop {
        worlds.beat(&[(id, on)], &pool);
        let now = 100.0 + f64::from(beats) / 60.0;
        land.lacks = beats < 30;
        land.beat(&p, &worlds.get(id).unwrap().squares, &eye, now, 16);
        // (Its own clock, a minute and a half behind.)
        shade.beat(&mut land, &p, &eye, &By { sun: [0.6, 0.6, 0.529], bright: 1.0, pixel: 1.0, now: now - 90.0 });
        assert!(land.quarters.iter().all(|q| q[11] == 1.0), "one still comes from its parent's shape");
        asked += land.making.len() + land.paging.len();
        assert!(!land.lacks || (asked == 0 && !shade.draws), "asked for before it can be made");
        worlds.also(id, &land.wanted);
        beats += 1;
        if land.waiting() == 0 && !shade.owes {
            println!("from {high} m: whole after {:.1} s, {beats} beats, {asked} asked for; a world of {:.0} km", from.elapsed().as_secs_f64(), p.globe.radius / 1000.0);
            break;
        }
        assert!(from.elapsed() < Duration::from_secs(most), "from {high} m: {} pieces wait, its shadow {}; {:?}", land.waiting(), shade.owes, land.paged());
        std::thread::sleep(Duration::from_millis(1));
    }
    // (Every piece down to a depth reads its own page, told over its own mesh: none a coarser one's, none without.)
    let of = |has: bool| land.quarters[..land.fine].iter().zip(&land.pages_of).filter(move |(_, [own, _])| (own & 0x8000 != 0) == has).map(|(q, _)| q[3] as u32 & 63);
    let (deepest, first) = (of(true).max(), of(false).min());
    assert!(deepest.zip(first).is_none_or(|(with, without)| with < without), "from {high} m: pages down to depth {deepest:?}, none at {first:?}; {:?}", land.paged());
    assert!(land.come().0 <= asked, "{} held as made, {asked} asked for", land.come().0);
    // (Its beat once all is there: the quickest twenty in a row of ten times twenty, whatever else the computer does.)
    let mut quickest = f64::INFINITY;
    for of in 0..10 {
        let from_here = Instant::now();
        for k in 0..20 {
            land.beat(&p, &worlds.get(id).unwrap().squares, &eye, 1000.0 + f64::from(20 * of + k) / 60.0, 16);
        }
        quickest = quickest.min(from_here.elapsed().as_secs_f64() * 1e6 / 20.0);
    }
    println!("{quickest:.0} µs a beat, all there");
    println!("{beats} beats, {} quarters, {} in its shadow, {:?}, {:.1} s", land.quarters.len(), shade.quarters.len(), land.paged(), from.elapsed().as_secs_f64());
    land.quarters.len()
}
/// Where room is short no piece is made twice: what its shadow goes through to come to its own was let go between two of its pictures, then made again in the place of
/// what had just been made (world 59, the sun halfway up: 8,088 made to hold 1,019, 2026-12-25).
#[test]
fn a_land_short_of_room_makes_each_piece_once() {
    let pool = Pool::for_this_computer();
    let (mut worlds, id, p) = opened_of(59, &pool);
    let (mut eye, on) = over(&p, 1.7, [[1.0, 0.0, -1.03, 0.0], [-1.0, 0.0, -1.03, 0.0], [0.0, 1.0, -0.58, 0.0], [0.0, -1.0, -0.58, 0.0]]);
    eye.axes = [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]];
    let half = 0.5f64.sqrt();
    for round in [1.0, -1.0] {
        let (mut land, mut shade) = (Land::new(&p, Detail::default()), Shade::default());
        land.hurried = true;
        let (from, mut now, mut made) = (Instant::now(), 100.0, 0);
        loop {
            worlds.beat(&[(id, on)], &pool);
            now += 1.0 / 60.0;
            land.beat(&p, &worlds.get(id).unwrap().squares, &eye, now, 16);
            shade.beat(&mut land, &p, &eye, &By { sun: [half * round, half, 0.0], bright: 1.0, pixel: 1.0, now });
            made += land.making.len();
            worlds.also(id, &land.wanted);
            if land.waiting() == 0 && !shade.owes {
                break;
            }
            assert!(from.elapsed() < Duration::from_secs(40), "{made} made: {}", land.told());
            std::thread::sleep(Duration::from_millis(1));
        }
        println!("{made} made: {}", land.told());
        assert!(made <= 1_024, "{made} made: {}", land.told());
    }
}

/// One land gone over from place to place far apart comes whole at each, whatever the places before left it holding (ticket 172: after a heath a tundra never
/// did, some of its pieces waited for with all its room taken).
#[test]
fn a_land_comes_whole_at_each_place_far_apart() {
    let pool = Pool::for_this_computer();
    let (mut worlds, id, p) = opened_of(3000, &pool);
    let (mut land, mut shade) = (Land::new(&p, Detail::default()), Shade::default());
    let chart = world::moment::Chart::default();
    let mut now = 100.0;
    for [latitude, longitude] in [[-46.8864, 2.5948], [-44.9104, 107.6414], [5.0829, 29.9374], [0.1146, -33.4844], [-44.9104, 107.6414]] {
        let up = p.globe.from_map(world::other_world::way_on_planet(3000, latitude, longitude));
        let ground = p.high(up);
        let sides = [[1.0, 0.0, -1.03, 0.0], [-1.0, 0.0, -1.03, 0.0], [0.0, 1.0, -0.58, 0.0], [0.0, -1.0, -0.58, 0.0]];
        let eye = Seen { up, high: ground + 1.7, ground, axes: chart.frame(up), sides, pixel: 1e-3 };
        let on = Eye { at: p.globe.to_map(up).map(|v| v * (1.0 + eye.high / p.globe.radius)), high: eye.high, reach: 4.2353 };
        let (from, mut made, mut beats) = (Instant::now(), 0, 0);
        loop {
            worlds.beat(&[(id, on)], &pool);
            now += 1.0 / 60.0;
            land.beat(&p, &worlds.get(id).unwrap().squares, &eye, now, 16);
            shade.beat(&mut land, &p, &eye, &By { sun: [0.6, 0.6, 0.529], bright: 1.0, pixel: 1.0, now });
            (made, beats) = (made + land.making.len(), beats + 1);
            worlds.also(id, &land.wanted);
            if beats > 2 && land.waiting() == 0 && !shade.owes {
                break;
            }
            assert!(from.elapsed() < Duration::from_secs(90), "at {latitude}, {longitude}: {made} made: {}; {} wait, {} squares wanted", land.told(), land.waiting(), land.wanted.len());
            std::thread::sleep(Duration::from_millis(1));
        }
        println!("{latitude}, {longitude}: {:.1} s, {beats} beats, {made} made: {}", from.elapsed().as_secs_f64(), land.told());
        // (Its shadow has all it asks for, room or not: drawn again four times a second for ever else, ticket 130.)
        assert!(land.all_there() && !shade.owes, "at {latitude}, {longitude}, its shadow: {}", land.told());
    }
}

/// Who flies higher over the land round one than something is drawn to is told it sees none of it: that land's highest is never under any of it, asked of
/// the map anywhere within reach, by a face's edges and corners too.
#[test]
fn the_highest_land_round_a_place_is_no_less_than_any_of_it() {
    use world::map::ways::{CHANNELS, way_face};
    use world::pieces::bounds::Bounds;
    let pool = Pool::for_this_computer();
    let (_, _, p) = opened(&pool);
    let (map, radius) = (&p.mapped.map, p.globe.radius);
    let bounds = Bounds::new(&p);
    let unit = |v: [f64; 3]| v.map(|c| c / v.iter().map(|c| c * c).sum::<f64>().sqrt());
    let height = |d: [f64; 3]| {
        let ((face, s, t), size) = (way_face(d), map.size);
        let of = |c: f64| ((c * size as f64) as usize).min(size - 1);
        f64::from(map.cells[CHANNELS * ((face * size + of(t)) * size + of(s))])
    };
    let (mut looser, mut asked) = (0.0f64, 0);
    for k in 0..400 {
        // (Ways all over the globe; one in four by a corner of its cube.)
        let (y, turn) = (1.0 - (f64::from(k) + 0.5) / 200.0, 2.399963 * f64::from(k));
        let round = (1.0 - y * y).sqrt();
        let q = if k % 4 == 0 { unit([1.0, 1.0 + 0.001 * f64::from(k), 1.0]) } else { [round * turn.cos(), y, round * turn.sin()] };
        let side = unit([q[1], -q[0], 0.0]);
        let other = [q[1] * side[2] - q[2] * side[1], q[2] * side[0] - q[0] * side[2], q[0] * side[1] - q[1] * side[0]];
        for reach in [300.0, 8000.0, 60_000.0] {
            let highest = bounds.highest_round(q, reach, radius);
            for n in 0..60 {
                let (far, a) = (reach / radius * (f64::from(n) / 60.0).sqrt(), 2.399963 * f64::from(n));
                let d = unit(core::array::from_fn(|c| q[c] + far * (a.cos() * side[c] + a.sin() * other[c])));
                assert!(height(d) <= highest, "{:.0} m high within {reach} m of {q:?}, told {highest:.0}", height(d));
                (looser, asked) = (looser.max(highest - height(q)), asked + 1);
            }
        }
    }
    println!("{asked} asked; up to {looser:.0} m over the land under one");
}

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
