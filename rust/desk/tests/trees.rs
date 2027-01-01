//! The trees of world 3000 by its gate as whoever walks meets them.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use common::shared::on_3000;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use sim::beat::Asked;
use world::map::ways::{cell_around, face_way};
use world::numbers::covers::{Cover, covers_of};
use world::patch::stand::Cell;
use world::patch::trees::BORDER;
use world::woods::{Standing, Woods};
use world::worlds::Which;

/// Run at the ancient tree nearest the gate of world 3000, he stops at its trunk as it is drawn, not inside it: its post is its model's trunk at its
/// foot (`forms::mesh::tree::made`), which today's numbers had at half that (the owner, 2026-12-22: "some bigger trees have collision issues";
/// video 5, 0:09, 0:16).
#[test]
fn he_stops_at_an_ancient_trunk_as_it_is_drawn() {
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), ..From::default() };
    on_3000(from, [320, 180], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        f.step(&Asked { walks: true, ..Asked::default() });
        f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
        // (The ancient one nearest him, where the game stands it, and its trunk at its foot as its model is grown.)
        let (place, chart) = (f.over.place().clone(), f.over.under.chart);
        let mut woods = world::woods::Woods::default();
        assert!(woods.hold(&place, f.at.up, 80.0, 9), "its woods");
        let feet = f.walking.feet().expect("on foot");
        let ancient = |t: &&world::woods::Standing| t.tree % world::woods::AGES == 4;
        let away = |t: &world::woods::Standing| {
            let [x, z] = t.on(&place, &chart).0;
            (x - feet[0]).hypot(z - feet[2])
        };
        let tree = *woods.standing().filter(ancient).min_by(|a, b| away(a).total_cmp(&away(b))).expect("an ancient tree near the gate");
        let trees = place.mapped.trees().expect("its trees");
        let k = trees.species.iter().position(|(kind, _)| *kind as usize == tree.tree / world::woods::AGES).expect("its species");
        let drawn = forms::mesh::tree::made(&trees.wholes[k], 0, forms::age::Age::Ancient).foot * tree.shape()[2] * tree.size;
        let [tx, tz] = tree.on(&place, &chart).0;
        println!(
            "an ancient tree {:.1} m off, its trunk drawn {drawn:.3} m thick at its foot, today's number {:.3}",
            away(&tree),
            world::woods::trunk_of(&trees.foot, tree.tree) * tree.size
        );
        // (Run at it, turned to its middle every beat, till he stops: as long as it is off, wherever the climate has it stand, and two seconds more.)
        let beats = (away(&tree) / 4.0 * 120.0) as u32 + 240;
        let mut nearest = f64::INFINITY;
        for _ in 0..beats {
            let [x, _, z] = f.walking.feet().expect("on foot");
            nearest = nearest.min((x - tx).hypot(z - tz));
            f.step(&Asked { walks: true, foot: [0.0, -1.0], yaw: (-(tx - x)).atan2(-(tz - z)), pace: 2, ..Asked::default() });
            f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
        }
        // (Then still: pushed clear of what he ran into.)
        for _ in 0..120 {
            f.step(&Asked { walks: true, ..Asked::default() });
            f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
        }
        let [x, _, z] = f.walking.feet().expect("on foot");
        let (stood, want) = ((x - tx).hypot(z - tz), drawn + sim::foot::RADIUS);
        println!("he came within {nearest:.3} m of its middle, and stood {stood:.3} m from it; its trunk and he {want:.3} m");
        assert!(
            stood > want - 0.03 && stood < want + 0.3 && nearest > want - 0.2,
            "stopped at its trunk as drawn: {stood:.3} m from its middle, {nearest:.3} at the nearest, {want:.3} wanted"
        );
    });
}

