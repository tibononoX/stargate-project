//! The light given to the screen at the end (`draw/shaders/pass/tone.wgsl`) in a world: what glows by day, the sun in the eye, the glow round what is bright; and
//! nothing the scene's picture holds is without end, below nought or no number.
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
use world::worlds::{Stand, Which};

/// The mean difference, of 255, and the most.
fn apart(a: &[u8], b: &[u8]) -> (f64, u8) {
    let each = || a.iter().zip(b).map(|(x, y)| x.abs_diff(*y));
    (each().map(f64::from).sum::<f64>() / a.len() as f64, each().max().unwrap_or(0))
}

/// How much light the open gate's middle gives at the least by day, in green (`lit`); its colours, of a hundred: as they were when the owner said yes to them (2026-12-25).
const GLOWS: f64 = 0.31;
const ITS_COLOURS: [f64; 3] = [15.6, 27.7, 56.7];
/// Where its gate stands and how it faces, its low sun behind it in the morning: said here, where the game's own stood till 2026-12-29. The mended rain moved that one and turned
/// it by 40°, its sun low only at its sides since (ticket 222).
const STANDS: Stand = Stand::At([0.683_805_827_585_213_4, 0.575_152_395_560_440_2, 0.449_009_256_075_627_75], -0.676_586);
/// How many hours before that dusk it is noon.
const NOON: f64 = 4.3;
/// How many hours after that dusk the sun is at its reddest: the ring was plain then (4 % of the picture's numbers darker for the sun in the eye, by 31 at the most).
const LOW: f64 = 0.9;

/// How many of its numbers are darker than the other's by more than the noise.
fn darker(a: &[u8], than: &[u8]) -> usize {
    a.iter().zip(than).filter(|(x, y)| x.saturating_add(3) < **y).count()
}

/// The light the screen gives in the middle of a picture, red, green and blue, 1 the most, on the mean of what is not near white there: the open gate's pool, its glints
/// left out.
fn lit(p: &[u8]) -> [f64; 3] {
    let (mut sum, mut n) = ([0.0; 3], 0.0);
    for i in (120..240).flat_map(|y| (240..400).map(move |x| 4 * (640 * y + x))).filter(|i| p[*i] < 200) {
        n += 1.0;
        sum.iter_mut().zip(&p[i..]).for_each(|(s, v)| *s += (f64::from(*v) / 255.0).powf(2.2));
    }
    sum.map(|s| s / f64::max(n, 1.0))
}

/// In the morning, its sun right behind it (another of its suns too till some day before 2026-12-28, no more in its opening since): no glare of it over its water. There was till 2026-12-25: how much of a sun is seen was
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
    for water in [true, false] {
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
        println!("the suns behind the open gate, its water {water}, so much of each seen {:?}: {mean:.3} of 255 for their glare, {most} at the most", f.over.back.sun_seen);
        let its = f.over.back.sun_seen.expect("the suns are in the view, and counted")[0];
        assert!(if water { its < 0.1 } else { its > 0.9 }, "its sun is hidden by the water, and by nothing else");
        // (1.7 for the one sun.)
        assert!(if water { mean < 0.1 } else { mean > 1.0 }, "the suns do not shine through the event horizon");
    }
    f.later(back);
}

