//! The pieces of land an eye sees, against those today's game drew in the views taken from it (`rust/worlds`, out of git: a-view-of-today.md).
#![allow(clippy::unwrap_used)]

use std::collections::HashSet;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::table::Id;
use today::Value;
use world::pieces::air_shade::AirShade;
use world::pieces::shade::{By, Shade};
use world::pieces::{Detail, Land, Quarter, Seen};
use world::worlds::{Eye, Placed, Which, World, Worlds};

fn reals(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}
/// A view: each of its uniforms by the first draw that has it; the quarters drawn, in their order.
fn view(name: &str) -> Option<(Value, Vec<Quarter>)> {
    let dir = format!("{}/../worlds/{name}", env!("CARGO_MANIFEST_DIR"));
    let told: Value = serde_json::from_str(&std::fs::read_to_string(format!("{dir}/frame.json")).ok()?).ok()?;
    let half = std::fs::read_to_string(format!("{dir}/card/view.txt")).ok()?;
    let many = half.lines().filter_map(|l| l.strip_prefix("half ")).map(|l| l.split(' ').nth(3).unwrap().parse::<usize>().unwrap()).max()?;
    let bytes = std::fs::read(format!("{dir}/card/pieces.bin")).ok()?;
    let all = bytes.chunks_exact(64).map(|c| core::array::from_fn(|k| f32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap())));
    Some((told, all.take(many).collect()))
}
fn uniform(v: &Value, name: &str) -> Vec<f64> {
    let draws = v["draws"].as_array().unwrap();
    reals(&draws.iter().find_map(|d| d["uniforms"].get(name)).unwrap()["v"])
}
/// What tells a quarter from all others: its depth, its piece's middle, which quarter it is.
fn whose(q: &Quarter) -> [i64; 5] {
    let near = |v: f32| (f64::from(v) * 2e6).round() as i64;
    [q[3] as i64 & 63, near(q[0]), near(q[1]), near(q[2]), q[7] as i64]
}

#[test]
fn the_pieces_seen_are_today_s() {
    let pool = Pool::for_this_computer();
    // (Today's land, without its mountains' ranges, 9b, i: what is held to today's game.)
    let mut worlds = Worlds::new(1, 128, pool.threads()).as_today(true);
    let mut tried = 0;
    for name in ["1km", "1500m", "2500m", "37km"] {
        let Some((told, today)) = view(name) else { continue };
        tried += 1;
        let id = worlds.ask(Which::gate(3000), Need::Ahead, &pool).unwrap();
        while !worlds.get(id).unwrap().ready() {
            worlds.beat(&[], &pool);
            std::thread::sleep(Duration::from_millis(1));
        }
        let three = |v: &[f64]| -> [f64; 3] { v.try_into().unwrap() };
        let (up, lift, axes) = (uniform(&told, "u_up"), uniform(&told, "u_lift"), uniform(&told, "u_eyeFrame"));
        let (see, terrain) = (uniform(&told, "u_see"), uniform(&told, "u_terrain"));
        let row = |r: usize| [see[r], see[4 + r], see[8 + r], see[12 + r]];
        let sides = [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)].map(|(axis, sign)| core::array::from_fn(|k| row(3)[k] + sign * row(axis)[k]));
        let high = lift[1] / up[1];
        let eye = Seen { up: three(&up), high, ground: terrain[0], axes: [0, 1, 2].map(|k| three(&axes[3 * k..3 * k + 3])), sides, pixel: 2.0 * 1.0264 / 2560.0 };
        let p = worlds.get(id).unwrap().placed().unwrap().clone();
        println!("{name}: sea {} and {}", terrain[1], p.globe.land[0]);
        let mut land = Land::new(&p, Detail { high: 1.0, ..Detail::default() });
        let on = Eye { at: p.globe.to_map(eye.up).map(|v| v * (1.0 + high / p.globe.radius)), high, reach: 4.2353 };
        let (from, mut beats, mut took) = (Instant::now(), 0u32, 0.0);
        loop {
            worlds.beat(&[(id, on)], &pool);
            let t = Instant::now();
            land.beat(&p, &worlds.get(id).unwrap().squares, &eye, f64::from(beats), 64);
            took += t.elapsed().as_secs_f64();
            worlds.also(id, &land.wanted);
            beats += 1;
            if land.waiting() == 0 {
                break;
            }
            assert!(from.elapsed() < Duration::from_secs(30), "{} pieces still wait, for {:?}", land.waiting(), &land.wanted[..land.wanted.len().min(4)]);
            std::thread::sleep(Duration::from_millis(1));
        }
        // (In the same order, each told by the same numbers but its slot and how far it has faded in.)
        for (k, (a, b)) in today.iter().zip(&land.quarters).enumerate() {
            let off = (0..15).filter(|k| *k != 11).map(|k| (a[k] - b[k]).abs() / a[k].abs().max(1.0)).fold(0.0, f32::max);
            assert!(whose(a) == whose(b) && off < 1e-5, "{name}: quarter {k}: {a:?} and {b:?}");
        }
        let (a, b): (HashSet<_>, HashSet<_>) = (today.iter().map(whose).collect(), land.quarters.iter().map(whose).collect());
        println!(
            "  {} quarters, today {}; {} of ours not today's, {} of today's not ours; {beats} beats, {:.2} ms each, {:.1} s",
            b.len(),
            a.len(),
            b.difference(&a).count(),
            a.difference(&b).count(),
            took * 1000.0 / f64::from(beats),
            from.elapsed().as_secs_f64()
        );
        assert!(a == b, "{name}");
    }
    println!("{tried} views");
}

