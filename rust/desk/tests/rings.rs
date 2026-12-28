//! The near ground's rings, each against the next finer (rust-plan/13, N1), one land at every size; and the shade in its crevices
//! (N4), which leaves it as light on the whole.
mod common;

use std::path::PathBuf;
use std::sync::LazyLock;

use base::jobs::Pool;
use desk::card::Card;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use draw::scene::Scene;
use world::worlds::Which;

const SIDE: usize = 2048;
/// So wide and high a picture that the finest ring is not too fine to be seen in it (`rings::Over`): then it is painted.
const SEEN: [u32; 2] = [960, 540];
/// How many of the coarser ring's points to a block, each way: what the eye takes for one tone.
const BLOCK: usize = 16;

/// The rings round an eye at a place of world 3000, painted whole: where it is on the chart, m, which they are, each ring's colours, the two nearest's
/// shapes (from the air, each one's).
struct Kept {
    name: &'static str,
    eye: [f64; 2],
    which: std::ops::Range<usize>,
    colours: Vec<Vec<u8>>,
    shapes: Vec<Vec<u8>>,
    /// How open to the sky each one's ground is on the mean, as the card measured it.
    means: Vec<f32>,
}
/// Read once for the tests here: a savanna, a mountain's side, a cold plain among lakes; and from 300 m up. None with no card.
static KEPT: LazyLock<Vec<Kept>> = LazyLock::new(|| read(2.0));
static FROM_THE_AIR: LazyLock<Vec<Kept>> = LazyLock::new(|| read(300.0));
const PLACES: [(&str, [f64; 2]); 3] = [("savanna", [5.09, 29.93]), ("mountains", [22.9442, 40.3801]), ("lakes", [52.75602, -37.74626])];
fn read(high: f64) -> Vec<Kept> {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return Vec::new() };
    PLACES.map(|at| opened(&card, &pool, at, high, &mut |_, _| {})).into()
}
/// The world opened at a place, its rings read; `more` with it still open.
fn opened(card: &Card, pool: &Pool, (name, on): (&'static str, [f64; 2]), high: f64, more: &mut dyn FnMut(&mut Flown, &mut Scene)) -> Kept {
    let trust = open::trust(card, By::default(), &PathBuf::from("../cache"));
    let from = From { place: [0.0, 0.0, high, 0.0, 20.0], on: Some(on), hour: Some(12.0), now: Some(1_797_964_495_000.0), clear: true, ..From::default() };
    let (mut flown, mut scene) = Flown::new(card, pool, Which::gate(3000), &from, (SEEN, common::PLAIN), trust).expect("a world");
    flown.look_from_high(true, card, &scene);
    flown.settled(card, pool, &mut scene).expect("settled");
    // (The means the card measures of them settle within a second of the last tile.)
    for _ in 0..80 {
        flown.frame(card, pool, &mut scene, 0.0).expect("a frame");
    }
    let first = {
        let eye = [f64::from(flown.moment.frame.u_eyeAt.x), f64::from(flown.moment.frame.u_eyeAt.z)];
        let kept = scene.rings_kept();
        let read = |rings: usize, which: usize| {
            kept.clone().take(rings).map(|k| scene.kept_ground(&card.device, &card.queue, (k % draw::rings::RINGS) as u32, which).expect("a ring")).collect()
        };
        let means = scene.rings_meant(&card.device, &card.queue).expect("their means");
        Kept { name, eye, colours: read(kept.len(), 0), shapes: read(if high > 100.0 { kept.len() } else { 2 }, 1), which: kept.clone(), means }
    };
    more(&mut flown, &mut scene);
    first
}

/// What parts one ring from the next: the first place's rings, or `STARGATE_PLACE`'s, with each version of the shaders laid out in `STARGATE_TRIES` by
/// tools/today/tries.mjs, a part of the paint taken out in each. Holds nothing: it tells.
#[cfg(feature = "watch")]
#[test]
#[ignore = "a tool: STARGATE_TRIES=<folder>"]
fn each_ring_with_each_try() {
    let (Some(card), Ok(folder)) = (common::card(false), std::env::var("STARGATE_TRIES")) else { return };
    let place = std::env::var("STARGATE_PLACE").unwrap_or_else(|_| PLACES[0].0.into());
    let (pool, at) = (Pool::for_this_computer(), *PLACES.iter().find(|p| p.0 == place).expect("a place"));
    opened(&card, &pool, at, 2.0, &mut |flown, scene| {
        // (The world's own rings, by the shaders as they are, come first and last.)
        let eye = [f64::from(flown.moment.frame.u_eyeAt.x), f64::from(flown.moment.frame.u_eyeAt.z)];
        let told = &mut |scene: &mut Scene, name: &str| {
            let range = scene.rings_kept();
            let read = |k: usize| scene.kept_ground(&card.device, &card.queue, (k % draw::rings::RINGS) as u32, 0).expect("a ring");
            let one = Kept { name: "", eye, colours: range.clone().map(read).collect(), shapes: Vec::new(), means: Vec::new(), which: range };
            println!("{name}{}", apart(&one).1);
            Ok(())
        };
        desk::tries::each(&card, &pool, (flown, scene), &PathBuf::from(&folder), told).expect("the tries");
    });
}

fn point(ring: usize) -> f64 {
    8.0 * f64::from(1u32 << ring) / SIDE as f64
}
fn byte_at(x: i64, z: i64) -> usize {
    4 * ((z.rem_euclid(SIDE as i64) as usize) * SIDE + x.rem_euclid(SIDE as i64) as usize)
}
/// What a point of a ring keeps, as light (its colour the root of half of it).
fn light(ring: &[u8], x: i64, z: i64) -> [f64; 3] {
    let k = byte_at(x, z);
    std::array::from_fn(|c| 2.0 * (f64::from(ring[k + c]) / 255.0).powi(2))
}

/// Each ring against the mean of the next finer one's points, over blocks of 16 points of its own, by how far their light is apart, a share of it.
#[test]
fn a_ring_is_the_mean_of_the_finer_one() {
    each_the_mean_of_the_finer(&KEPT);
}
/// So are the wide ones kept in the air: their near paint as far as it is seen (`pastFeet`, 294 m: the ring of 25 cm a point), their paint from afar to 2 km.
#[test]
fn a_wide_ring_is_the_mean_of_the_finer_one_near_and_far() {
    let near = |k: &Kept| {
        let seen = k.which.clone().take_while(|k| point(*k) < 0.3).count();
        Kept { name: k.name, eye: k.eye, which: k.which.start..k.which.start + seen, colours: k.colours[..seen].into(), shapes: Vec::new(), means: Vec::new() }
    };
    each_the_mean_of_the_finer(&FROM_THE_AIR.iter().map(near).collect::<Vec<_>>());
    // (Their far paint, its red with the colour and its green and blue with the shape, laid out as the near one is.)
    let far = |k: &Kept| {
        let laid = |(c, s): (&Vec<u8>, &Vec<u8>)| c.chunks(4).zip(s.chunks(4)).flat_map(|(c, s)| [c[3], s[2], s[3], 0]).collect();
        let wide = k.which.clone().take_while(|k| point(*k) <= 0.1).count();
        let colours = k.colours.iter().zip(&k.shapes).skip(wide).map(laid).collect();
        Kept { name: k.name, eye: k.eye, which: k.which.start + wide..k.which.end, colours, shapes: Vec::new(), means: Vec::new() }
    };
    each_the_mean_of_the_finer(&FROM_THE_AIR.iter().map(far).collect::<Vec<_>>());
}
fn each_the_mean_of_the_finer(rings: &[Kept]) {
    let mut worst: f64 = 0.0;
    for kept in rings {
        let (most, told) = apart(kept);
        println!("{}:{told}", kept.name);
        worst = worst.max(most);
    }
    assert!(worst < 0.03, "{worst}");
}
/// How far each ring is from the mean of the next finer one: the most of them, a share of its light; each told.
fn apart(kept: &Kept) -> (f64, String) {
    let (mut worst, mut told): (f64, String) = (0.0, String::new());
    for (at, k) in kept.which.clone().enumerate().skip(1) {
        let middle = kept.eye.map(|v| (v / point(k) / BLOCK as f64).floor() as i64 * BLOCK as i64);
        // (Half the finer ring each way: always painted.)
        let blocks = (SIDE / 8 / BLOCK) as i64;
        let mut off: Vec<f64> = Vec::new();
        let (mut all, mut finer) = (0.0, 0.0);
        for (bx, bz) in (-blocks..blocks).flat_map(|x| (-blocks..blocks).map(move |z| (x, z))) {
            let (mut own, mut mean) = ([0.0; 3], [0.0; 3]);
            for (x, z) in (0..BLOCK as i64).flat_map(|x| (0..BLOCK as i64).map(move |z| (x, z))) {
                let (x, z) = (middle[0] + bx * BLOCK as i64 + x, middle[1] + bz * BLOCK as i64 + z);
                let here = light(&kept.colours[at], x, z);
                let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|o| light(&kept.colours[at - 1], 2 * x + o.0, 2 * z + o.1));
                for c in 0..3 {
                    own[c] += here[c];
                    mean[c] += four.iter().map(|f| f[c]).sum::<f64>() / 4.0;
                }
            }
            off.push((0..3).map(|c| (own[c] - mean[c]).abs()).sum::<f64>() / mean.iter().sum::<f64>().max(1e-3));
            (all, finer) = (all + own.iter().sum::<f64>(), finer + mean.iter().sum::<f64>());
        }
        off.sort_by(f64::total_cmp);
        let whole = all / finer - 1.0;
        told += &format!(
            "  {:.1} cm: {:+.1} % on the whole, {:.1} % at the half, {:.1} % at nine tenths;",
            100.0 * point(k),
            100.0 * whole,
            100.0 * off[off.len() / 2],
            100.0 * off[off.len() * 9 / 10]
        );
        worst = worst.max(whole.abs());
    }
    (worst, told)
}

