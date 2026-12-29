//! The ships' numbers in hand (docs/ascended-editor-plan/12-the-spaceship-editor.md, SE2): moved by a bar, flown by at once in the World's view, saved for the game (`rust/saved/ships/<ship>.json`).
//! The game's own figures (`sim::craft::numbers`) and its own rules: nothing here flies by a rule of its own.
use std::path::Path;
use std::task::Poll;

use desk::flown::Flown;
use sim::craft::numbers::{Figure, Numbers};
use sim::craft::{ALL, Craft};

const MANY: usize = ALL.len();

/// One being put in a ship in the World's view: which, seen from outside, so many frames after it was asked.
#[derive(Clone, Copy)]
struct Boards {
    of: Craft,
    outside: bool,
    frames: u32,
}
pub struct Tried {
    /// The ships' as saved, and those in hand; what of those saved could not be laid, in words.
    pub saved: [&'static Numbers; MANY],
    pub own: [Numbers; MANY],
    pub refused: Vec<String>,
    read: bool,
    /// A bar is held: a ship flies by what it gives once it is let go of.
    pub held: bool,
    /// What the ships of the World's view fly by: those in hand, once they hold together.
    flown: [&'static Numbers; MANY],
    boards: Option<Boards>,
    /// What went wrong as one was put in it.
    pub went: Option<String>,
}
impl Default for Tried {
    fn default() -> Tried {
        let code = ALL.map(Craft::numbers);
        Tried { saved: code, own: code.map(|n| *n), refused: Vec::new(), read: false, held: false, flown: code, boards: None, went: None }
    }
}
impl Tried {
    /// The files read, the first time they are asked for.
    pub fn begins(&mut self, root: &Path) {
        if !self.read {
            (self.saved, self.refused) = desk::saved::ships_on_disk(root);
            (self.own, self.flown, self.read) = (self.saved.map(|n| *n), self.saved, true);
        }
    }
    pub fn of(&self, of: Craft) -> &Numbers {
        &self.own[of.number()]
    }
    pub fn saved_of(&self, of: Craft) -> &'static Numbers {
        self.saved[of.number()]
    }
    pub fn set(&mut self, of: Craft, figure: &Figure, to: f64) {
        figure.set(&mut self.own[of.number()], to);
    }
    /// All of a ship's as these have them.
    pub fn set_all(&mut self, of: Craft, to: &Numbers) {
        self.own[of.number()] = *to;
    }
    /// A ship's in hand written for the game to be built with, if it holds together by them: only what differs from its own file's; nothing does: what was saved taken away.
    pub fn save(&mut self, root: &Path, of: Craft) -> Result<(), String> {
        if let [what, ..] = self.of(of).wrong()[..] {
            return Err(what.into());
        }
        crate::saved::write_numbers(root, of, self.of(of))?;
        (self.saved, self.refused) = desk::saved::ships_on_disk(root);
        Ok(())
    }
    /// One put in its pilot's seat in the World's view, its power up; seen from outside, if asked.
    pub fn boards(&mut self, of: Craft, outside: bool) {
        (self.boards, self.went) = (Some(Boards { of, outside, frames: 0 }), None);
    }
    pub fn boarding(&self) -> bool {
        self.boards.is_some()
    }
    /// A frame of the editor's: the world's ships go by those in hand.
    pub fn frame(&mut self, world: &mut Flown) {
        if self.read {
            for of in ALL {
                let k = of.number();
                if !self.held && self.own[k] != *self.flown[k] && self.own[k].wrong().is_empty() {
                    // (Kept for as long as the editor runs, a few hundred bytes for each bar let go of: a ship out there carries them.)
                    self.flown[k] = if self.own[k] == *self.saved[k] { self.saved[k] } else { Box::leak(Box::new(self.own[k])) };
                }
                if *world.goes_by(of) != *self.flown[k] {
                    world.go_by(of, self.flown[k]);
                }
            }
        }
        let Some(b) = &mut self.boards else { return };
        let went = desk::driven::sat_at_once(world, (b.of, b.outside), b.frames);
        b.frames += 1;
        if let Poll::Ready(went) = went {
            (self.boards, self.went) = (None, went.err());
        }
    }
}
