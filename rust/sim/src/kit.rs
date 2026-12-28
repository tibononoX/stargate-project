//! What he carries: the table of things, and what of them is on. To carry another: its line in `THINGS`, and what is done with it where it is read (the flashlight's
//! light: `torch.rs` here and in the program). Its use key turns it on or off (`beat`'s bit).
use crate::beat::TORCH;
use crate::torch::ON_BODY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Flashlight,
}
impl Thing {
    fn at(self) -> usize {
        THINGS.iter().position(|t| t.thing == self).unwrap_or(0)
    }
    /// Where it is worn (`Carried::worn`).
    pub fn worn(self) -> [f64; 3] {
        THINGS[self.at()].worn
    }
}
/// A thing: what its key asks of a beat; where it is worn, on the average man standing straight (x to his left, y up, z ahead, m).
pub struct Carried {
    pub thing: Thing,
    pub asks: u8,
    pub worn: [f64; 3],
}
pub const THINGS: [Carried; 1] = [Carried { thing: Thing::Flashlight, asks: TORCH, worn: ON_BODY }];

/// His own: which of them are on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Kit {
    on: [bool; THINGS.len()],
}
impl Kit {
    pub fn on(&self, thing: Thing) -> bool {
        self.on[thing.at()]
    }
    pub fn put(&mut self, thing: Thing, on: bool) {
        self.on[thing.at()] = on;
    }
    /// What a beat asks of them: each whose key was pressed on, or off.
    pub fn asked(&mut self, does: u8) {
        for (on, t) in self.on.iter_mut().zip(&THINGS) {
            *on ^= does & t.asks != 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_turns_its_own_thing_on_and_off() {
        let mut kit = Kit::default();
        kit.asked(0);
        assert!(!kit.on(Thing::Flashlight));
        kit.asked(TORCH);
        assert!(kit.on(Thing::Flashlight));
        kit.asked(!TORCH);
        assert!(kit.on(Thing::Flashlight));
        kit.asked(TORCH);
        assert!(!kit.on(Thing::Flashlight));
    }
}
