//! The jumper through the air, written as recordings: from outside and from its cabin, faster and faster (`slow` to its most), its engine off, then coasting, then
//! pushed: `cargo run --profile live -p sound --example jumper_heard -- <folder>`. Told, each: dBFS, by octaves, how much it swells (dB, from one twentieth of a second to another).
use sound::RATE;
use sound::clips::Clips;
use sound::craft::{Engine, Ship};
use sound::render::{band, channel, level, write_wav};

/// Its speed against the most the air there lets it have, held so long, s.
const FAST: [f32; 7] = [0.0, 0.06, 0.15, 0.3, 0.5, 0.75, 1.0];
const HELD: f32 = 4.0;
fn flown(clips: &Clips, ship: Ship, aboard: bool, up: f32, strain: f32) -> Vec<f32> {
    let mut sides = [0, 1].map(|k| Engine::of((ship, &ship.voice()), clips, k, aboard, 77, RATE));
    let mut all = Vec::new();
    for fast in FAST {
        for _ in 0..(HELD * RATE) as usize / 128 {
            let heard = sides.each_mut().map(|e| {
                (e.up, e.strain, e.press, e.pods) = (up, strain, fast * fast, 1.0);
                let mut out = [0.0; 128];
                e.fill(&mut out, clips, RATE);
                out
            });
            all.extend((0..128).flat_map(|i| heard.map(|h| h[i])));
        }
    }
    all
}
fn main() {
    let folder = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "out/jumper".into()));
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    let clips = Clips::default().made();
    // (`teltak` after the folder: the Tel'tak's.)
    let ship = if std::env::args().nth(2).is_some_and(|a| a == "teltak") { Ship::Teltak } else { Ship::Jumper };
    // What is heard of it once, each side as it is made.
    for (k, name) in clips.names.iter().enumerate().filter(|(_, n)| n.starts_with(&ship.recording("")) && n.ends_with(" 0")) {
        let Some(other) = clips.find(&format!("{} 1", &name[..name.len() - 2])) else { continue };
        let both: Vec<f32> = clips.pcm[k].iter().zip(&clips.pcm[other]).flat_map(|(a, b)| [*a, *b]).collect();
        write_wav(&folder.join(format!("{}.wav", name.replace('/', " "))), &both, 2, RATE).unwrap_or_else(|e| panic!("{e}"));
    }
    for (name, aboard, up, strain) in [
        ("outside, the air alone", false, 0.0, 0.0),
        ("outside, coasting", false, 1.0, 0.0),
        ("outside, pushed", false, 1.0, 0.7),
        ("cabin, the air alone", true, 0.0, 0.0),
        ("cabin, coasting", true, 1.0, 0.0),
        ("cabin, pushed", true, 1.0, 0.7),
    ] {
        let pcm = flown(&clips, ship, aboard, up, strain);
        write_wav(&folder.join(format!("{name}.wav")), &pcm, 2, RATE).unwrap_or_else(|e| panic!("{e}"));
        println!("{name}");
        let x = channel(&pcm, 2, 0);
        for (part, fast) in x.chunks((HELD * RATE) as usize / 128 * 128).zip(FAST) {
            // (Its first second left out: it is eased there.)
            let x = &part[RATE as usize..];
            let each: Vec<f32> = x.chunks((0.05 * RATE) as usize).map(level).collect();
            let mean = each.iter().sum::<f32>() / each.len() as f32;
            let swells = (each.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / each.len() as f32).sqrt();
            let octaves = [45.0, 90.0, 180.0, 355.0, 710.0, 1400.0, 2800.0, 5600.0].map(|lo| band(x, lo, 2.0 * lo, RATE));
            println!("  {fast:.2}: {:6.1} dB, from 45 Hz {octaves:.0?}, swells {swells:.1}", level(x));
        }
    }
}
