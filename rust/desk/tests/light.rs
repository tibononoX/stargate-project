//! The new light's switch (`draw/src/light.rs`) in a world: the picture is the same by either way but for what is mixed in light, what is told turns with it,
//! and nothing the scene's picture holds is without end, below nought or no number.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::card::Card;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use draw::layers::{Layer, Layers};
use draw::scene::Scene;
use draw::smooth::Edges;
use world::worlds::Which;

/// The mean difference, of 255, and the most.
fn apart(a: &[u8], b: &[u8]) -> (f64, u8) {
    let each = || a.iter().zip(b).map(|(x, y)| x.abs_diff(*y));
    (each().map(f64::from).sum::<f64>() / a.len() as f64, each().max().unwrap_or(0))
}

/// How many hours before that dusk it is noon.
const NOON: f64 = 4.3;
/// How many hours after that dusk the sun is at its reddest: the ring was plain then (4 % of the picture's numbers darker for the sun in the eye, by 31 at the most).
const LOW: f64 = 0.9;

/// How many of its numbers are darker than the other's by more than the noise.
fn darker(a: &[u8], than: &[u8]) -> usize {
    a.iter().zip(than).filter(|(x, y)| x.saturating_add(3) < **y).count()
}

/// The light the screen gives in the middle of a picture, red, green and blue, where `by` is not near white there: the open gate's pool, its glints left out.
fn lit(p: &[u8], by: &[u8]) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for i in (120..240).flat_map(|y| (240..400).map(move |x| 4 * (640 * y + x))).filter(|i| by[*i] < 150) {
        sum.iter_mut().zip(&p[i..]).for_each(|(s, v)| *s += (f64::from(*v) / 255.0).powf(2.2));
    }
    sum
}

/// Turned as a window turns it: once the programs of that end are made.
fn turned(card: &Card, pool: &Pool, scene: &mut Scene, on: bool) {
    while !scene.light_ready(&card.device, pool, on, None).expect("its programs") {
        pool.rest(2);
    }
    scene.light_turned((&card.device, &card.queue), on).expect("turned");
}

/// In the morning, two of its suns right behind it: no glare of theirs over its water. There was, in either light, till 2026-12-25: how much of a sun is seen was
/// counted before that water was drawn, and another sun's glare was held by nothing. With the water away, the same view is full of it.
fn behind_the_gate(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene) {
    // (Back from noon till its sun is low, then he stands where the gate is before it.)
    let mut back = 0.0;
    let [right, up, ahead] = loop {
        f.later(-0.25);
        back += 0.25;
        let mut encoder = card.device.create_command_encoder(&Default::default());
        f.beat(card, pool, scene, &mut encoder, 0.0).expect("a beat");
        card.queue.submit([encoder.finish()]);
        f.sent(scene);
        let at = f.over.light.hour.sun.at;
        if (0.15..0.5).contains(&at[1]) && at[2].abs() > 0.4 {
            break at;
        }
        assert!(back < 24.0, "its sun is never low, before or behind the gate");
    };
    let long = right.hypot(ahead);
    f.stand([-4.0 * right / long, 4.0 * ahead / long, 1.7, (-right).atan2(ahead).to_degrees(), -up.asin().to_degrees()]);
    println!("the sun behind the gate, {back} hours before noon, right, up, ahead: {:.2?}", [right, up, ahead]);
    for (light, water) in [(false, true), (true, true), (true, false)] {
        turned(card, pool, scene, light);
        // (Its water moves: the second of the two at the same moment as the first, no time gone by.)
        let shown = |glare: bool| Layers::ALL.with(Layer::SunInTheEye, !glare).with(Layer::Wormhole, !water);
        scene.hide(shown(true));
        f.settled(card, pool, scene).expect("settled");
        // (How much of each sun is seen is counted in a picture, read a picture later, and told in the one after.)
        for _ in 0..5 {
            desk::bench::picture(card, scene).expect("counted");
            f.sent(scene);
            let mut encoder = card.device.create_command_encoder(&Default::default());
            f.beat(card, pool, scene, &mut encoder, 0.0).expect("a beat");
            card.queue.submit([encoder.finish()]);
            f.sent(scene);
        }
        let with = desk::bench::picture(card, scene).expect("behind the gate");
        scene.hide(shown(false));
        let mut encoder = card.device.create_command_encoder(&Default::default());
        f.beat(card, pool, scene, &mut encoder, 0.0).expect("a beat");
        card.queue.submit([encoder.finish()]);
        f.sent(scene);
        let without = desk::bench::picture(card, scene).expect("behind the gate, no glare");
        // (On the water alone: its middle, whatever is seen beside it.)
        let middle = |p: &[u8]| p.chunks_exact(4 * 640).skip(60).take(200).flat_map(|r| r[4 * 220..4 * 460].to_vec()).collect::<Vec<u8>>();
        let (mean, most) = apart(&middle(&with), &middle(&without));
        println!("the suns behind the open gate, the new light {light}, its water {water}, so much of each seen {:?}: {mean:.3} of 255 for their glare, {most} at the most", f.over.back.sun_seen);
        assert!(f.over.back.sun_seen.is_some(), "the suns are in the view, and counted");
        assert!(if water { mean < 0.1 } else { mean > 2.0 }, "the suns do not shine through the event horizon");
    }
    f.later(back);
}

