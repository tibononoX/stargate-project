//! The sea's colour by its depth and what lies under it (9b, t; the owner, 2026-12-22: "Yes, make sea look realistic too"): its floor seen
//! through clear water, near as from afar (`world/rules/seaDepth.wgsl`).
mod common;

use base::jobs::Pool;
use common::shared::on_3000;
use desk::bench;
use desk::card::Card;
use desk::flown::{Flown, Hands};
use desk::start::From;
use draw::scene::Scene;
use world::other_world::lat_lon_on_planet;

/// A test of its water, its trees and its grass left out: none of them is in what is held here, and they are two thirds of the wait at each place.
fn on_the_water(from: From, size: [u32; 2], test: impl FnOnce(&Card, &Pool, &mut Flown, &mut Scene) + Send + 'static) {
    on_3000(from, size, |card, pool, flown, scene| {
        flown.bare = true;
        test(card, pool, flown, scene);
    });
}

/// How light each pixel of a picture is ((2 R + 5 G + B) / 8, of 255), sorted.
fn lightness(picture: &[u8]) -> Vec<f64> {
    let mut all: Vec<f64> = picture.chunks_exact(4).map(|p| (2.0 * f64::from(p[0]) + 5.0 * f64::from(p[1]) + f64::from(p[2])) / 8.0).collect();
    all.sort_by(f64::total_cmp);
    all
}

/// Its clock put on, a quarter of an hour at a time, till its star stands so high there (the sine, from and to): its hours are its gate's, and gates move.
/// `frame`: one drawn.
fn starlit(flown: &mut Flown, high: [f64; 2], frame: &mut dyn FnMut(&mut Flown)) {
    for _ in 0..100 {
        frame(flown);
        if (high[0]..high[1]).contains(&flown.over.light.hour.sun.at[1]) {
            return;
        }
        flown.later(0.25);
    }
    panic!("its star never stands from {high:?} high there");
}

/// From 2 km straight down over a bank on world 3000's warm shelf (1.62 N, 50.77 W, its sea's coldest month some 29 °C), its land before its
/// air: its floor shows, pale sand a metre or two down, coral and sea grass on it, its edge falling into blue water, where today's sea was one
/// flat green whatever its depth. Measured on 2026-12-22, from the tenth darkest pixels to the tenth lightest: 36 to 134 of 255 (98 apart);
/// today's look over the same floor 47 to 76 (29 apart). (112 and 22 before its map's levels were one land, rust-plan/13, step 1: the bank moved a little.)
#[test]
fn a_warm_bank_shows_its_floor() {
    let from = From { place: [0.0, 0.0, 2000.0, 0.0, 90.0], on: Some(BANK), hour: Some(3.0), now: Some(1.765e12), clear: true, ..From::default() };
    on_the_water(from, [320, 180], |card, pool, flown, scene| {
        flown.before_air = true;
        let mut spread = |on: bool| {
            flown.look_from_high(on, card, scene);
            flown.settled(card, pool, scene).expect("settled");
            let all = lightness(&bench::picture(card, scene).expect("a picture"));
            let (dark, light) = (all[all.len() / 10], all[all.len() * 9 / 10]);
            println!("{}: from {dark:.0} to {light:.0} of 255", if on { "its floor" } else { "today's" });
            (dark, light)
        };
        let (dark, light) = spread(true);
        let (was_dark, was_light) = spread(false);
        assert!(light - dark > 60.0 && light > 110.0, "its floor: {dark:.0} to {light:.0}");
        assert!(light - dark > 3.0 * (was_light - was_dark), "today's {was_dark:.0} to {was_light:.0}, its floor's {dark:.0} to {light:.0}");
    });
}

