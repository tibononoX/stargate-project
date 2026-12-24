//! The recordings made good: tops that were cut drawn again, nothing off the middle, no end cut short, no seam where one goes round; what was never wrong let be.
use std::path::Path;

use sound::clips::{Clips, channels};
use sound::dsp::{Biquad, Kind, Noise, db};
use sound::mend::{Heard, flat, heard, mended, tops};

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}
/// Low noise as loud as a kawoosh, 2 s at 32 kHz, swelling and dying.
fn rumble(seed: u32) -> Vec<f32> {
    let (mut n, mut f) = (Noise::new(seed), [Biquad::new(Kind::Low, 1800.0, 0.7, 32_000.0), Biquad::new(Kind::High, 150.0, 0.7, 32_000.0)]);
    let x: Vec<f32> = (0..64_000)
        .map(|k| {
            let t = k as f32 / 32_000.0;
            let x = f[0].run(n.pink());
            f[1].run(x) * (t / 0.05).min(1.0) * (-1.5 * t).exp()
        })
        .collect();
    let most = x.iter().fold(0.0f32, |a, v| a.max(v.abs()));
    x.iter().map(|v| v / most).collect()
}

#[test]
fn tops_that_were_cut_are_drawn_again_and_whole_ones_let_be() {
    let whole = rumble(3);
    let cut: Vec<f32> = whole.iter().map(|v| (v * 2.5).clamp(-1.0, 1.0)).collect();
    let (mut same, mut again) = (whole.clone(), cut.clone());
    let (was, found) = (tops(&mut same), tops(&mut again));
    // (How far each is from the whole one.)
    let far = |x: &[f32]| db(rms(&x.iter().zip(&whole).map(|(a, b)| a - 2.5 * b).collect::<Vec<_>>()) / rms(&whole) / 2.5);
    println!("whole: {was:?}; cut: {found:?}; from the whole one, dB: cut {:.1}, worked out again {:.1}", far(&cut), far(&again));
    assert!(was[1] == 0.0 && same == whole && found[1] > 0.02 && far(&again) < far(&cut) - 1.5);
}

#[test]
fn every_recording_of_the_game_is_made_good() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/sounds");
    let began = std::time::Instant::now();
    let (names, wrong) = Clips::read(&dir);
    println!("all read in {:.2} s", began.elapsed().as_secs_f32());
    assert!(wrong.is_empty() && names.names.len() >= 36, "{wrong:?}");
    println!("name: flat at its top, drawn again, off the middle, s of silence before it, its burst, s its end fades; how loud its last hundredth, its top over its loudness");
    let mut worst = 0.0f32;
    let mut long = 0.0;
    // (Those we make are among them: nothing of them to make good.)
    for name in names.names.iter().filter(|n| !n.starts_with("jumper/")) {
        let (channels, rate) = channels(&std::fs::read(dir.join(format!("{name}.mp3"))).unwrap_or_default()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let began = std::time::Instant::now();
        let (x, f) = mended(channels, rate, heard(name));
        long += began.elapsed().as_secs_f32();
        let w = (rate * 0.01) as usize;
        let most = x.chunks(w).map(rms).fold(0.0, f32::max);
        let ends = db(rms(&x[x.len() - w..]) / most);
        let burst = x.iter().position(|v| v.abs() > 0.25 * x.iter().fold(0.0f32, |a, v| a.max(v.abs()))).unwrap_or(0) as f32 / rate;
        let crest = db(x.iter().fold(0.0f32, |a, v| a.max(v.abs())) / most);
        let left = flat(&x);
        println!("{name}: {:.2} (now {left:.2}), {:.3}, {:+.3}, {:.3}, {burst:.3}, {:.2}; {ends:.0}, {crest:.1}", f.flat, f.drawn, f.off, f.silent, f.fades);
        if ["stargate/gate", "stargate/iris", "stargate/ring", "stargate/chev", "dhd/"].iter().any(|n| name.starts_with(n)) {
            worst = worst.max(left);
        }
        assert!((x.iter().sum::<f32>() / x.len() as f32).abs() < 0.004, "{name}: off the middle");
        match heard(name) {
            Heard::Once => assert!(ends < -30.0, "{name}: cut short, {ends}"),
            // (Where it goes round, no step greater than it has inside.)
            Heard::Round(_) => {
                let step = x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
                assert!((x[0] - x[x.len() - 1]).abs() <= step, "{name}: a seam");
            }
        }
    }
    println!("the flattest now {worst:.2}; all made good in {long:.2} s");
    assert!(worst < 0.3 && long < 1.5);
}
