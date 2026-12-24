//! How loud each cover is at the ear, by its cover and as the biome its gate gave it: the Audio Tuner's own levels, layer by layer, with no window and nothing
//! played. Each is the mean of what is heard over some seconds, at the four named hours, by several worlds' voices.
//! A cover named (`two_ways "Swamp forest"`): that one alone, each layer hour by hour.
use ascended::families::rows::words;
use ascended::sounds::Sounds;
use ascended::sounds::look::LAYERS;
use ascended::sounds::places::{TIMES, biome_of, hour_of, names};
use rules::environment::Biome;
use sound::clips::Clips;
use world::numbers::covers::COVERS;

/// Worlds whose voices are heard; s of each, once its first calls are over.
const SEEDS: u32 = 6;
const HEARD: usize = 12;
const BEATS: usize = 10;

fn db(power: f64) -> String {
    if power < 1.0 { "  -".into() } else { format!("{:3.0}", 10.0 * power.log10()) }
}
/// The mean power of each layer at an hour of `TIMES`.
fn levels(s: &mut Sounds, cover: usize, time: usize, by: Option<Biome>) -> [f64; LAYERS.len()] {
    let mut sum = [0.0; LAYERS.len()];
    for seed in 1..=SEEDS {
        s.look.placed(cover);
        (s.look.hour, s.look.biome, s.look.seed) = (hour_of(time, None), by, Some(seed * 77));
        s.again();
        for k in 0..(HEARD + 3) * BEATS {
            s.beat(None, 1.0 / BEATS as f64);
            if k >= 3 * BEATS {
                for (sum, l) in sum.iter_mut().zip(s.levels).filter(|(_, l)| *l > 0.0) {
                    *sum += 10f64.powf(f64::from(l) / 10.0);
                }
            }
        }
    }
    sum.map(|p| p / (SEEDS as usize * HEARD * BEATS) as f64)
}

fn main() {
    let mut s = Sounds::unplayed(Clips::default());
    let one = std::env::args().nth(1);
    println!("dB at the ear, by its cover / as before; then each layer over the four hours");
    for (k, name) in names().iter().enumerate().filter(|(_, n)| one.as_ref().is_none_or(|o| n.eq_ignore_ascii_case(o))) {
        let before = biome_of(COVERS[k]);
        let two = [None, Some(before)].map(|by| [0, 1, 2, 3].map(|t| levels(&mut s, k, t, by)));
        let mut line = format!("{name:<24} {:<14}", words(&format!("{before:?}")));
        for (t, (time, _)) in TIMES.iter().enumerate() {
            let [now, was] = [0, 1].map(|w| two[w][t].iter().sum::<f64>());
            line += &format!(" {time} {}/{}", db(now), db(was));
        }
        line += " |";
        for (i, layer) in LAYERS.iter().enumerate() {
            let [now, was] = [0, 1].map(|w| two[w].iter().map(|t| t[i]).sum::<f64>() / 4.0);
            if now.max(was) >= 1.0 {
                line += &format!(" {layer:?} {}/{}", db(now).trim(), db(was).trim());
            }
        }
        println!("{line}");
        for (t, (time, _)) in TIMES.iter().enumerate().filter(|_| one.is_some()) {
            let each = LAYERS.iter().enumerate().filter(|(i, _)| two[0][t][*i].max(two[1][t][*i]) >= 1.0);
            println!("  {time}:{}", each.map(|(i, l)| format!(" {l:?} {}/{}", db(two[0][t][i]).trim(), db(two[1][t][i]).trim())).collect::<String>());
        }
    }
}