/// The open sea towards its star (world 3000, among its deepest: `world/examples/waters.rs`; in the morning), 30 degrees down from 40 m, 4 km and 20 km up: the star's path lies on its waves in the
/// middle, as wide as they are rough, and the sea beside it is the sky's, never black, nor in the pale squares its ice was drawn in: from the
/// same share of the view at each height, since it is one light (rust-plan/13, step 5). With today's look, one hard spot or none.
#[test]
fn the_open_sea_gives_back_its_star_and_its_sky() {
    const SIZE: [u32; 2] = [320, 180];
    let from = From { place: [0.0, 0.0, 40.0, 0.0, 30.0], on: Some([6.67237, 54.42664]), hour: Some(12.0), now: Some(1_797_964_495_000.0), clear: true, ..From::default() };
    on_the_water(from, SIZE, |card, pool, flown, scene| {
        flown.before_air = true;
        flown.look_from_high(true, card, scene);
        let level = flown.at.y - 40.0;
        starlit(flown, [0.45, 0.65], &mut |f| f.frame(card, pool, scene, 0.0).map(drop).expect("a frame"));
        flown.settled(card, pool, scene).expect("settled");
        let (there, star) = (flown.over.under.here(flown.at.up), flown.over.light.hour.sun.at);
        println!("sea: {}, {:.0} m deep; its star at {star:.2?}", there.sea, there.water);
        assert!(there.sea && star[1] > 0.2, "no open sea by day there: {star:?}");
        flown.at.yaw = (-star[0]).atan2(-star[2]);
        for up in [40.0, 4000.0, 20000.0] {
            flown.at.y = level + up;
            flown.settled(card, pool, scene).expect("settled");
            let picture = bench::picture(card, scene).expect("a picture");
            // (The lower half of the view, in strips an eighth of it wide: water alone at every height.)
            let strip = |k: usize| {
                let wide = SIZE[0] as usize / 8;
                let rows = picture.chunks_exact(4 * SIZE[0] as usize).take(SIZE[1] as usize / 2);
                let all: Vec<u8> = rows.flat_map(|r| r[4 * k * wide..4 * (k + 1) * wide].to_vec()).collect();
                lightness(&all)
            };
            let strips: Vec<f64> = (0..8).map(|k| strip(k).iter().sum::<f64>() / strip(k).len() as f64).collect();
            println!("{up} m: {strips:.0?}");
            let (side, path) = (strips.iter().copied().fold(f64::MAX, f64::min), strips.iter().copied().fold(0.0, f64::max));
            assert!(side > 8.0 && path > 1.5 * side, "{up} m: {strips:?}");
        }
    });
}

/// A bank of its warm sea that rises to some 2.5 m under it from deeper water, seen from high up: found by the same example.
const BANK: [f64; 2] = [-11.74357, -113.87645];
/// A shelf of world 3000's warm sea, its sand 2.5 m down: found the same way.
const SHELF: [f64; 2] = [-9.92405, 87.06820];
/// A warm river of world 3000's, 40 m wide, from some 26 m off its middle: found anew each time the land moves by `world/examples/rivers` (`3 3000 open`; tickets 122
/// and 201: the tests by a river stood on dry savanna).
const RIVER: [f64; 2] = [10.959_778, 16.059_769];
/// Turned to the water: the way the deepest lies, some twenty metres off.
fn to_the_water(flown: &mut Flown) {
    let r = flown.over.radius();
    let [x, z] = flown.over.under.chart.flat(flown.at.up, r);
    let deep = |yaw: f64| {
        let way = flown.over.under.chart.way([x - 20.0 * yaw.sin(), z - 20.0 * yaw.cos()], r);
        flown.over.under.here(way).water
    };
    let yaw = (0..48).map(|k| f64::from(k) * std::f64::consts::TAU / 48.0).max_by(|a, b| deep(*a).total_cmp(&deep(*b))).expect("a way");
    assert!(deep(yaw) > 0.5, "no river by {RIVER:?}: found anew by world/examples/rivers");
    flown.at.yaw = yaw;
}