/// A red sun low in an open sky (Chulak), by its gate, then the night by his flashlight: the eye wide open before a lamp, the most light there is in its units. (Where
/// no wood stands: the ground under one has another light of its own.)
/// The sun in the eye is added as the light it is, no more laid as a screen. And it lies over all the eye sees and takes no colour from it: summed
/// before the eye's curve, this sun's made a pink ring in the sky round it (2026-12-24).
#[test]
fn the_light_is_given_to_the_screen_at_the_end() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { place: [0.0, 4.0, 1.7, 180.0, -14.0], hour: Some(16.3), now: Some(1_765_000_000_000.0), clear: true, dialled: Some(20_000.0), gate: STANDS, ..From::default() };
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(1_700_000_203), &from, ([640, 360], common::PLAIN), trust).expect("a world");
    scene.smoothing().edges = Edges::Off;
    // (The open gate at noon, he faces it: it gives off its own light, which the pool of their clip has in its middle, and its colour is its painting's (the owner,
    // 2026-12-25: "it should clearly emit light"; "Don't touch the color of the event horizon itself tho").)
    let away = f.at;
    (f.at.yaw, f.at.pitch) = (away.yaw + std::f64::consts::PI, 0.0);
    f.later(-NOON);
    f.settled(&card, &pool, &mut scene).expect("settled");
    let open = desk::bench::picture(&card, &mut scene).expect("the open gate");
    let is = lit(&open);
    let share = is.map(|v| 100.0 * v / is.iter().sum::<f64>());
    println!("the open gate at noon: {is:.3?} of the most a pixel gives, its colours {share:.1?} of a hundred");
    // (With the range of light squeezed and not, no time gone by between the two, as its water moves: by day on foot the view is the same.)
    let mut told = |squeeze: f64| {
        scene.squeeze_as(squeeze);
        let mut encoder = card.device.create_command_encoder(&Default::default());
        f.beat(&card, &pool, &mut scene, &mut encoder, 0.0).expect("a beat");
        card.queue.submit([encoder.finish()]);
        f.sent(&mut scene);
        desk::bench::picture(&card, &mut scene).expect("the open gate, squeezed or not")
    };
    let (as_it_is, squeezed) = (told(0.0), told(1.0));
    let (less, at_most) = apart(&squeezed, &as_it_is);
    println!("the open gate at noon, squeezed or not: {less:.3} of 255 apart, {at_most} at the most");
    assert!(less < 0.3, "by day on foot the squeeze changes the view by {less} of 255");
    assert!(is[1] > GLOWS, "the open gate by day gives off its light");
    assert!(share.iter().zip(ITS_COLOURS).all(|(a, b)| (a - b).abs() < 3.0), "the event horizon's colour is not touched");
    behind_the_gate(&card, &pool, &mut f, &mut scene);
    scene.hide(Layers::ALL);
    f.later(NOON);
    f.at = away;
    // (The eye's own glow round what is brighter than the screen shows: by itself, below.)
    scene.glow_as(0.0);
    for (name, later, lit) in [("dusk", 0.0, false), ("night", 5.0 - LOW, true)] {
        f.later(later);
        f.kit = desk::torch::in_hand(lit);
        f.settled(&card, &pool, &mut scene).expect("settled");
        let new = desk::bench::picture(&card, &mut scene).expect("its picture");
        let [colour, _] = scene.as_drawn().expect("its colour");
        let light = draw::pictures::read(&card.device, &card.queue, colour.texture()).expect("read back");
        assert_eq!(light.len(), 8 * 640 * 360, "sixteen bits a colour");
        let (mut brightest, mut wrong) = (0u16, 0usize);
        for (k, n) in light.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).enumerate() {
            // (Sixteen bits of a float: its sign, five of its power, all of them set where it is without end or no number.)
            wrong += usize::from(n & 0x7c00 == 0x7c00 || (n & 0x8000 != 0 && n != 0x8000));
            brightest = if k % 4 < 3 { brightest.max(n & 0x7fff) } else { brightest };
        }
        println!("{name}: its brightest number's bits {brightest:#06x}");
        assert_eq!(wrong, 0, "{name}: numbers without end, below nought or none at all");
        assert!(lit || brightest > 0x3c00, "{name}: it holds light, which passes 1");
        let sum = |p: &[u8]| p.iter().map(|v| u64::from(*v)).sum::<u64>();
        // (Then the glow, told with the next frame: a little more light round what shines, no less anywhere.)
        // (Both a beat later with no time gone by, but for it.)
        let mut told = |glow: f64, squeeze: f64| {
            scene.glow_as(glow);
            scene.squeeze_as(squeeze);
            let mut encoder = card.device.create_command_encoder(&Default::default());
            f.beat(&card, &pool, &mut scene, &mut encoder, 0.0).expect("a beat");
            card.queue.submit([encoder.finish()]);
            f.sent(&mut scene);
            desk::bench::picture(&card, &mut scene).expect("with its glow, or without")
        };
        let (new, was, glowing) = (told(0.0, 1.0), new, told(1.0, 1.0));
        println!("{name}: a beat later {:?}, {} darker", apart(&was, &new), darker(&new, &was));
        let (more, at_most) = apart(&new, &glowing);
        println!("{name}: its glow {more:.3} of 255, {at_most} at the most");
        assert!(more > 0.0 && more < 1.5 && sum(&glowing) > sum(&new), "{name}: its glow {more} of 255");
        assert_eq!(darker(&glowing, &new), 0, "{name}: darker for its glow");
        // (The range of light squeezed: on foot the eye is set for what it sees, and the view stays as it is; never lighter for it anywhere.)
        let as_it_is = told(0.0, 0.0);
        let (less, at_most) = apart(&new, &as_it_is);
        println!("{name}: squeezed, {less:.3} of 255 apart, {at_most} at the most, {} lighter", darker(&as_it_is, &new));
        assert!(less < 0.3, "{name}: on foot the squeeze changes the view by {less} of 255");
        assert_eq!(darker(&as_it_is, &new), 0, "{name}: lighter for the squeeze");
        scene.squeeze_as(1.0);
        scene.glow_as(0.0);
        if later == 0.0 {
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
    }
}
