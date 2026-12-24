//! What the audio tuner is asked to have heard: where, when, in what wind and air, which layers of it, by which ears; and what is told of it, for its map
//! and its orders.
use desk::aloud::HEAD;
use rules::environment::Biome;
use sound::layers::{Layer, Layers, Told};
use sound::loudness::Range;
use sound::table::{Row, Src, TABLE};
use world::numbers::covers::COVERS;

use super::places::{EDGE, coast, hour_of, warmth};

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
/// Whose propositions: a layer's own, or what more than one of them has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    Of(Layer),
    Hides,
    Night,
}
impl Whose {
    pub fn all() -> impl Iterator<Item = Whose> {
        [Layer::Wind, Layer::Leaves, Layer::Water].into_iter().map(Whose::Of).chain([Whose::Hides, Whose::Night]).chain(LAYERS.into_iter().filter(|l| !matches!(l, Layer::Wind | Layer::Leaves | Layer::Water)).map(Whose::Of))
    }
    /// As its dropdown has it.
    pub fn name(self) -> String {
        match self {
            Whose::Of(l) => format!("{l:?}"),
            Whose::Hides => "What hides a sound".into(),
            Whose::Night => "The night's callers".into(),
        }
    }
    /// In a sentence: "A of the leaves".
    pub fn said(self) -> String {
        if self == Whose::Hides { "what hides".into() } else { format!("the {}", self.folder()) }
    }
    /// Its files' folder; an order's word for it.
    pub fn folder(self) -> String {
        match self {
            Whose::Of(l) => format!("{l:?}").to_lowercase(),
            Whose::Hides => "hides".into(),
            Whose::Night => "night".into(),
        }
    }
    /// What of a place is measured to bring its two ways to one loudness; none: what hides, which is judged by how much it takes.
    pub fn layers(self) -> Option<Layers> {
        match self {
            Whose::Of(l) => Some(Layers::alone(l)),
            Whose::Hides => None,
            Whose::Night => {
                let mut all = Layers::alone(Layer::Birds);
                [Layer::Insects, Layer::Frogs].into_iter().for_each(|l| all.set(l, true));
                Some(all)
            }
        }
    }
}
/// The hardest wind asked for, m/s; the coldest and the warmest, °C.
pub const GUST: f64 = 30.0;
pub const WARM: [f64; 2] = [-40.0, 50.0];
/// How long the held spectrum may be held over, s.
pub const HELD: [f64; 2] = [1.0, 20.0];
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
    pub lake: bool,
    /// Another cover past an edge to the west (`places::EDGE`).
    pub beyond: Option<usize>,
    /// Where the ear stands on it, m east and north of its middle; whether it walks to and fro across the edge (`places::WALK`).
    pub stands: [f32; 2],
    pub walks: bool,
    /// What stands before the ear, water running behind it (of `stands::BETWEEN`); who sings from a place of its own (of `stands::SINGERS`).
    pub between: Option<usize>,
    pub sings: Option<usize>,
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
    /// Whose propositions are heard, by the layer they are of; which, by its file's letter (none: today's alone).
    pub family: Whose,
    pub proposed: Option<char>,
    /// The other way is let out: the proposition, and the figures tried; the two brought to one loudness.
    pub other: bool,
    pub matched: bool,
    /// Its measures drawn under the map; over how long its spectrum is held, s.
    pub measured: bool,
    pub held: f64,
    /// Which way the ear looks, degrees from north by east; how far what is drawn reaches, m.
    pub turned: f64,
    pub reach: f64,
    /// Through headphones, by one of `HEADS`; past them, the speakers.
    pub out: usize,
    /// Of `RANGES`; the volume, 0 to 1; heard at all.
    pub range: usize,
    pub whole: f32,
    /// The player's volumes, as their settings have them: the gate, what is round one, the jumper, steps, the screens.
    pub kinds: [f32; 5],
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
            lake: false,
            beyond: None,
            stands: [0.0; 2],
            walks: false,
            between: None,
            sings: None,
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
            family: Whose::Of(Layer::Leaves),
            proposed: None,
            other: false,
            matched: true,
            measured: true,
            held: 6.0,
            turned: 0.0,
            reach: 150.0,
            out: HEAD,
            range: 1,
            whole: ui::settings::Sound::default().whole,
            kinds: ui::settings::Sound::default().kinds,
            on: true,
        };
        l.placed(4);
        l
    }
}
impl Look {
    /// How far one is over the edge to the other cover, 0 to 1, little by little over 30 m; none, 0.
    pub fn crossed(&self) -> f32 {
        self.beyond.map_or(0.0, |_| 1.0 - base::sums::smooth(-15.0, 15.0, f64::from(self.stands[0] - EDGE)) as f32)
    }
    /// On another cover, as the game hears it: by that cover, a shore if it lies by the sea, its warmth; nothing put there.
    pub fn placed(&mut self, cover: usize) {
        let c = COVERS[cover];
        (self.stands, self.between, self.sings) = ([0.0; 2], None, None);
        (self.cover, self.biome, self.celsius) = (Some(cover), None, warmth(c));
        self.wet([coast(c), false, false, false]);
    }
    /// Its waters: a shore, a brook, a pond, a lake.
    pub fn waters(&self) -> [bool; 4] {
        [self.shore, self.brook, self.pond, self.lake]
    }
    pub fn wet(&mut self, waters: [bool; 4]) {
        [self.shore, self.brook, self.pond, self.lake] = waters;
    }
    /// This place, listened to as `l` is: by its ears, as loud, beside the same proposition.
    pub fn listened(self, l: &Look) -> Look {
        let Look { family, proposed, other, matched, measured, held, out, range, whole, kinds, on, .. } = *l;
        Look { family, proposed, other, matched, measured, held, out, range, whole, kinds, on, ..self }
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
