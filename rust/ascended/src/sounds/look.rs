//! What the audio tuner is asked to have heard: where, when, in what wind and air, which layers of it, by which ears; and what is told of it, for its map
//! and its orders.
use desk::aloud::HEAD;
use rules::environment::Biome;
use sound::layers::{Layer, Layers, Told};
use sound::loudness::Range;
use sound::table::{Row, Src, TABLE};
use world::numbers::covers::COVERS;

use super::places::{coast, hour_of, warmth};

pub const RANGES: [(&str, Range); 3] = [("Night", Range::Night), ("Normal", Range::Normal), ("Cinema", Range::Cinema)];
/// The layers there is something of in the game today.
pub const LAYERS: [Layer; 12] = [
    Layer::Wind,
    Layer::Leaves,
    Layer::Water,
    Layer::Birds,
    Layer::Insects,
    Layer::Frogs,
    Layer::Beasts,
    Layer::Strange,
    Layer::Steps,
    Layer::Gate,
    Layer::Jumper,
    Layer::Screens,
];
/// The hardest wind asked for, m/s; the coldest and the warmest, °C.
pub const GUST: f64 = 30.0;
pub const WARM: [f64; 2] = [-40.0, 50.0];
/// What is heard, and how, as asked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// A cover by its number in `COVERS`; none: the world opened, where its view's eye is.
    pub cover: Option<usize>,
    /// All of it heard as this biome, as the game was before its land was asked; none: by its cover, as the game is.
    pub biome: Option<Biome>,
    pub shore: bool,
    pub brook: bool,
    pub pond: bool,
    pub hour: f64,
    /// Of `SEASONS`.
    pub season: usize,
    /// m/s over open ground.
    pub wind: f32,
    pub celsius: f32,
    /// Of `LIVES`, of `AIRS`.
    pub life: usize,
    pub air: usize,
    /// Its voices' own seed; none: the world's.
    pub seed: Option<u32>,
    pub layers: Layers,
    /// This one alone, whatever `layers` says.
    pub alone: Option<Layer>,
    pub steps: bool,
    pub gate: bool,
    pub jumper: bool,
    /// Which way the ear looks, degrees from north by east; how far what is drawn reaches, m.
    pub turned: f64,
    pub reach: f64,
    /// Through headphones, by one of `HEADS`; past them, the speakers.
    pub out: usize,
    /// Of `RANGES`; the volume, 0 to 1; heard at all.
    pub range: usize,
    pub whole: f32,
    pub on: bool,
}
impl Default for Look {
    fn default() -> Look {
        let mut l = Look {
            cover: None,
            biome: None,
            shore: false,
            brook: false,
            pond: false,
            hour: hour_of(0, None),
            season: 0,
            wind: sound::wind::BREEZE,
            celsius: 15.0,
            life: 3,
            air: 2,
            seed: None,
            layers: Layers::ALL,
            alone: None,
            steps: false,
            gate: false,
            jumper: false,
            turned: 0.0,
            reach: 150.0,
            out: HEAD,
            range: 1,
            whole: ui::settings::Sound::default().whole,
            on: true,
        };
        l.placed(4);
        l
    }
}
impl Look {
    /// On another cover, as the game hears it: by that cover, a shore if it lies by the sea, its warmth.
    pub fn placed(&mut self, cover: usize) {
        let c = COVERS[cover];
        (self.cover, self.biome, self.shore, self.brook, self.pond, self.celsius) = (Some(cover), None, coast(c), false, false, warmth(c));
    }
    pub fn heard(&self) -> Layers {
        self.alone.map_or(self.layers, Layers::alone)
    }
}

/// s a call stays drawn once it is over.
pub const LINGERS: f64 = 1.5;
/// A sound as it is drawn: what was last told of it, how long since it was, s.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub told: Told,
    pub since: f64,
}
/// The place as it is now, in figures.
#[derive(Clone, Copy, Debug)]
pub struct Figures {
    /// What the place is heard as; none: by its own land, each cover its own.
    pub biome: Option<Biome>,
    /// What lasts at the ear, and what the ear is used to, dB SPL.
    pub lasting: f32,
    pub used: f32,
    /// At the ear, m/s, and where from, degrees from north by east.
    pub wind: f32,
    pub from: f64,
    /// The sun over the horizon, degrees, going up or not.
    pub sun: (f64, bool),
    /// Sounds that had no voice since the place was taken.
    pub unplayed: u32,
}
/// The game's recordings, by their rows.
pub fn recorded() -> impl Iterator<Item = &'static Row> {
    TABLE.iter().filter(|r| matches!(r.src, Src::Clip(_)))
}