/// Its map's woods, each of one cover with all round it: the coldest and the one of a middling warmth, their latitudes and their longitudes, degrees.
fn woods_apart(f: &Flown) -> [[f64; 2]; 2] {
    let m = &f.over.place().mapped;
    let (covers, n) = (covers_of(&m.map), m.map.size);
    let whole = |c: &usize| {
        let (face, j, i) = (c / (n * n), (c / n % n) as i32, (c % n) as i32);
        covers[*c].is_some_and(|q| Cover::Map(q).wooded() >= 1.0) && (-1..=1).all(|a| (-1..=1).all(|b| covers[cell_around(face, i + a, j + b, n)] == covers[*c]))
    };
    let mut woods: Vec<usize> = (0..covers.len()).filter(whole).collect();
    woods.sort_by(|a, b| m.map.cells[a * 4 + 1].total_cmp(&m.map.cells[b * 4 + 1]));
    [0, woods.len() / 2].map(|k| {
        let c = woods[k];
        let way = face_way(c / (n * n), ((c % n) as f64 + 0.5) / n as f64, ((c / n % n) as f64 + 0.5) / n as f64);
        let on = world::other_world::lat_lon_on_planet(m.facts.seed, way).map(f64::to_degrees);
        println!("of {} woods, {:?}, {:.1} °C, at {on:?}", woods.len(), covers[c], m.map.cells[c * 4 + 1]);
        on
    })
}

/// What would grow in a far tile's cells is the same by the card as by the processor, which has the near ones: a tree here and there on the edge of a rule is
/// another or is not there (`draw::sprouts`), few enough that none is seen to change as one comes near. By the gate, a jungle; in its coldest wood; in one between.
#[test]
fn the_card_s_far_trees_are_the_processor_s() {
    let from = |on| From { hour: Some(14.0), now: Some(1_765_000_000_000.0), on, ..From::default() };
    on_3000(from(None), [320, 180], move |card, pool, f, scene| {
        let (mut stand, mut apart) = (0, 0);
        let [cold, mild] = woods_apart(f).map(Some);
        for on in [None, cold, mild] {
            if on.is_some() {
                f.begun_as(&from(on), card, scene);
            }
            f.settled(card, pool, scene).expect("settled");
            let p = f.over.place().clone();
            assert!(scene.sprouts_able(), "its program is not there");
            let (mut tiles, mut by) = (Vec::new(), world::grown::Grower::default());
            Woods::round(&p, f.at.up, 6000.0, &mut tiles);
            // (Near and far alike.)
            let tiles: Vec<_> = tiles.iter().step_by(tiles.len() / 12).copied().collect();
            let (mut here, mut cells, mut bits, mut other, mut away, mut low) = (0, 0, 0, 0, 0, 0.0f64);
            for (k, t) in tiles.iter().enumerate() {
                by.tell(&p, *t);
                assert!(scene.sprout((&card.device, &card.queue), k as u64, by.told()), "{t:?}: its land is not on the card");
                scene.sprouts_worked((&card.device, &card.queue), 1);
                card.device.poll(wgpu::PollType::wait_indefinitely()).expect("worked out");
                let told: Vec<Cell> = scene.sprouts.take(k as u64, |c| c.expect("the card's").iter().map(|c| Cell::from(*c)).collect()).expect("there");
                assert!(!scene.sprouts.asked(k as u64), "taken once");
                let mut own = Vec::new();
                assert!(by.trees(&p, *t, BORDER, &mut own), "its land");
                assert_eq!(told.len(), own.len());
                let both = || told.iter().zip(&own).filter(|(a, b)| a.w != 0 || b.w != 0);
                cells += both().count();
                bits += both().filter(|(a, b)| a != b).count();
                other += both().filter(|(a, b)| a.w == 0 || b.w == 0 || (a.z >> 7, a.x) != (b.z >> 7, b.x)).count();
                // (Then those that stand, none crowding another.)
                let (mut a, mut b) = (Vec::new(), Vec::new());
                assert!(by.make_of(&p, *t, &told, &mut a) && by.make_of(&p, *t, &own, &mut b));
                let [a, b] = [a, b].map(|v| v.iter().map(|c| Standing::of(c, *t)).collect::<Vec<_>>());
                here += b.len();
                let same = |s: &Standing, of: &[Standing]| of.iter().find(|o| o.cell == s.cell && o.tree == s.tree).map(|o| (o.foot - s.foot).abs());
                away += a.iter().filter(|s| same(s, &b).is_none()).count() + b.iter().filter(|s| same(s, &a).is_none()).count();
                low = a.iter().filter_map(|s| same(s, &b)).fold(low, f64::max);
            }
            println!(
                "{on:?}, {} tiles: where something would grow, {cells} cells, {bits} are not the processor's to the bit, {other} of another kind or place; of {here} trees that stand {away} are another or not there, the others' feet {:.3} mm apart at the most",
                tiles.len(),
                1000.0 * low
            );
            assert!(here > 500, "no wood to hold one against the other");
            assert!(low < 0.05, "{low} m");
            (stand, apart) = (stand + here, apart + away);
        }
        assert!(stand > 1000 && apart * 200 < stand, "{apart} of {stand}");
    });
}

