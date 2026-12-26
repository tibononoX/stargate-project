//! A ride through the wormhole written out to be heard and measured: stepped in at 1 s, its stars at 6.5, all white at 16. `cargo run --profile live -p sound
//! --example ride -- <folder>`: on headphones and on two speakers, each beside how loud it is; then in
//! through a gate's water, out again, in for good and out of the one there (`through.wav`).
use std::path::Path;
use std::sync::Arc;

use sound::clips::Clips;
use sound::ears::{Ears, HEADS, Layout};
use sound::meter::Meter;
use sound::mixer::{Mixer, Order};
use sound::render::{band, channel, level, render, write_wav};
use sound::ride::{Band, Riding, STILL, Told};
use sound::{BLOCK, RATE};

#[path = "../tests/through/mod.rs"]
mod through;

fn main() {
    let to = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let (clips, _) = Clips::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/sounds"));
    let clips = Arc::new(clips);
    let began = std::time::Instant::now();
    for (name, ears) in [("headphones", Ears::Headphones(HEADS[1])), ("speakers", Ears::Speakers(Layout::Stereo))] {
        let mut m = Mixer::new(ears, RATE, clips.clone());
        let (mut told, mut blocks) = (0usize, 0u32);
        let pcm = render(&mut m, 21.0, |m, s| {
            blocks += 1;
            let t = s - 1.0;
            if !(0.0..=16.15).contains(&t) {
                if t > 0.0 {
                    m.order(Order::Ride(Told::Over));
                }
                return;
            }
            if told == 0 {
                m.order(Order::Ride(Told::Begins(77)));
            }
            let now = Riding { t, leans: (t * 0.6).sin() * 0.7, bend: 0.35 + 0.35 * (t * 0.9).cos(), white: (t > 11.0).then_some(15.0), stars: (t > 2.1).then_some(5.5), ..STILL };
            m.order(Order::Ride(Told::Goes(now)));
            while told < 14 && 1.0 + 1.05 * (told as f32) < t + 6.0 {
                let which = told % 5;
                m.order(Order::Ride(Told::Passes(Band {
                    at: 1.0 + 1.05 * told as f32,
                    goes: if which == 0 || which == 3 { 10.0 } else { -8.0 },
                    long: 1.5 + which as f32,
                    bright: 0.7 + 0.06 * which as f32,
                })));
                told += 1;
            }
        });
        let mut whole = Meter::new(ears, RATE);
        pcm.chunks_exact(BLOCK * 2).for_each(|b| whole.hear(b));
        let l = channel(&pcm, 2, 0);
        println!("{name}: {:?}", whole.all());
        println!("  each half second, dB: {:?}", l.chunks(RATE as usize / 2).map(|x| level(x).round()).collect::<Vec<_>>());
        for (part, a, b) in
            [("stepping in", 1.0, 3.0), ("the tunnel", 3.2, 6.0), ("the stars", 6.6, 9.0), ("the clouds", 11.0, 13.4), ("the end", 13.6, 16.0), ("its blow", 16.0, 17.0)]
        {
            let x = &l[(a * RATE) as usize..(b * RATE) as usize];
            let of: Vec<f32> =
                [[25.0, 60.0], [60.0, 125.0], [125.0, 250.0], [250.0, 500.0], [500.0, 1000.0], [1000.0, 2000.0], [2000.0, 4000.0], [4000.0, 8000.0], [8000.0, 16000.0]]
                    .map(|[a, b]| band(x, a, b, RATE).round())
                    .to_vec();
            println!("  {part}: {:.1} dB, its octaves {of:?}", level(x));
        }
        if let Err(e) = write_wav(&Path::new(&to).join(format!("ride-{name}.wav")), &pcm, 2, RATE) {
            println!("{e}");
        }
    }
    let pcm = through::gone_through(&clips, Ears::Headphones(HEADS[1]), |_, _| {});
    if let Err(e) = write_wav(&Path::new(&to).join("through.wav"), &pcm, 2, RATE) {
        println!("{e}");
    }
    println!("42 s and 28 made in {:.2} s", began.elapsed().as_secs_f32());
}
