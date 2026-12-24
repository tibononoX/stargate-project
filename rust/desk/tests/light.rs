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

/// How wide that glass sees, degrees.
const NARROW: f32 = 7.0;

/// How many of its numbers are darker than the other's by more than the noise.
fn darker(a: &[u8], than: &[u8]) -> usize {
    a.iter().zip(than).filter(|(x, y)| x.saturating_add(3) < **y).count()
}

/// Turned as a window turns it: once the programs of that end are made.
fn turned(card: &Card, pool: &Pool, scene: &mut Scene, on: bool) {
    while !scene.light_ready(&card.device, pool, on, None).expect("its programs") {
        pool.rest(2);
    }
    scene.light_turned((&card.device, &card.queue), on).expect("turned");
}

/// A red sun low in an open sky (Chulak), by its gate, then the night by his flashlight: the eye wide open before a lamp, the most light there is in its units. (Where
/// no wood stands: the ground under one has another light of its own with the new light, step L3b.)
/// The sun in the eye is added as the light it is, no more laid as a screen: never more than today's. And it lies over all the eye sees and takes no colour from it: summed
/// before the eye's curve, this sun's made a pink ring in the sky round it (2026-12-24).
#[test]
fn the_light_is_given_to_the_screen_at_the_end() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { place: [0.0, 4.0, 1.7, 180.0, -14.0], hour: Some(16.3), now: Some(1_765_000_000_000.0), clear: true, ..From::default() };
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(1_700_000_203), &from, ([640, 360], common::PLAIN), trust).expect("a world");
    scene.smoothing().edges = Edges::Off;
    // (With the whole sun in the view, its glare is what differs: 2.7 of 255.)
    // (The eye's own glow round what is brighter than the screen shows is what the new light adds: by itself, below.)
    scene.glow_as(0.0);
    for (name, later, lit, glare, most) in [("dusk but for the sun in the eye", 0.0, false, false, 0.25), ("dusk", 0.0, false, true, 4.0), ("night", 5.0, true, true, 0.1)] {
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
        scene.glow_as(1.0);
        f.settled(&card, &pool, &mut scene).expect("settled");
        let glowing = desk::bench::picture(&card, &mut scene).expect("with its glow");
        let (more, at_most) = apart(&new, &glowing);
        println!("{name}: its glow {more:.3} of 255, {at_most} at the most");
        assert!(more > 0.0 && more < 1.5 && sum(&glowing) > sum(&new), "{name}: its glow {more} of 255");
        assert_eq!(darker(&glowing, &new), 0, "{name}: darker for its glow");
        scene.glow_as(0.0);
        if later == 0.0 && glare {
            // (Straight at it through a narrow glass: the ring was a degree or so round it.)
            let (at, wide) = (f.at, 2.0 * f.wide().atan().to_degrees());
            let [x, y, z] = f.over.light.hour.sun.at;
            f.widen(NARROW);
            (f.at.yaw, f.at.pitch) = ((-x).atan2(z), (-y).asin());
            f.settled(&card, &pool, &mut scene).expect("settled");
            let new = desk::bench::picture(&card, &mut scene).expect("the sun in the eye");
            scene.hide(Layers::ALL.with(Layer::SunInTheEye, false));
            f.settled(&card, &pool, &mut scene).expect("settled");
            let after = desk::bench::picture(&card, &mut scene).expect("without the sun in the eye");
            let (_, most) = apart(&new, &after);
            println!("{name}: {most} at the most for the sun in the eye; {} numbers darker for it", darker(&new, &after));
            assert!(most > 20, "{name}: the sun is in the view");
            assert_eq!(darker(&new, &after), 0, "{name}: darker for the sun in the eye");
            scene.hide(Layers::ALL);
            f.widen(wide);
            f.at = at;
        }
        turned(&card, &pool, &mut scene, false);
    }
}
