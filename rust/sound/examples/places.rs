//! Whole places as the game plays them to two speakers, with nobody living there: what a recording made there is held against (docs/rust-plan/21-the-sound/12-beside-real-recordings.md).
//! `cargo run --profile live -p sound --example places -- <folder>`.
use std::sync::Arc;

use base::glam::Vec3;
use rules::environment::Biome;
use rules::system::Life;
use sound::RATE;
use sound::beds::{BARE, Land, Of, Patch, Run, Water};
use sound::clips::Clips;
use sound::covers::COVERS;
use sound::ears::{Ears, Layout};
use sound::life::Moment;
use sound::loudness::Range;
use sound::own::Own;
use sound::place::{EARTH, Nothing};
use sound::render::{Between, write_wav};
use sound::score::{Listener, World};
use sound::wind::{Spot, rough_of};

/// Land all of one cover; a water from so many metres north of the ear on, a river four metres wide.
struct Place {
    cover: &'static str,
    water: Option<(Water, f32)>,
    run: Option<Run>,
}
impl Land for Place {
    fn at(&self, _: f32, north: f32) -> Patch {
        let k = COVERS.iter().position(|c| c.name == self.cover).unwrap_or_else(|| panic!("no cover {}", self.cover));
        let dry = Patch { trees: COVERS[k].trees, grass: COVERS[k].grass, of: Of::Cover(k as u8), ..BARE };
        match self.water {
            None => dry,
            Some((w @ Water::River(_), off)) => {
                let away = (off - north).max(north - off - 4.0).max(0.0);
                Patch { water: if away == 0.0 { w } else { Water::Dry }, away, run: self.run, ..dry }
            }
            Some((w, off)) => Patch { water: if north > off { w } else { Water::Dry }, over: 0.05 * (off - north), ..dry },
        }
    }
}

fn main() {
    let folder = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "out/places".into()));
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    let dry = |cover| Place { cover, water: None, run: None };
    let river = |much, froude| Place { cover: "steppe", water: Some((Water::River(much), 2.0)), run: Some(Run { froude, fall: 0.02 * froude }) };
    let all = [
        ("steppe 6", dry("steppe"), 6.0),
        ("steppe 12", dry("steppe"), 12.0),
        ("bare 6", dry("ice"), 6.0),
        ("bare 12", dry("ice"), 12.0),
        ("woods 6", dry("woods"), 6.0),
        ("woods 12", dry("woods"), 12.0),
        ("taiga 12", dry("taiga"), 12.0),
        ("marsh 8", dry("marsh"), 8.0),
        ("brook", river(0.08, 0.35), 2.0),
        ("quick river", river(0.5, 0.95), 2.0),
        ("beach", Place { cover: "beach", water: Some((Water::Sea, 6.0)), run: None }, 4.0),
        ("beach afar", Place { cover: "beach", water: Some((Water::Sea, 200.0)), run: None }, 4.0),
    ];
    for (name, land, breeze) in all {
        let mut b = Between::new(Ears::Speakers(Layout::Stereo), Range::Cinema, Arc::new(Clips::default()), RATE);
        b.hearing.heard_by(&Own::game());
        b.hearing.world(&World { biome: Biome::Forest, variant: None, lives: Life::None, habitability: 0.8, seed: 5 });
        let l = Listener { at: [0.0, 1.7, 0.0], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
        let m = Moment { sun: 40.0, rising: Some(true), season: None, celsius: 15.0, wind: breeze };
        let here = land.at(0.0, 0.0);
        let spot = Spot { breeze, high: 1.7, rough: rough_of(here.trees, here.grass, land.cover == "ice"), rise: 0.0, from: Vec3::X };
        let pcm = b.render(56.0, |h, t| h.beat(t, &l, &Nothing, &land, &m, &spot));
        let told: Vec<String> = b.hearing.told().iter().filter(|t| t.spl > 0.0).map(|t| format!("{} {:.0}", t.row.name, t.spl)).collect();
        println!("{name}: {}", told.join(", "));
        // (Its first seconds, as it comes in, are left out.)
        write_wav(&folder.join(format!("{name}.wav")), &pcm[(12.0 * RATE) as usize..], 2, RATE).unwrap_or_else(|e| panic!("{e}"));
    }
}
