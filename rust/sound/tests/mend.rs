//! The recordings tidied: nothing off the middle, no end cut short, no seam where one goes round; what is heard in them let be.
use std::path::Path;

use sound::clips::{Clips, channels};
use sound::dsp::{Biquad, Kind, db};
use sound::mend::{Heard, heard, mended};

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}
#[test]
fn every_recording_of_the_game_is_sound_and_as_it_was() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/sounds");
    let began = std::time::Instant::now();
    let (names, wrong) = Clips::read(&dir);
    println!("all read in {:.2} s", began.elapsed().as_secs_f32());
    assert!(wrong.is_empty() && names.names.len() >= 36, "{wrong:?}");
    println!("name: off the middle, s of silence before it, s its end fades; how loud its last hundredth, how much of it is as it was");
    let mut least = 1.0f32;
    let mut long = 0.0;
    // (Those we make are among them: nothing of them to make good.)
    for name in names.names.iter().filter(|n| !n.starts_with("jumper/") && !n.starts_with("teltak/")) {
        let (channels, rate) = channels(&std::fs::read(dir.join(format!("{name}.mp3"))).unwrap_or_default()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let began = std::time::Instant::now();
        let many = channels.len() as f32;
        let was: Vec<f32> = (0..channels[0].len()).map(|k| channels.iter().map(|c| c[k]).sum::<f32>() / many).collect();
        let (x, f) = mended(channels, rate, heard(name));
        long += began.elapsed().as_secs_f32();
        let w = (rate * 0.01) as usize;
        let most = x.chunks(w).map(rms).fold(0.0, f32::max);
        let ends = db(rms(&x[x.len() - w..]) / most);
        // (From where it is over its beginning, if it goes round, to where its end fades.)
        let (from, over) = ((f.silent * rate).round() as usize, if heard(name) == Heard::Once { 0 } else { (f.fades * rate) as usize });
        let till = x.len() - if heard(name) == Heard::Once { (f.fades * rate) as usize } else { 0 };
        // (Over 40 Hz: what was under hearing is gone, as it should be.)
        let over_all = |x: &[f32]| {
            let (mut high, mut y) = (Biquad::new(Kind::High, 40.0, 0.7, rate), x.to_vec());
            high.block(&mut y);
            y
        };
        let (now, then) = (over_all(&x), over_all(&was));
        let (a, b) = (&now[over..till], &then[from + over..from + till]);
        let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| f64::from(x * y)).sum::<f64>();
        let same = (dot(a, b) / (dot(a, a) * dot(b, b)).sqrt()) as f32;
        println!("{name}: {:+.3}, {:.3}, {:.2}; {ends:.0}, {same:.4}", f.off, f.silent, f.fades);
        least = least.min(same);
        assert!((x.iter().sum::<f32>() / x.len() as f32).abs() < 0.004, "{name}: off the middle");
        match heard(name) {
            Heard::Once | Heard::Takes => assert!(ends < -30.0, "{name}: cut short, {ends}"),
            // (Where it goes round, no step greater than it has inside.)
            Heard::Round(_) => {
                let step = x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
                assert!((x[0] - x[x.len() - 1]).abs() <= step, "{name}: a seam");
            }
        }
    }
    println!("the least as it was {least:.4}; all read over in {long:.2} s");
    assert!(least > 0.98 && long < 1.0);
}
