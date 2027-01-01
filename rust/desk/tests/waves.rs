//! The sea's waves on the card (draw/src/waves.rs): the processor's own to the centimetre; as much of the leaning lost to the roughness as the smaller copies lose.
mod common;

use draw::waves::asked;
use world::moment::Chart;
use world::moment::waves::{Body, Raising, Swell, Waves};

fn sea(wind: f64, on_lake: f64) -> Waves {
    sea_at(wind, on_lake, 412.3)
}
fn sea_at(wind: f64, on_lake: f64, time: f64) -> Waves {
    let swell = Swell { to: [0.6, 0.0, 0.8], long: 210.0, high: 1.5 };
    let raising = Raising { wind, to: [0.8, 0.0, -0.6], storm: [0.0; 3], sea: 8e5, lake: 900.0, on_lake, swell };
    let chart = Chart::default();
    let body = Body { radius: 6.2e6, pull: 8.2, push: 1.0, seed: 3000 };
    Waves::told_outright(raising, body, &chart, chart.way([1_234.0, -777.0], body.radius), time)
}

#[test]
fn the_card_s_waves_are_the_processor_s() {
    let Some(card) = common::card(false) else { return };
    let w = sea(9.0, 0.0);
    let places: Vec<[f32; 4]> = (0..100).map(|k| [(k * 37 % 401) as f32 - 200.0, (k * 91 % 367) as f32 - 180.0, 0.001, 0.0]).collect();
    let got = asked(&card.device, &card.queue, (&w.ask, &w.told), &places).expect("asked");
    let waves = w.strongest(usize::MAX);
    let mine: Vec<f64> = places.iter().map(|p| w.high(&waves, [p[0], p[1]].map(f64::from), true)).collect();
    let spread = (mine.iter().map(|h| h * h).sum::<f64>() / 100.0).sqrt();
    let most = mine.iter().zip(&got).map(|(a, b)| (a - f64::from(b[0][3])).abs()).fold(0.0, f64::max);
    println!("heights spread over {spread:.3} m, {most:.4} apart at the most, of {} waves", waves.len());
    assert!(spread > 0.3 && most < 0.01 * spread, "{most} m apart, of {spread}");
    // (Its top moved near the eye stands as high as the waves its light is told by, and goes towards its crests: up the way it leans.)
    let moved = got.iter().map(|g| (g[1][2] - g[0][3]).abs()).fold(0.0, f32::max);
    assert!(f64::from(moved) < 0.01 * spread, "its top stands {moved} m off its waves");
    let (up, aside) = got.iter().fold((0.0, 0.0), |(up, aside), g| (up + g[0][0] * g[1][1] + g[0][1] * g[1][3], aside + g[1][1].powi(2) + g[1][3].powi(2)));
    assert!(up > 0.0 && aside > 0.0, "towards its crests: {up}, {aside}");
}

/// A swell stands as high as it is told, however short a strong pull makes it (it stood six times too high at 60 m, 2027-01-01).
#[test]
fn a_short_swell_is_no_higher_than_told() {
    let chart = Chart::default();
    for (long, pull) in [(60.0, 25.0), (100.0, 15.0), (210.0, 9.81)] {
        let raising = Raising { wind: 5.0, to: [1.0, 0.0, 0.0], storm: [0.0; 3], sea: 2e5, lake: 900.0, on_lake: 0.0, swell: Swell { to: [1.0, 0.0, 0.0], long, high: 0.8 } };
        let w = Waves::told_outright(raising, Body { radius: 6e6, pull, push: 1.0, seed: 3 }, &chart, chart.way([0.0; 2], 6e6), 10.0);
        let high = 4.0 * (w.strongest(usize::MAX).iter().map(|v| 0.5 * v.high * v.high).sum::<f64>()).sqrt();
        println!("a swell of {long} m: the sea {high:.2} m high, {:.2} told", w.high_there());
        assert!((high / w.high_there() - 1.0).abs() < 0.12 && high < 1.4, "{long} m: {high} m, {} told", w.high_there());
    }
}

#[test]
fn what_a_pixel_cannot_show_goes_into_its_roughness() {
    let Some(card) = common::card(false) else { return };
    let w = sea(7.0, 0.0);
    let mut was = f32::INFINITY;
    for px in [0.002f32, 0.1, 1.0, 10.0, 100.0, 1000.0] {
        let places: Vec<[f32; 4]> = (0..16_384).map(|k| [(k % 128) as f32 * 23.7 - 1500.0, (k / 128) as f32 * 19.3 - 1200.0, px, 0.0]).collect();
        let got = asked(&card.device, &card.queue, (&w.ask, &w.told), &places).expect("asked");
        let mean = |f: &dyn Fn(&[f32; 4]) -> f32| got.iter().map(|g| f(&g[0])).sum::<f32>() / got.len() as f32;
        let (leans, left) = (mean(&|g| g[0] * g[0] + g[1] * g[1]), 1.0 - mean(&|g| g[2]));
        println!("a pixel of {px} m: they lean by {leans:.5}, {left:.5} taken from the roughness");
        assert!((leans - left).abs() < 0.1 * left.max(0.002), "a pixel of {px} m: {leans} seen, {left} taken away");
        assert!(leans <= was, "no more seen of them by a wider pixel");
        was = leans;
    }
    assert!(was == 0.0, "none from orbit");
}

/// As much of a sea is white as its wind makes it, from near, where it lies in patches, and from so high that they are a haze.
#[test]
fn a_sea_is_as_white_as_its_wind_makes_it() {
    let Some(card) = common::card(false) else { return };
    const EACH: usize = 512 * 512;
    const WIDE: [f32; 4] = [0.05, 1.0, 5.0, 300.0];
    let places: Vec<[f32; 4]> = WIDE.iter().flat_map(|px| (0..EACH).map(move |k| [(k % 512) as f32 * 5.87 - 1500.0, (k / 512) as f32 * 5.63 - 1440.0, *px, 0.0])).collect();
    let mut wrong = Vec::new();
    for wind in [3.0, 5.0, 8.0, 11.0, 15.0, 25.0] {
        let rule = world::moment::waves::whitened(wind);
        // (At several moments, more in a light wind: it whitens some 2 m² of the 47 m its waves come round in, a crest or two at once.)
        let moments = if wind < 10.0 { 12 } else { 3 };
        let mut much = [0.0; 4];
        for k in 0..moments {
            let w = sea_at(wind, 0.0, 100.0 + 43.0 * f64::from(k));
            let got = asked(&card.device, &card.queue, (&w.ask, &w.told), &places).expect("asked");
            for (sum, all) in much.iter_mut().zip(got.chunks(EACH)) {
                *sum += all.iter().map(|g| f64::from(g[1][0])).sum::<f64>() / EACH as f64 / f64::from(moments);
            }
        }
        println!("{wind} m/s: {:.3} % white by the rule; pixels of {WIDE:?} m: {:.3?}", 100.0 * rule, much.map(|m| 100.0 * m));
        wrong.extend(WIDE.iter().zip(much).filter(|(_, m)| (m - rule).abs() > 0.25 * rule + 1e-5).map(|(px, m)| (wind, *px, m, rule)));
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