/// How much of the sky a point of a ring sees between its bumps, over its mean: `ringOpen` of draw/shaders/rings.wgsl, a pixel there as wide as the
/// ring's points.
fn open_of(shape: &[u8], mean: f64, point: f64, x: i64, z: i64) -> f64 {
    let at = |x: i64, z: i64, c: usize| f64::from(shape[byte_at(x, z) + c]) / 255.0;
    let depth = 0.25 * at(x, z, 3);
    // (How far its bumps lie under its surface, by the depth kept at that very point: `ringDown`.)
    let down = |x: i64, z: i64| 0.25 * at(x, z, 3) * (1.0 - at(x, z, 2));
    let here = down(x, z);
    let reach = (0.8 * depth).max(2.5 * point);
    let shut: f64 = [(0.924, 0.383), (-0.383, 0.924), (-0.924, -0.383), (0.383, -0.924)]
        .iter()
        .map(|w: &(f64, f64)| {
            let over = |far: f64| (here - down(x + (w.0 * far / point).round() as i64, z + (w.1 * far / point).round() as i64)).max(0.0) / far;
            let up = over(0.4 * reach).max(over(reach));
            up * up / (1.0 + up * up)
        })
        .sum();
    let shaded = ((depth - 0.004) / 0.016).clamp(0.0, 1.0);
    1.0 + ((1.0 - 0.25 * shut) / mean - 1.0) * shaded * shaded * (3.0 - 2.0 * shaded)
}

