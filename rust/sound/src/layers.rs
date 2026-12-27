//! What is heard, sorted in layers, each of which a tool may silence or leave alone (the Ascended Editor's audio tuner; the game never does), and all that
//! plays now, told as it reaches the ear: what the tuner draws.
use base::glam::Vec3;

use crate::blown::Through;
use crate::calls::{ChorusKind, SongKind};
use crate::life::Class;
use crate::mixer::STREAMS;
use crate::table::{Family, Row};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Wind,
    Leaves,
    Water,
    Birds,
    Insects,
    Frogs,
    Beasts,
    /// What lives as nothing on the Earth does.
    Strange,
    Steps,
    Gate,
    Jumper,
    Screens,
    Weather,
}
impl Layer {
    pub const ALL: [Layer; 13] = [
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
        Layer::Weather,
    ];
    /// A row's own. (Life's by what calls: `sung`.)
    pub fn of(row: &Row) -> Layer {
        match row.family {
            Family::Gate => Layer::Gate,
            Family::Jumper => Layer::Jumper,
            Family::Steps => Layer::Steps,
            Family::Screens => Layer::Screens,
            Family::Wind if row.name == "leaves" || row.name == "a tree" => Layer::Leaves,
            Family::Wind => Layer::Wind,
            Family::Water => Layer::Water,
            Family::Life => Layer::Strange,
            Family::Weather => Layer::Weather,
        }
    }
    pub fn sung(class: Class) -> Layer {
        match class {
            Class::Bird => Layer::Birds,
            Class::Insect => Layer::Insects,
            Class::Frog => Layer::Frogs,
            Class::Beast => Layer::Beasts,
            Class::Alien | Class::Still => Layer::Strange,
        }
    }
}
/// Which of them are heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layers(u16);
impl Layers {
    pub const ALL: Layers = Layers(u16::MAX);
    pub fn alone(l: Layer) -> Layers {
        Layers(1 << l as u16)
    }
    pub fn set(&mut self, l: Layer, on: bool) {
        let bit = 1 << l as u16;
        self.0 = if on { self.0 | bit } else { self.0 & !bit };
    }
    pub fn has(self, l: Layer) -> bool {
        self.0 & (1 << l as u16) != 0
    }
    /// What a sound of it is multiplied by.
    pub fn gain(self, l: Layer) -> f32 {
        if self.has(l) { 1.0 } else { 0.0 }
    }
}
/// What of the living things calls, what the wind blows through (none: neither).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    None,
    Song(SongKind),
    Chorus(ChorusKind),
    Bees,
    Flies,
    Flock,
    Bladders,
    Pipes,
    Blown(Through),
}
/// Where a sound is, from the ear, m (x east, y up, z north).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// At the ear: one's own.
    Here,
    At(Vec3),
    /// All round: its sides, each its way and its share; how spread they are (0 to 1); how far its mean is, m.
    Round([(Vec3, f32); STREAMS], f32, f32),
}
/// A sound that plays now, as it reaches the ear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Told {
    /// The same from beat to beat while it plays, no other's.
    pub id: u32,
    pub layer: Layer,
    pub row: &'static Row,
    pub voice: Voice,
    pub place: Place,
    /// dB SPL at the ear; and were nothing between them.
    pub spl: f32,
    pub open: f32,
    /// It has a voice of the mixer's (the loudest do), and its layer is heard.
    pub played: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layer_alone_silences_the_others() {
        for l in Layer::ALL {
            let mut set = Layers::alone(l);
            assert!(Layer::ALL.iter().all(|o| set.has(*o) == (*o == l)));
            set.set(l, false);
            assert!(!Layer::ALL.iter().any(|o| set.has(*o)));
            assert_eq!((Layers::ALL.gain(l), set.gain(l)), (1.0, 0.0));
        }
    }
}