/// From high up no tree near is made, wherever the eye goes over the land; low again, those round it are.
#[test]
fn no_tree_near_is_made_from_high_up() {
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), ..From::default() };
    on_3000(from, [320, 180], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        let start = f.at;
        let tiles = |f: &Flown| f.forest().tiles().map(|t| (t.0.face, t.0.i, t.0.j)).collect::<Vec<_>>();
        let held = tiles(f);
        assert!(!held.is_empty(), "none by its gate");
        let over = |f: &mut Flown, high: f64, k: u32| {
            let r = f.over.radius();
            f.at = start;
            f.at.up = f.over.under.chart.way([600.0 * f64::from(k), 0.0], r);
            f.at.y = start.y + high;
        };
        for k in 1..=40 {
            over(f, 60_000.0, k);
            f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(!f.forest().waits_near() && tiles(f) == held, "asked for from 60 km up");
        over(f, 60.0, 3);
        for _ in 0..400 {
            f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(tiles(f).iter().any(|t| !held.contains(t)), "none made 60 m up");
    });
}

/// The shadows of what stands switched off (the Ascended Editor's Light and layers) stay off beat after beat, the sun's maps neither drawn nor
/// read, though each beat sets their switch again; on again, they are drawn and read.
#[test]
fn the_shadows_stay_off_across_beats() {
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), ..From::default() };
    on_3000(from, [320, 180], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
        assert!(f.moment.frame.u_shaded >= 1.0, "read in the game");
        f.shadows = false;
        for k in 0..20 {
            f.step(&Asked { yaw: 0.05 * f64::from(k), ..Asked::default() });
            f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
            assert!(f.moment.frame.u_shaded == 0.0 && f.over.suns.draws.iter().all(Option::is_none), "beat {k}: none drawn nor read");
        }
        f.shadows = true;
        f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
        assert!(f.moment.frame.u_shaded >= 1.0, "read again");
    });
}

/// Where one stands 15 m from the grown bamboo nearest to where one is, its latitude and its longitude, degrees.
fn a_grown_grove(f: &mut Flown) -> [f64; 2] {
    let (place, chart) = (f.over.place().clone(), f.over.under.chart);
    let mut woods = world::woods::Woods::default();
    let grown = |t: &&world::woods::Standing| t.tree / world::woods::AGES == world::numbers::kinds::Kind::Bamboo as usize && t.tree % world::woods::AGES == 2;
    for reach in [100.0, 300.0, 1000.0, 2500.0] {
        assert!(woods.hold(&place, f.at.up, reach, usize::MAX), "its woods");
        let off = |t: &world::woods::Standing| t.on(&place, &chart).0;
        if let Some([x, z]) = woods.standing().filter(grown).map(off).min_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1]))) {
            f.at.up = chart.way([x + 15.0, z], place.globe.radius);
            let on = desk::spot::Spot::of(f).on;
            println!("a grown grove {x:.0}, {z:.0} m from where one stood: 15 m from it is {on:?}");
            return on;
        }
    }
    panic!("no grown bamboo within 2.5 km")
}

