//! The signs of the address one goes to, lit on the gate's ring (docs/rust-plan/31-the-maps, MP3): which, how bright each, each on its way there. By the gate alone: from
//! afar they are out. Their colour is the DHD's next key's, never a chevron's (draw/shaders/gate.wgsl `called_`).
use crate::gate::layout::SYMBOLS;
use base::sums::smooth;

/// An address's symbols, its point of origin the last.
pub const LONG: usize = 7;
/// How bright a sign glows: dialled already, to come, the next to dial.
pub const DONE: f64 = 0.12;
pub const TO_COME: f64 = 0.65;
pub const NEXT: f64 = 1.0;
/// Lit wholly as near as the first, m, out past the second.
pub const NEAR: [f64; 2] = [120.0, 150.0];
/// How long a sign takes from dark to its brightest, and back, ms.
const PACE: f64 = 450.0;

/// The address one goes to by a gate, symbol by symbol, and how many of them are dialled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Called {
    pub letters: [char; LONG],
    pub done: usize,
}
impl Called {
    /// How bright its symbol of this place glows.
    pub fn bright(&self, nth: usize) -> f64 {
        match nth.cmp(&self.done) {
            std::cmp::Ordering::Less => DONE,
            std::cmp::Ordering::Equal => NEXT,
            std::cmp::Ordering::Greater => TO_COME,
        }
    }
}

/// The ring's signs' lights, by slot, 0 to 1 each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Signs {
    levels: [f64; SYMBOLS],
    at: Option<f64>,
}
impl Default for Signs {
    fn default() -> Signs {
        Signs { levels: [0.0; SYMBOLS], at: None }
    }
}
impl Signs {
    /// Brings them on to `now` (ms), the first time there at once: `ring` the letter of each slot; seen from so `far`, m.
    pub fn step(&mut self, ring: &[char], called: Option<&Called>, far: f64, now: f64) -> [f64; SYMBOLS] {
        let most = self.at.map_or(1.0, |at| (now - at).max(0.0) / PACE);
        self.at = Some(now);
        for (v, letter) in self.levels.iter_mut().zip(ring) {
            let to = called.and_then(|c| c.letters.iter().position(|l| l == letter).map(|k| c.bright(k))).unwrap_or(0.0);
            *v += (to - *v).clamp(-most, most);
        }
        let near = 1.0 - smooth(NEAR[0], NEAR[1], far);
        self.levels.map(|v| v * near)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Those of the address glow and no other, the next brightest, those dialled hardly; out from afar, and with no address.
    #[test]
    fn the_address_glows_by_the_gate_its_next_symbol_brightest() {
        let ring: Vec<char> = (0..SYMBOLS as u8).map(|k| (b'A' + k) as char).collect();
        let c = Called { letters: ['C', 'A', 'F', 'K', 'M', 'P', 'Z'], done: 2 };
        let mut signs = Signs::default();
        let lit = signs.step(&ring, Some(&c), 20.0, 0.0);
        let of = |lit: &[f64; SYMBOLS], l: char| lit[ring.iter().position(|r| *r == l).expect("on the ring")];
        assert_eq!(lit.iter().filter(|v| **v > 0.0).count(), LONG);
        assert_eq!("CAFKMPZ".chars().map(|l| of(&lit, l)).collect::<Vec<_>>(), [DONE, DONE, NEXT, TO_COME, TO_COME, TO_COME, TO_COME]);
        assert!(signs.step(&ring, Some(&c), NEAR[1], 10.0).iter().all(|v| *v == 0.0), "from afar");
        let next = signs.step(&ring, Some(&Called { done: 3, ..c }), 20.0, 110.0);
        assert!(of(&next, 'F') < NEXT && of(&next, 'F') > DONE && of(&next, 'K') > TO_COME, "on their way");
        assert!(signs.step(&ring, None, 20.0, 5000.0).iter().all(|v| *v == 0.0), "no address");
    }
}
