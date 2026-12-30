//! The sea's waves on the card (draw/src/waves.rs): the processor's own to the centimetre; as much of the leaning lost to the roughness as the smaller copies lose.
mod common;

use draw::waves::asked;
use world::moment::Chart;
use world::moment::waves::{Body, Raising, Swell, Waves};

fn sea(wind: f64, on_lake: f64) -> Waves {
    let swell = Swell { to: [0.6, 0.0, 0.8], long: 210.0, high: 1.5 };
    let raising = Raising { wind, to: [0.8, 0.0, -0.6], sea: 8e5, lake: 900.0, on_lake, swell };
    let chart = Chart::default();
    let body = Body { radius: 6.2e6, pull: 8.2, push: 1.0, seed: 3000 };
    Waves::told_outright(raising, body, &chart, chart.way([1_234.0, -777.0], body.radius), 412.3)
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
    let most = mine.iter().zip(&got).map(|(a, b)| (a - f64::from(b[3])).abs()).fold(0.0, f64::max);
    println!("heights spread over {spread:.3} m, {most:.4} apart at the most, of {} waves", waves.len());
    assert!(spread > 0.3 && most < 0.01 * spread, "{most} m apart, of {spread}");
}

#[test]
fn what_a_pixel_cannot_show_goes_into_its_roughness() {
    let Some(card) = common::card(false) else { return };
    let w = sea(7.0, 0.0);
    let mut was = f32::INFINITY;
    for px in [0.002f32, 0.1, 1.0, 10.0, 100.0, 1000.0] {
        let places: Vec<[f32; 4]> = (0..16_384).map(|k| [(k % 128) as f32 * 23.7 - 1500.0, (k / 128) as f32 * 19.3 - 1200.0, px, 0.0]).collect();
        let got = asked(&card.device, &card.queue, (&w.ask, &w.told), &places).expect("asked");
        let mean = |f: &dyn Fn(&[f32; 4]) -> f32| got.iter().map(f).sum::<f32>() / got.len() as f32;
        let (leans, left) = (mean(&|g| g[0] * g[0] + g[1] * g[1]), 1.0 - mean(&|g| g[2]));
        println!("a pixel of {px} m: they lean by {leans:.5}, {left:.5} taken from the roughness");
        assert!((leans - left).abs() < 0.1 * left.max(0.002), "a pixel of {px} m: {leans} seen, {left} taken away");
        assert!(leans <= was, "no more seen of them by a wider pixel");
        was = leans;
    }
    assert!(was == 0.0, "none from orbit");
}