/// It, from 2 m over its bank: open water at one's feet, as dark as further off. Its nearest 100 m lay under
/// ice (its middle 190 of 255, 2026-12-23): where the ground is read from the rings it is kept in, its season's warmth had not been worked out.
#[test]
fn a_warm_river_is_no_ice_at_one_s_feet() {
    let from = From { place: [0.0, 0.0, 2.0, -20.0, 20.0], on: Some(RIVER), hour: Some(20.0), now: Some(1_797_964_495_000.0), clear: true, ..From::default() };
    on_the_water(from, [320, 180], |card, pool, flown, scene| {
        flown.look_from_high(true, card, scene);
        starlit(flown, [0.6, 1.0], &mut |f| f.frame(card, pool, scene, 0.0).map(drop).expect("a frame"));
        flown.settled(card, pool, scene).expect("settled");
        to_the_water(flown);
        flown.settled(card, pool, scene).expect("settled");
        let picture = bench::picture(card, scene).expect("a picture");
        // (Its rows are kept from the bottom up: from its bank's edge to the far bank, all the way across.)
        let river = lightness(&picture[4 * 320 * 100..4 * 320 * 130]);
        let middle = river[river.len() / 2];
        println!("the river's middle {middle:.0} of 255");
        assert!((10.0..110.0).contains(&middle), "{middle:.0}");
    });
}

/// A brook 5 m wide on open savanna, some 2.3 m a second down a slope of 22 m a km, which way it runs there, east and north: `world/examples/rivers` names such (`open`) (docs/rust-plan/24, RW4).
const BROOK: [f64; 2] = [12.29728, 12.55549];
const RUNS: [f64; 2] = [-0.50, 0.87];

/// What rides on a river's water goes down it (RW4; the owner, 2026-12-26: rivers that run): straight down over it, an eighth of a second apart, the later picture is most like the earlier one moved
/// some way downstream, and it is partly white. Nothing on its bank moves.
#[test]
fn a_brook_s_water_runs_downstream() {
    const SIZE: [u32; 2] = [320, 180];
    const UP: f64 = 4.0;
    let from = From { place: [0.0, 0.0, UP, 0.0, 90.0], on: Some(BROOK), hour: Some(19.8), now: Some(1.765e12), clear: true, ..From::default() };
    on_the_water(from, SIZE, |card, pool, flown, scene| {
        flown.look_from_high(true, card, scene);
        starlit(flown, [0.6, 1.0], &mut |f| f.frame(card, pool, scene, 0.0).map(drop).expect("a frame"));
        flown.settled(card, pool, scene).expect("settled");
        // Which way it runs in the picture, right and up: the view lies by its gate's chart, whose north is not the brook's.
        let (chart, r) = (&flown.over.under.chart, flown.over.radius());
        let on = |x: f64, z: f64| {
            let at = chart.flat(flown.at.up, r);
            lat_lon_on_planet(3000, flown.over.place().globe.to_map(chart.way([at[0] + x, at[1] + z], r)))
        };
        let toward = |x: f64, z: f64| {
            let (a, b) = (on(0.0, 0.0), on(x, z));
            let [east, north] = [(b[1] - a[1]) * a[0].cos(), b[0] - a[0]];
            (east * RUNS[0] + north * RUNS[1]) / east.hypot(north)
        };
        let runs = [toward(50.0, 0.0), toward(0.0, -50.0)];
        println!("{:.1} m deep; it runs {runs:.2?} in the picture", flown.over.under.here(flown.at.up).water);
        let [wide, high] = SIZE.map(|v| v as i32);
        // (Its middle alone: the brook's own water. Its rows from the bottom up.)
        let mut seen = |s: f64| -> Vec<f64> {
            flown.over.told_so_far(s);
            flown.frame(card, pool, scene, 0.0).expect("a frame");
            let all = bench::picture(card, scene).expect("a picture");
            all.chunks_exact(4).map(|p| (2.0 * f64::from(p[0]) + 5.0 * f64::from(p[1]) + f64::from(p[2])) / 8.0).collect()
        };
        let (first, then) = (seen(100.0), seen(100.12));
        // How unlike the later one is the earlier moved by so many pixels, right and up.
        let off = |by: [i32; 2]| {
            let mut sum = 0.0;
            for (x, y) in (wide / 2 - 45..wide / 2 + 45).flat_map(|x| (high / 2 - 35..high / 2 + 35).map(move |y| (x, y))) {
                sum += (then[(y * wide + x) as usize] - first[((y - by[1]) * wide + x - by[0]) as usize]).abs();
            }
            sum
        };
        let best = (-24..=24).flat_map(|x| (-24..=24).map(move |y| [x, y])).min_by(|a, b| off(*a).total_cmp(&off(*b))).expect("some way");
        let long = f64::from(best[0]).hypot(f64::from(best[1]));
        let down = (f64::from(best[0]) * runs[0] + f64::from(best[1]) * runs[1]) / long.max(1e-9);
        println!("moved by {best:?} pixels, {down:.2} of it downstream; unlike by {:.0}, unmoved {:.0}", off(best), off([0, 0]));
        assert!(long >= 3.0 && down > 0.85 && off(best) < 0.8 * off([0, 0]), "{best:?}, {down:.2}");
    });
}

