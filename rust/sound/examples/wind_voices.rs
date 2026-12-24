//! The wind's voices proposed (`sound/src/blown.rs`), each beside today's, to listen to: on a cover that has it, the same wind rising from a breeze to a strong
//! one, first as the game plays it, then as proposed; what grows there, the wind itself and nothing else. A file each, and how loud each half is.
//! `cargo run --profile live -p sound --example wind_voices -- <folder>`.
use std::path::Path;
use std::sync::Arc;

use base::glam::Vec3;
use rules::environment::{Biome, Season};
use rules::system::Life;
use sound::RATE;
use sound::beds::{BARE, Land, Of, Patch};
use sound::blown::OF_COVERS;
use sound::clips::Clips;
use sound::covers::COVERS;
use sound::ears::{Ears, HEADS};
use sound::layers::Layers;
use sound::life::Moment;
use sound::loudness::Range;
use sound::meter::Meter;
use sound::place::{EARTH, Nothing};
use sound::proposed::{Proposed, Set};
use sound::render::{Between, write_wav};
use sound::score::{Listener, World};
use sound::wind::{BREEZE, Spot, crown, rough_of};

/// The covers heard, one for each voice, by their names.
const HEARD: [(&str, &str, Option<Season>); 11] = [
    ("taiga", "pine needles", None),
    ("woods", "broad leaves", None),
    ("evergreen forest", "hard leaves", None),
    ("marsh", "reeds", None),
    ("steppe", "stiff dry grass", None),
    ("meadows", "soft grass", None),
    ("heath and moor", "heather", None),
    ("sand sea", "blown sand", None),
    ("bare rock", "rock edges", None),
    ("badlands", "a gully", None),
    ("woods", "bare twigs, in winter", Some(Season::Winter)),
];
/// s, each half; the wind it rises to and from, times the breeze's own.
const HALF: f32 = 14.0;
const RISES: (f32, f32) = (0.7, 2.2);

struct All(Patch);
impl Land for All {
    fn at(&self, _: f32, _: f32) -> Patch {
        self.0
    }
}

fn main() -> std::io::Result<()> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    std::fs::create_dir_all(&folder)?;
    for (n, (cover, told, season)) in HEARD.iter().enumerate() {
        let Some(c) = COVERS.iter().position(|k| k.name == *cover) else { continue };
        let k = &COVERS[c];
        let land = All(Patch { trees: k.trees, grass: k.grass, of: Of::Cover(c as u8), ..BARE });
        let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()), RATE);
        b.hearing.layers = Layers::ALL;
        b.hearing.world(&World { biome: Biome::Plains, variant: None, lives: Life::None, habitability: 0.0, seed: 11 });
        let mut meter = Meter::new(Ears::Headphones(HEADS[1]), RATE);
        let l = Listener { at: [0.0, 1.7, 0.0], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
        let pcm = b.render(2.0 * HALF, |h, t| {
            let t = t as f32;
            h.proposed = if t >= HALF { Proposed { wind: Some(Set::OWN), ..Proposed::default() } } else { Proposed::default() };
            let share = (t % HALF) / HALF;
            let wind = BREEZE * (RISES.0 + (RISES.1 - RISES.0) * share);
            // (In a wood the ear is told as high as its crowns: both halves are then blown by the wind up there, so that the voice alone differs.)
            let rough = rough_of(k.trees, k.grass, false);
            let spot = Spot { breeze: wind, high: 1.7f32.max(crown(rough)), rough, rise: 0.0, from: Vec3::Z };
            let m = Moment { sun: 40.0, rising: Some(true), season: *season, celsius: 15.0, wind: h.wind.speed };
            h.beat(f64::from(t), &l, &Nothing, &land, &m, &spot);
        });
        meter.hear(&pcm);
        let half = meter.steps() / 2;
        println!("{told} ({cover}, {:?}): today's {:.1} LUFS, proposed {:.1}", OF_COVERS[c], meter.over(0, half).whole, meter.over(half, 2 * half).whole);
        write_wav(&Path::new(&folder).join(format!("{:02} {told}, as today then as proposed.wav", n + 1)), &pcm, 2, RATE)?;
    }
    Ok(())
}
