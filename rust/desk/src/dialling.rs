//! The gate's machine, held: the worlds one can dial from here (each of a seed, with its seed's own address), their gates' states stepped by the
//! rules (`rules::gate`) as the clock goes and as keys are pressed. No server yet: the book is this program's own.
use std::collections::BTreeMap;

use rules::address::{DialMode, PlanetInfo, seeded_address};
use rules::gate::{GateEvent, GateState, GateWorld, Outcome, StepContext, gate_of, next_wake_at, resting_gate, step};
use rules::glyphs::{GlyphId, glyph_by_letter};
use rules::timings::TIMINGS;

/// The worlds dialled to when none is told (`--book`), of other climates than most. (More than are kept: see `new`.)
pub const BOOK: [u32; 6] = [107, 41, 66, 12, 77, 5];
/// So many of them at the most, with the one one is on.
pub const MOST: usize = 4;
/// The planet one is on, among the book's: the first.
pub const HERE: u32 = 1;

pub struct Dialling {
    world: GateWorld,
    planets: BTreeMap<u32, PlanetInfo>,
    /// Each planet's seed, by its number less one.
    seeds: Vec<u32>,
    /// What was last heard of: what its rules cued, to be played and shown (till sound and the screens are there, said).
    pub outcome: Option<Outcome>,
    /// What its rules cued last, to be heard (`heard.rs`): the latest `CUES`, some still to come.
    pub cues: Vec<rules::gate::Cue>,
}
/// So many cues kept.
const CUES: usize = 64;
impl Dialling {
    /// The book: the world of `here`, then those of `others`, `MOST` in all; a seed met twice, or without an address, is left out, and so is one
    /// that cannot be dialled from each of those kept and back: a point of origin is a symbol like the others in a seed's own address, and none
    /// is pressed twice.
    pub fn new(here: u32, others: &[u32]) -> Dialling {
        let mut planets = BTreeMap::new();
        let mut seeds = Vec::new();
        for seed in [here].into_iter().chain(others.iter().copied()) {
            let taken = |a: &str| planets.values().any(|p: &PlanetInfo| p.address == a);
            let Some((address, poo)) = seeded_address(seed, taken).filter(|_| !seeds.contains(&seed) && seeds.len() < MOST) else { continue };
            let letter = |id: GlyphId| rules::glyphs::glyph_by_id(id).map(|g| g.letter);
            if planets.values().any(|p: &PlanetInfo| letter(p.poo).is_some_and(|l| address.contains(l)) || letter(poo).is_some_and(|l| p.address.contains(l))) {
                continue;
            }
            seeds.push(seed);
            let id = seeds.len() as u32;
            planets.insert(id, PlanetInfo { id, address, poo, dial_mode: DialMode::Dhd, has_iris: false, hidden: false });
        }
        Dialling { world: GateWorld::default(), planets, seeds, outcome: None, cues: Vec::with_capacity(CUES * 2) }
    }
    /// A planet's seed, and the planet of a seed.
    pub fn seed_of(&self, planet: u32) -> Option<u32> {
        self.seeds.get(planet.checked_sub(1)? as usize).copied()
    }
    pub fn planet(&self, id: u32) -> Option<&PlanetInfo> {
        self.planets.get(&id)
    }
    /// The gate here, as it is now: at rest where nothing was done to it.
    pub fn gate(&self, planet: u32) -> Option<GateState> {
        gate_of(&self.world, planet, &self.planets).or_else(|| self.planets.get(&planet).map(resting_gate))
    }
    /// Something done, at `now` (ms): what came of it.
    pub fn act(&mut self, event: &GateEvent, now: f64) -> Outcome {
        let ctx = StepContext { now, planets: &self.planets, timings: &TIMINGS, find_hidden: None };
        let result = step(&self.world, event, &ctx);
        self.world = result.world;
        self.cues.extend(result.cues);
        if self.cues.len() > CUES {
            self.cues.drain(..self.cues.len() - CUES);
        }
        self.outcome = Some(result.outcome);
        result.outcome
    }
    /// The clock gone on to `now`: every moment its gates were to wake at by then, in order.
    pub fn tick(&mut self, now: f64) {
        // (No more than a dial has moments: a rule that asked to be woken at once, for ever, would hold the frame.)
        for _ in 0..64 {
            let Some(at) = next_wake_at(&self.world).filter(|at| *at <= now) else { return };
            self.act(&GateEvent::Tick, at);
        }
    }
    /// A key pressed on the DHD of `planet`.
    pub fn press(&mut self, planet: u32, glyph: GlyphId, now: f64) -> Outcome {
        self.act(&GateEvent::PressGlyph { planet_id: planet, glyph }, now)
    }
    /// Its red dome pressed.
    pub fn activate(&mut self, planet: u32, now: f64) -> Outcome {
        self.act(&GateEvent::PressActivate { planet_id: planet, can_close_inbound: false }, now)
    }
    /// The whole of a planet's address dialled from `from`, a key each `every` ms from `now`, its point of origin, then the dome: the clock
    /// taken on between them. Answers when the dome was pressed.
    pub fn dial(&mut self, from: u32, to: u32, now: f64, every: f64) -> Option<f64> {
        let (address, poo) = (self.planets.get(&to)?.address.clone(), self.planets.get(&from)?.poo);
        let keys: Vec<GlyphId> = address.chars().filter_map(|l| glyph_by_letter(l).map(|g| g.id)).chain([poo]).collect();
        let mut at = now;
        for glyph in keys {
            self.tick(at);
            self.press(from, glyph, at);
            at += every;
        }
        self.tick(at);
        self.activate(from, at);
        Some(at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rules::gate::GatePhase;

    #[test]
    fn a_world_of_the_book_dialled_opens() {
        let mut d = Dialling::new(3000, &BOOK);
        assert_eq!(d.seed_of(HERE), Some(3000));
        assert!(d.seed_of(2).is_some());
        assert_eq!(d.gate(HERE).map(|g| g.phase), Some(GatePhase::Idle));
        let pressed = d.dial(HERE, 2, 1000.0, 1500.0).expect("both are in the book");
        let mut seen = Vec::new();
        for k in 0..400 {
            d.tick(pressed + f64::from(k) * 100.0);
            let phase = d.gate(HERE).expect("here").phase;
            if seen.last() != Some(&phase) {
                seen.push(phase);
            }
        }
        assert!(seen.contains(&GatePhase::Opening) && seen.contains(&GatePhase::Open), "{seen:?}");
        // (The other end is dialled to: its gate is another's.)
        assert_eq!(d.gate(2).and_then(|g| g.peer), Some(HERE));
    }
}