/// The frozen sea (world 3000, 65 N, 40.9 E) straight down from 300 m: level, so as light all over. Under a low sun it lay here and there in
/// its own shade, a faint pattern of triangles, some 3 of 255 (ticket 91).
#[test]
fn the_frozen_sea_shows_no_floor_through_its_ice() {
    let from = From { place: [0.0, 0.0, 300.0, 0.0, 90.0], on: Some([65.0, 40.9]), hour: Some(13.0), now: Some(1_797_964_495_000.0), clear: true, ..From::default() };
    on_the_water(from, [320, 180], |card, pool, flown, scene| {
        flown.look_from_high(true, card, scene);
        flown.settled(card, pool, scene).expect("settled");
        let picture = bench::picture(card, scene).expect("a picture");
        // (By blocks of 8 pixels, those of ice alone: how light each is on the mean.)
        let mut blocks: Vec<f64> = Vec::new();
        for (bx, by) in (0..40).flat_map(|x| (0..22).map(move |y| (x, y))) {
            let block: Vec<u8> = (0..8).flat_map(|r| picture[4 * (320 * (8 * by + r) + 8 * bx)..][..32].to_vec()).collect();
            let light = lightness(&block);
            if light[0] > 100.0 {
                blocks.push(light.iter().sum::<f64>() / light.len() as f64);
            }
        }
        blocks.sort_unstable_by(f64::total_cmp);
        let here = flown.over.under.here(flown.at.up);
        assert!(blocks.len() > 200, "{} blocks of ice: {:.0} m of water, {:.0} of 255 in its middle", blocks.len(), here.water, lightness(&picture)[320 * 90]);
        let (low, high) = (blocks[blocks.len() / 20], blocks[blocks.len() * 19 / 20]);
        println!("{} blocks of ice, from {low:.2} to {high:.2} of 255", blocks.len());
        assert!(high - low < 1.0, "{low:.2} to {high:.2}");
    });
}