/// Behind a loading screen: what is made is there at once in its own shape, its pages many a beat, and its shadow's pieces too, whatever the clock of who asks
/// for the shadow says (they were told by two clocks until 2026-12-23: its shadow's came as many seconds late as the one was behind the other).
#[test]
fn a_land_that_nobody_sees_comes_whole_at_once() {
    let drawn = comes_whole(500.0, [[1.0, 0.0, -1.0, 0.0], [-1.0, 0.0, -1.0, 0.0], [0.0, 1.0, -1.0, 0.0], [0.0, -1.0, -1.0, 0.0]], 40);
    assert!(drawn > 0, "none of it drawn");
}
/// From high up its pieces are finer, and more are seen: there are pages for all of them, the ground under the eye too (a page a quarter, it had none from
/// 12 km up until 2026-12-24).
#[test]
fn the_ground_seen_from_high_up_has_all_its_pages() {
    assert!(comes_whole(12_000.0, [[1.0, 0.0, -1.0, 0.0], [-1.0, 0.0, -1.0, 0.0], [0.0, 1.0, -1.0, 0.0], [0.0, -1.0, -1.0, 0.0]], 40) > 0, "none of it drawn");
}
/// With no land in sight there is nothing to wait for: an eye turned to the sky, from space and from over the mountains, waited for its shadow for ever (2026-12-23:
/// a game opened so stayed two minutes behind its loading screen).
#[test]
fn a_sky_alone_keeps_nobody_waiting() {
    let to_the_sky = [[1.0, 1.0, 0.0, 0.0], [-1.0, 1.0, 0.0, 0.0], [0.0, 1.0, 1.0, 0.0], [0.0, 1.0, -1.0, 0.0]];
    for high in [3_000_000.0, 20_000.0] {
        assert_eq!(comes_whole(high, to_the_sky, 20), 0, "some land in sight from {high} m");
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
        assert!(from.elapsed() < Duration::from_secs(40), "{}", land.told());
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
/// So high over the ground at its map's top, through those sides.
fn over(p: &Placed, high: f64, sides: [[f64; 4]; 4]) -> (Seen, Eye) {
    let ground = p.globe.land[0].max(0.0);
    let (up, axes) = ([0.0, 1.0, 0.0], [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    let eye = Seen { up, high: ground + high, ground, axes, sides, pixel: 1e-3 };
    let on = Eye { at: p.globe.to_map(up).map(|v| v * (1.0 + eye.high / p.globe.radius)), high: eye.high, reach: 4.2353 };
    (eye, on)
}
/// The beats of a land and its shadow, seen from so high through those sides, till nothing of them is waited for; how many quarters are drawn then.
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
        if land.waiting() == 0 && !(shade.owes && land.shade_comes()) {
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
            if land.waiting() == 0 && !(shade.owes && land.shade_comes()) {
                break;
            }
            assert!(from.elapsed() < Duration::from_secs(40), "{made} made: {}", land.told());
            std::thread::sleep(Duration::from_millis(1));
        }
        println!("{made} made: {}", land.told());
        assert!(made <= 1_024, "{made} made: {}", land.told());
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
    let bounds = Bounds::new(map);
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
