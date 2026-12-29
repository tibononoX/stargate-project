//! What the Spaceship editor (`tools::ships`) shows of a ship (docs/ascended-editor-plan/12-the-spaceship-editor.md; the owner, 2026-12-27 and 28): its sheet, how
//! it goes flown on paper, what is drawn over it. All of it asked of the ship's own file (`sim::craft::Spec`), so that a ship added is here by itself.
use sim::craft::Craft;
use sim::ship::STANDS;

use crate::models::{Model, Seen};

pub mod bars;
pub mod flown;
pub mod heard;
pub mod over;
pub mod sheet;
pub mod tried;

/// Its pages; in the order they are listed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Specs,
    Sound,
    Flight,
    Seats,
    Outside,
}
impl Page {
    pub const ALL: [Page; 5] = [Page::Specs, Page::Sound, Page::Flight, Page::Seats, Page::Outside];
    pub fn name(self) -> &'static str {
        match self {
            Page::Specs => "Specs",
            Page::Sound => "Sound",
            Page::Flight => "Flight",
            Page::Seats => "Seats and eye",
            Page::Outside => "From outside",
        }
    }
    /// Its figures are moved there: beside the World's view too, where the ship is flown by them.
    pub fn moves(self) -> bool {
        matches!(self, Page::Flight | Page::Outside)
    }
    /// Which of its views a ship is first seen from there: from its side, where something is drawn over it.
    pub fn view(self, of: Craft) -> usize {
        let name = if matches!(self, Page::Specs | Page::Seats) { "Its side" } else { "Aslant" };
        Model::of(of).views().iter().position(|v| v.name == name).unwrap_or(0)
    }
}
/// A ship's name as a title has it: "The Tel'tak".
pub fn title(of: Craft) -> String {
    let name = of.spec().name;
    name[..1].to_uppercase() + &name[1..]
}
/// Its pilot's eye in the frame its model is made in, m.
pub fn eye_of(of: Craft) -> [f64; 3] {
    let [x, y, z] = of.numbers().eyes;
    [x, y - STANDS, z]
}
/// It seen from there, ahead, as high as the game's own view is.
pub fn from_its_eye(of: Craft) -> Seen {
    let ([x, y, z], aft) = (eye_of(of), 0.4);
    Seen { name: "From its pilot's eye", round: 180.0, lift: 0.0, far: aft, at: [x, y, z + aft], high: Some(53.0), ..Model::of(of).views()[0] }
}