/// Where a sheet of sea ice ends it ends in floes (world 3000, 50.7457 N 84.9254 E, straight down from 2,500 m): many pieces apart with water between, not one smooth
/// sheet with an edge as cut with a knife (ticket 242).
#[test]
fn a_sheet_of_sea_ice_ends_in_floes() {
    const W: usize = 640;
    const H: usize = 360;
    let from = From { place: [0.0, 0.0, 2500.0, 0.0, 90.0], on: Some([50.7457, 84.9254]), hour: Some(13.0), now: Some(1_765_000_000_000.0), clear: true, ..From::default() };
    on_the_water(from, [W as u32, H as u32], |card, pool, flown, scene| {
        flown.look_from_high(true, card, scene);
        flown.settled(card, pool, scene).expect("settled");
        let picture = bench::picture(card, scene).expect("a picture");
        let ice: Vec<bool> = picture.chunks_exact(4).map(|p| (2 * u32::from(p[0]) + 5 * u32::from(p[1]) + u32::from(p[2])) / 8 > 125).collect();
        // (Its pieces of 12 pixels and more, each told by going from a pixel to those beside it.)
        let (mut seen, mut pieces) = (vec![false; W * H], Vec::new());
        for from in 0..W * H {
            if !ice[from] || seen[from] {
                continue;
            }
            seen[from] = true;
            let (mut left, mut many) = (vec![from], 0usize);
            while let Some(at) = left.pop() {
                many += 1;
                let (x, y) = (at % W, at / W);
                let beside = [(x > 0).then(|| at - 1), (x + 1 < W).then(|| at + 1), (y > 0).then(|| at - W), (y + 1 < H).then(|| at + W)];
                for next in beside.into_iter().flatten() {
                    if ice[next] && !seen[next] {
                        seen[next] = true;
                        left.push(next);
                    }
                }
            }
            if many >= 12 {
                pieces.push(many);
            }
        }
        let share = ice.iter().filter(|i| **i).count() as f64 / ice.len() as f64;
        println!("{} pieces of ice over {share:.2} of it, the largest {:?} pixels", pieces.len(), pieces.iter().max());
        assert!((0.05..0.95).contains(&share), "{share:.2} of it ice: no edge of a sheet there");
        assert!(pieces.len() >= 20, "{} pieces", pieces.len());
    });
}

/// Smooth snow in a low sun, no hill near: as light with the land's own shadow told as without. It shaded itself, point by point of that shadow's picture, in small
/// squares all over (0.23 of 255 darker on the mean, and seen: ticket 202).
#[test]
fn smooth_snow_in_a_low_sun_does_not_shade_itself() {
    let from = From { place: [0.0, 0.0, 1200.0, -26.0, 18.0], on: Some([-49.792_36, -56.237_14]), hour: Some(7.0), now: Some(1_765_000_000_000.0), clear: true, ..From::default() };
    on_the_water(from, [640, 360], |card, pool, flown, scene| {
        flown.look_from_high(true, card, scene);
        starlit(flown, [0.3, 0.45], &mut |f| f.frame(card, pool, scene, 0.0).map(drop).expect("a frame"));
        flown.settled(card, pool, scene).expect("settled");
        let shaded = lightness(&bench::picture(card, scene).expect("a picture"));
        assert!(flown.moment.frame.u_landShaded > 0.9, "the land casts no shadow there");
        flown.moment.frame.u_landShaded = 0.0;
        let mut encoder = card.device.create_command_encoder(&Default::default());
        scene.told(&card.queue, &mut encoder, &flown.moment, &flown.over);
        card.queue.submit([encoder.finish()]);
        let open = lightness(&bench::picture(card, scene).expect("a picture"));
        let darker = shaded.iter().zip(&open).map(|(s, o)| o - s).sum::<f64>() / open.len() as f64;
        println!("its star {:.2} high: {darker:.3} of 255 darker for the land's shadow", flown.over.light.hour.sun.at[1]);
        assert!(darker < 0.05, "{darker:.3} of 255 darker");
    });
}

