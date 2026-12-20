//! The gate here as its machine has it, each frame: the machine's clock taken on, what the gate shows of its state (its ring's turn, its
//! chevrons, its wormhole) and what its DHD shows, handed to what draws them.
use forms::dhd::layout::DhdKey;
use forms::dhd::look::{Look, look_of};
use rules::address::DialMode;
use rules::timings::TIMINGS;
use sim::gating::{Gating, Moves};

use crate::dialling::{BOOK, Dialling, HERE};
use crate::gated::Doing;

/// A key every so long, ms, where a whole address is dialled at once (`--dialled`).
pub const EVERY: f64 = 1500.0;

pub struct Dialled {
    pub machine: Dialling,
    gating: Gating,
    /// A whole address to dial at the first frame: so long ago, ms, its first key was pressed.
    ago: Option<f64>,
    /// What the gate showed at the last frame: its wormhole among it.
    pub moves: Option<Moves>,
}
impl Dialled {
    /// The machine of the world of this seed, with the book's other worlds. `ago`: the first of them dialled so long ago, ms.
    pub fn new(seed: u32, ago: Option<f64>) -> Dialled {
        Dialled { machine: Dialling::new(seed, &BOOK), gating: Gating::default(), ago, moves: None }
    }
    /// A frame at `now`, the clock's ms: what the gate does, and what its DHD of these keys shows.
    pub fn beat(&mut self, keys: &[DhdKey], now: f64) -> (Doing, Look) {
        if let Some(ago) = self.ago.take() {
            self.machine.dial(HERE, HERE + 1, now - ago, EVERY);
        }
        self.machine.tick(now);
        let gate = self.machine.gate(HERE);
        let moves = self.gating.step(gate.as_ref(), DialMode::Dhd, &TIMINGS, now, now);
        let pose = self.gating.pose(now);
        let doing = Doing { ring: pose.ring, lock_top: pose.lock_top, lock_bottom: pose.lock_bottom, lit: moves.lit as i32, lock_lit: moves.lock_lit };
        self.moves = Some(moves);
        (doing, look_of(keys, gate.as_ref(), ""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gate_dialled_long_ago_shows_its_chevrons_and_its_wormhole() {
        let mut d = Dialled::new(3000, Some(30_000.0));
        let keys = forms::dhd::layout::dhd_keys(&forms::dhd::layout::dhd_glyphs(d.machine.planet(HERE).expect("here is in its book").poo, None));
        let (mut doing, mut look) = d.beat(&keys, 1.0e9);
        for k in 1..200 {
            (doing, look) = d.beat(&keys, 1.0e9 + f64::from(k) * 16.0);
        }
        assert!(doing.lit >= 6, "its chevrons are lit: {doing:?}");
        assert!(d.moves.is_some_and(|m| m.wormhole.is_some()), "its wormhole is open");
        assert_eq!(look.dome, forms::dhd::look::DomeLight::Lit, "its dome is lit");
    }
}
