//! A step is heard as it is struck: how soon each ground's is loud, from the moment its boot is told to be down.
use sound::RATE;
use sound::foley::GROUNDS;
use sound::treads::{Act, tread};

/// ms from its start until it is within 6 dB of its loudest hundredth of a second, the middle of nine takes.
fn loud_after(ground: sound::foley::Ground, act: Act) -> f32 {
    const PART: usize = 96;
    let mut all: Vec<f32> = (0..9u32)
        .map(|k| {
            let mut t = tread(ground, act, 40 + k * 7919, RATE);
            let mut x = vec![0.0f32; (0.4 * RATE) as usize / 128 * 128];
            x.chunks_mut(128).for_each(|c| {
                t.fill(c, RATE);
            });
            let parts: Vec<f32> = x.windows(5 * PART).step_by(PART).map(|c| c.iter().map(|v| v * v).sum::<f32>()).collect();
            let most = parts.iter().copied().fold(0.0, f32::max);
            parts.iter().position(|p| *p > most * 0.25).unwrap_or(0) as f32 * PART as f32 / RATE * 1000.0
        })
        .collect();
    all.sort_by(f32::total_cmp);
    all[4]
}

#[test]
fn a_step_is_loud_as_it_is_struck() {
    for g in GROUNDS {
        let ms = [Act::Heel, Act::Ball, Act::Run].map(|a| loud_after(g, a));
        println!("{g:?}: loud {ms:.0?} ms after it is struck (heel, ball, run)");
        // (A walk's ball rolls on: soft ground gives way under it by and by.)
        assert!(ms[0] < 12.0 && ms[1] < 40.0 && ms[2] < 12.0, "{g:?}: {ms:.0?}");
    }
}