/// A red sun low in an open sky (Chulak), by its gate, then the night by his flashlight: the eye wide open before a lamp, the most light there is in its units. (Where
/// no wood stands: the ground under one has another light of its own with the new light, step L3b.)
/// The sun in the eye is added as the light it is, no more laid as a screen: never more than today's. And it lies over all the eye sees and takes no colour from it: summed
/// before the eye's curve, this sun's made a pink ring in the sky round it (2026-12-24).
#[test]
fn the_light_is_given_to_the_screen_at_the_end() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { place: [0.0, 4.0, 1.7, 180.0, -14.0], hour: Some(16.3), now: Some(1_765_000_000_000.0), clear: true, dialled: Some(20_000.0), ..From::default() };
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(1_700_000_203), &from, ([640, 360], common::PLAIN), trust).expect("a world");
    scene.smoothing().edges = Edges::Off;
    // (The open gate at noon, he faces it: it gives off its own light, a third as much again as today's at the least, which the pool of their clip has in its middle, and its colour stays what it was. The
    // owner, 2026-12-25: "it should clearly emit light"; "Don't touch the color of the event horizon itself tho".)
    let away = f.at;
    (f.at.yaw, f.at.pitch) = (away.yaw + std::f64::consts::PI, 0.0);
    f.later(-NOON);
    f.settled(&card, &pool, &mut scene).expect("settled");
    let today = desk::bench::picture(&card, &mut scene).expect("today's");
    turned(&card, &pool, &mut scene, true);
    let new = desk::bench::picture(&card, &mut scene).expect("the new light's");
    turned(&card, &pool, &mut scene, false);
    let [was, is] = [lit(&today, &today), lit(&new, &today)];
    let share = |c: [f64; 3]| c.map(|v| 100.0 * v / c.iter().sum::<f64>());
    println!("the open gate at noon: {:.2} times today's light, its colours {:.1?} of a hundred for {:.1?}", is[1] / was[1], share(is), share(was));
    assert!(is[1] > 1.33 * was[1] && was[1] > 1.0, "the open gate by day gives off its light");
    assert!(share(is).iter().zip(share(was)).all(|(a, b)| (a - b).abs() < 3.0), "the event horizon's colour is not touched");
    behind_the_gate(&card, &pool, &mut f, &mut scene);
    scene.hide(Layers::ALL);
    turned(&card, &pool, &mut scene, false);
    f.later(NOON);
    f.at = away;
    // (With the whole sun in the view, its glare is what differs: 2.7 of 255.)
    // (The eye's own glow round what is brighter than the screen shows is what the new light adds: by itself, below.)
    scene.glow_as(0.0);
    for (name, later, lit, glare, most) in [("dusk but for the sun in the eye", 0.0, false, false, 0.25), ("dusk", 0.0, false, true, 4.0), ("night", 5.0 - LOW, true, true, 0.1)] {
        f.later(later);
        scene.hide(Layers::ALL.with(Layer::SunInTheEye, !glare));
        f.torch.lit = lit;
        f.settled(&card, &pool, &mut scene).expect("settled");
        let today = desk::bench::picture(&card, &mut scene).expect("today's");
        turned(&card, &pool, &mut scene, true);
        assert!(!scene.lacks(false), "its programs are there");
        let new = desk::bench::picture(&card, &mut scene).expect("the new light's");
        let [colour, _] = scene.as_drawn().expect("its colour");
        let light = draw::pictures::read(&card.device, &card.queue, colour.texture()).expect("read back");
        assert_eq!(light.len(), 8 * 640 * 360, "sixteen bits a colour");
        let (mut brightest, mut wrong) = (0u16, 0usize);
        for (k, n) in light.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).enumerate() {
            // (Sixteen bits of a float: its sign, five of its power, all of them set where it is without end or no number.)
            wrong += usize::from(n & 0x7c00 == 0x7c00 || (n & 0x8000 != 0 && n != 0x8000));
            brightest = if k % 4 < 3 { brightest.max(n & 0x7fff) } else { brightest };
        }
        let (mean, worst) = apart(&today, &new);
        println!("{name}: {mean:.3} of 255 from today's, {worst} at the most; its brightest number's bits {brightest:#06x}");
        assert_eq!(wrong, 0, "{name}: numbers without end, below nought or none at all");
        assert!(lit || brightest > 0x3c00, "{name}: it holds light, which passes 1");
        assert!(mean < most, "{name}: {mean} of 255 from today's");
        let sum = |p: &[u8]| p.iter().map(|v| u64::from(*v)).sum::<u64>();
        let brighter = (sum(&new) as f64 - sum(&today) as f64) / new.len() as f64;
        assert!(brighter < 0.05, "{name}: {brighter} of 255 brighter: the sun's glare is its own light, never more than a screen's");
        // (And back: today's to the last bit.)
        turned(&card, &pool, &mut scene, false);
        assert_eq!(apart(&today, &desk::bench::picture(&card, &mut scene).expect("today's again")), (0.0, 0), "{name}: turned back");
        // (Then the glow, told with the next frame: a little more light round what shines, no less anywhere.)
        turned(&card, &pool, &mut scene, true);
        // (Both a beat later with no time gone by, but for it.)
        let mut told = |glow: f32| {
            scene.glow_as(glow);
            let mut encoder = card.device.create_command_encoder(&Default::default());
            f.beat(&card, &pool, &mut scene, &mut encoder, 0.0).expect("a beat");
            card.queue.submit([encoder.finish()]);
            f.sent(&mut scene);
            desk::bench::picture(&card, &mut scene).expect("with its glow, or without")
        };
        let (new, was, glowing) = (told(0.0), new, told(1.0));
        println!("{name}: a beat later {:?}, {} darker", apart(&was, &new), darker(&new, &was));
        for k in (0..new.len()).filter(|k| glowing[*k].saturating_add(3) < new[*k]).take(12) {
            println!("  at {}, {}: {} for {}, {:?} for {:?}", k / 4 % 640, k / 2560, glowing[k], new[k], &glowing[k / 4 * 4..][..3], &new[k / 4 * 4..][..3]);
        }
        let (more, at_most) = apart(&new, &glowing);
        println!("{name}: its glow {more:.3} of 255, {at_most} at the most");
        assert!(more > 0.0 && more < 1.5 && sum(&glowing) > sum(&new), "{name}: its glow {more} of 255");
        assert_eq!(darker(&glowing, &new), 0, "{name}: darker for its glow");
        scene.glow_as(0.0);
        if later == 0.0 && glare {
            f.later(LOW);
            f.settled(&card, &pool, &mut scene).expect("settled");
            let new = desk::bench::picture(&card, &mut scene).expect("the sun in the eye");
            scene.hide(Layers::ALL.with(Layer::SunInTheEye, true));
            f.settled(&card, &pool, &mut scene).expect("settled");
            let without = desk::bench::picture(&card, &mut scene).expect("without the sun in the eye");
            let (_, most) = apart(&new, &without);
            println!("a sun going down: {most} at the most for the sun in the eye; {} numbers darker for it", darker(&new, &without));
            assert!(most > 20, "the sun is in the view");
            assert_eq!(darker(&new, &without), 0, "darker for the sun in the eye");
            scene.hide(Layers::ALL);
        }
        turned(&card, &pool, &mut scene, false);
    }
}