/// Into the same river on foot (the owner, 2026-12-23: "have the player walk through the water for now, no collision with it"): its water holds nobody up,
/// so that one walks down its bank, over its bed and up the other bank without a jump; and an eye just over the bed at its deepest sees it, lit,
/// neither black nor one flat colour.
#[test]
fn one_walks_into_a_river_and_sees_its_bed() {
    let from = From { place: [0.0, 0.0, 1.7, -20.0, 10.0], on: Some(RIVER), hour: Some(20.0), now: Some(1_797_964_495_000.0), clear: true, ..From::default() };
    on_the_water(from, [320, 180], |card, pool, flown, scene| {
        flown.look_from_high(true, card, scene);
        starlit(flown, [0.6, 1.0], &mut |f| f.frame(card, pool, scene, 0.0).map(drop).expect("a frame"));
        flown.settled(card, pool, scene).expect("settled");
        to_the_water(flown);
        flown.walk();
        let hands = Hands { go: [0.0, 0.0, 1.0], fast: 1.0 };
        flown.go(&hands, 0.0, 1.0 / 60.0);
        let (mut most, mut deepest) = (0f64, (0f64, flown.at));
        for _ in 0..1800 {
            let was = flown.at.y;
            flown.go(&hands, 0.0, 1.0 / 60.0);
            most = most.max((flown.at.y - was).abs());
            let here = flown.over.under.here(flown.at.up);
            // (How deep his feet are, as they stand.)
            let feet = here.bed + here.water - (flown.at.y - desk::walking::EYES);
            if here.water > 0.0 && feet > deepest.0 {
                deepest = (feet, flown.at);
            }
        }
        let (feet, at) = deepest;
        println!("his feet {feet:.2} m under at the most, {:.1} cm up or down at most in a beat, at {:?}", 100.0 * most, at.up);
        assert!(feet > 0.8 && most < 0.15, "{feet} m under, {most} m in a beat");
        // (Free again, his eye a third of the way up from the bed there.)
        flown.walk();
        flown.at = world::moment::At { y: at.y - desk::walking::EYES + feet / 3.0, pitch: 0.2, ..at };
        flown.settled(card, pool, scene).expect("settled");
        let picture = bench::picture(card, scene).expect("a picture");
        let bed = lightness(&picture[..4 * 320 * 60]);
        let (dark, light) = (bed[bed.len() / 10], bed[bed.len() * 9 / 10]);
        println!("its bed from {dark:.0} to {light:.0} of 255");
        assert!(light > 25.0 && light - dark > 3.0, "{dark:.0} to {light:.0}");
    });
}

/// The sea the same (world 3000, 1.63 N, 50.775 W, its warm shelf's sand some metres down): put on its top, he goes down to its floor and stands there, and the camera
/// after him, under water too, sees him on it. `KEEP_PICTURE=<file>`: that picture kept, 960 by 540, to look at his feet.
#[test]
fn he_stands_on_the_sea_s_floor() {
    let from = From { place: [0.0, 0.0, 1.7, 20.0, 12.0], on: Some(SHELF), hour: Some(13.0), now: Some(1_797_964_495_000.0), clear: true, ..From::default() };
    on_the_water(from, [960, 540], |card, pool, flown, scene| {
        flown.look_from_high(true, card, scene);
        flown.settled(card, pool, scene).expect("settled");
        let top = flown.over.under.sea().expect("a sea");
        flown.walk();
        flown.walking.view = sim::rig::View::Near;
        for _ in 0..240 {
            flown.go(&Hands::default(), 0.0, 1.0 / 60.0);
        }
        let (here, feet) = (flown.over.under.here(flown.at.up), flown.at.y - desk::walking::EYES);
        println!("its floor {:.2} m under its top, his feet {:.2}", top - here.bed, top - feet);
        assert!(top - here.bed > 2.0 && (feet - here.bed).abs() < 0.1, "{} m deep, his feet {} over it", top - here.bed, feet - here.bed);
        let seen = flown.walking.drawn.expect("the camera after him");
        assert!(seen.y < top, "the camera {} m over the sea", seen.y - top);
        flown.settled(card, pool, scene).expect("settled");
        if let Ok(out) = std::env::var("KEEP_PICTURE") {
            std::fs::write(out, bench::picture(card, scene).expect("a picture")).expect("written");
        }
    });
}
