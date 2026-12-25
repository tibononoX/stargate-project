//! What the gates' machine cued, each heard once, at its time. Known by its number, not by its time alone: what is done on the way through a frame (a gate shutting
//! behind one, the wrong way in) is told by the clock of the frame before, up to which all was heard already, and was never heard (the owner, 2026-12-25).
use rules::gate::Cue;

use crate::dialling::Dialling;

#[derive(Default)]
pub(super) struct Cued {
    /// How many the machine had given when last asked; none: not asked since one came to this world.
    taken: Option<u64>,
    /// Those whose time is still to come.
    owed: Vec<Cue>,
}
impl Cued {
    /// Those of the planet `here` whose time has come by `now` (ms). First asked, what was cued by then is over: only what is still to come is kept.
    pub(super) fn due(&mut self, m: &Dialling, here: u32, now: f64) -> Vec<Cue> {
        match self.taken.filter(|t| *t <= m.cued) {
            Some(taken) => self.owed.extend_from_slice(m.cued_since(taken)),
            None => self.owed = m.cues.iter().filter(|c| c.at > now).copied().collect(),
        }
        self.taken = Some(m.cued);
        let (due, owed) = std::mem::take(&mut self.owed).into_iter().partition::<Vec<Cue>, _>(|c| c.at <= now);
        self.owed = owed;
        due.into_iter().filter(|c| c.planet_id == here).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialled::{Dialled, EVERY, SHUTS_BEHIND};
    use crate::dialling::HERE;
    use rules::gate::{CueName, GatePhase};

    /// Through the gate to a world, frame by frame as the game has them (what one does there told by the frame before's clock, then the gate, then what is heard): it is heard
    /// shutting behind one, once; at once on P3W-451, and once more when it is dialled from there and opens to nowhere.
    #[test]
    fn a_gate_is_heard_shutting_behind_whoever_came_and_again_when_it_led_nowhere() {
        for (name, nowhere) in [("P3W-451", true), ("Chulak", false)] {
            let mut d = Dialled::new(3000, None);
            let there = (1..=d.machine.count()).find(|id| d.machine.world(*id).is_some_and(|w| w.name == name)).expect("in the book");
            let keys = forms::dhd::layout::dhd_keys(&forms::dhd::layout::dhd_glyphs(d.machine.planet(there).expect("its gate").poo, None));
            let mut look = forms::dhd::look::look_of(&keys, None, "");
            let mut now = d.machine.dial(HERE, there, 1.0e9, EVERY).expect("it can be dialled");
            while d.leads().is_none_or(|l| !l.ready) {
                now += 16.0;
                d.beat(&keys, now, &mut look);
                assert!(now < 1.1e9, "one may go there");
            }
            let mut d = d.there(there);
            let mut cued = Cued::default();
            let mut heard = Vec::new();
            let mut frames = |d: &mut Dialled, now: &mut f64, for_ms: f64| {
                let to = *now + for_ms;
                while *now < to {
                    d.shuts_behind(false, *now);
                    *now += 16.0;
                    d.beat(&keys, *now, &mut look);
                    heard.extend(cued.due(&d.machine, there, *now).into_iter().map(|c| c.name));
                }
                assert!(d.machine.gate(there).is_none_or(|g| g.phase == GatePhase::Idle), "{name}: shut, and at rest");
                std::mem::take(&mut heard)
            };
            let shut = |h: &[CueName]| h.iter().filter(|c| **c == CueName::GateClose).count();
            let came = frames(&mut d, &mut now, SHUTS_BEHIND + 20_000.0);
            assert_eq!(shut(&came), 1, "{name}: heard shutting behind one: {came:?}");
            if nowhere {
                now = d.machine.dial(there, HERE, now, EVERY).expect("its address is known");
                let dialled = frames(&mut d, &mut now, 40_000.0);
                let (open, close) = (dialled.iter().position(|c| *c == CueName::GateOpen), dialled.iter().position(|c| *c == CueName::GateClose));
                assert!(shut(&dialled) == 1 && open.is_some() && open < close, "it opens, then shuts: {dialled:?}");
            }
        }
    }

    /// A gate that did much before one came to it: none of it heard then, but what is still to come.
    #[test]
    fn what_was_done_before_one_came_is_over() {
        let mut m = Dialling::new(3000);
        let now = m.dial(HERE, 2, 1.0e9, EVERY).expect("it can be dialled");
        let mut cued = Cued::default();
        assert!(cued.due(&m, HERE, now).is_empty(), "its keys are over");
        m.tick(now + 60.0e3);
        let late = cued.due(&m, HERE, now + 60.0e3);
        assert!(late.iter().any(|c| c.name == CueName::GateOpen) && late.iter().all(|c| c.at > now), "{late:?}");
        assert!(cued.due(&m, HERE, now + 61.0e3).is_empty(), "each once");
    }
}