/// The crevices' shade is over its mean, measured by the card (`pass/ring_mean.wgsl`): on the ground of each place, smooth soil, gravel or a jungle's litter, the
/// mean of what `ringOpen` gives is 1. (By how deep its bumps go it was 0.976 on mountains, 0.92 in a jungle: tickets 119 and 193.)
#[test]
fn the_shade_in_its_crevices_leaves_the_ground_as_light() {
    let mut means = Vec::new();
    let jungle = common::card(false).map(|card| opened(&card, &Pool::for_this_computer(), ("jungle", [0.41877, -79.42997]), 2.0, &mut |_, _| {}));
    for kept in KEPT.iter().chain(&jungle) {
        for (ring, shape) in kept.shapes.iter().enumerate() {
            let (meant, places) = (kept.means[ring], (0..SIDE as i64).step_by(5));
            let all: Vec<f64> =
                places.clone().flat_map(|z| places.clone().map(move |x| (x, z))).map(|(x, z)| open_of(shape, f64::from(meant), point(ring), x, z)).collect();
            let (mean, least) = (all.iter().sum::<f64>() / all.len() as f64, all.iter().copied().fold(1.0, f64::min));
            let deep = (3..shape.len()).step_by(4 * 97).map(|k| 0.25 * f64::from(shape[k]) / 255.0).collect::<Vec<_>>();
            let depth = deep.iter().sum::<f64>() / deep.len() as f64;
            let name = kept.name;
            println!("{name}, {:.1} mm a point, {:.0} mm deep: open {mean:.3} of its mean, {meant:.3}; {least:.3} at the least", 1000.0 * point(ring), 1000.0 * depth);
            means.push(mean);
        }
    }
    if means.is_empty() {
        return;
    }
    println!("the mean of them {:.3}", means.iter().sum::<f64>() / means.len() as f64);
    assert!(means.iter().all(|m| (m - 1.0).abs() < 0.015), "{means:.3?}");
}