/// In a grove of world 35's bamboo (the plant maker's slice 3): each culm a post of its own where it comes up, as its model has it, turned and sized as
/// it stands, none in the grove's empty middle; run at one, he stops at it; run between two, he goes through.
#[test]
fn a_grove_s_culms_stop_him_one_by_one() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    // (A grown grove wherever the climate has one now, looked for from where one stood; then he stands 15 m from it.)
    let at = |on| From { place: [0.0, 0.0, 1.7, 0.0, 0.0], on: Some(on), hour: Some(18.0), now: Some(1_766_332_504_044.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(35), &at([15.5701655, -76.8719615]), ([320, 180], common::PLAIN), trust).expect("a world");
    let on = a_grown_grove(&mut f);
    f.begun_as(&at(on), &card, &mut scene);
    f.settled(&card, &pool, &mut scene).expect("settled");
    f.step(&Asked { walks: true, ..Asked::default() });
    f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    let (place, chart) = (f.over.place().clone(), f.over.under.chart);
    let trees = place.mapped.trees().expect("its trees");
    let k = trees.species.iter().position(|(kind, _)| *kind == world::numbers::kinds::Kind::Bamboo).expect("its bamboo");
    let mut woods = world::woods::Woods::default();
    assert!(woods.hold(&place, f.at.up, 60.0, 9), "its woods");
    let him = f.walking.feet().expect("on foot");
    let off = |t: &world::woods::Standing| {
        let [x, z] = t.on(&place, &chart).0;
        (x - him[0]).hypot(z - him[2])
    };
    let bamboo = |t: &&world::woods::Standing| t.tree / world::woods::AGES == world::numbers::kinds::Kind::Bamboo as usize && t.tree % world::woods::AGES == 2;
    let tree = *woods.standing().filter(bamboo).min_by(|a, b| off(a).total_cmp(&off(b))).expect("a grown grove near");
    let made = forms::mesh::tree::made_in(&trees.wholes[k], 0, forms::age::Age::Grown, trees.world.gravity);
    let [tx, tz] = tree.on(&place, &chart).0;
    let culms: Vec<[f64; 3]> = made.feet.iter().map(|[x, z, r]| (tree.stood([*x, 0.0, *z]), r * tree.shape()[2] * tree.size)).map(|([x, _, z], r)| [tx + x, tz + z, r]).collect();
    let mut posts = Vec::new();
    f.forest().trunks(&place, &chart, [tx, tz], 6.0, |x, z, r, _| posts.push([x, z, r]));
    println!("a grove {:.1} m off, {} culms, {} posts within 6 m of its middle", off(&tree), culms.len(), posts.len());
    // (A clump's are many, a grove's come up one by one, each a tree of its own: which it is hangs on what the climate gives it.)
    assert!(!culms.is_empty(), "no culm");
    for c in &culms {
        assert!(posts.iter().any(|p| (0..3).all(|k| (p[k] - c[k]).abs() < 1e-3)), "no post at the culm {c:?}: {posts:?}");
    }
    assert!(posts.iter().all(|p| p[2] < 0.3), "one post for the whole grove: {posts:?}");

    // (The culm farthest from every other post, so that nothing else stops him; run at till he has come no nearer for half a second.)
    let clear = |c: &[f64; 3]| posts.iter().filter(|p| (p[0] - c[0]).hypot(p[1] - c[1]) > 1e-3).map(|p| (p[0] - c[0]).hypot(p[1] - c[1])).fold(f64::INFINITY, f64::min);
    let culm = *culms.iter().max_by(|a, b| clear(a).total_cmp(&clear(b))).expect("culms");
    let (mut nearest, mut still) = (f64::INFINITY, 0);
    for _ in 0..900 {
        let [x, _, z] = f.walking.feet().expect("on foot");
        let off = (x - culm[0]).hypot(z - culm[1]);
        still = if off < nearest - 1e-3 { 0 } else { still + 1 };
        nearest = nearest.min(off);
        if still > 30 {
            break;
        }
        f.step(&Asked { walks: true, foot: [0.0, -1.0], yaw: (-(culm[0] - x)).atan2(-(culm[1] - z)), pace: 1, ..Asked::default() });
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    }
    let want = culm[2] + sim::foot::RADIUS;
    println!("he came within {nearest:.3} m of the culm's middle; it and he {want:.3} m, the next post {:.2} m from it", clear(&culm));
    assert!(nearest > want - 0.15 && nearest < want + 0.5, "stopped at the culm: {nearest:.3} m at the nearest, {want:.3} wanted");
}
