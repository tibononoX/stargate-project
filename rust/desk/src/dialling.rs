//! The gate's machine, held: the worlds one can dial from here, today's address book (the canon worlds of the series and Earth, `rules::canon`, with
//! the world one is on), their gates' states stepped by the rules (`rules::gate`) as the clock goes and as keys are pressed. No server yet: the book
//! is this program's own, as a new database of today's has it.
use std::collections::BTreeMap;

use rules::address::{DialMode, PlanetInfo, seeded_address};
use rules::canon::{CANON, canon_of};
use rules::collapsed::collapsed;
use rules::gate::{GateEvent, GateState, GateWorld, Outcome, StepContext, gate_of, next_wake_at, resting_gate, step};
use rules::glyphs::{GlyphId, glyph_by_letter};
use rules::timings::TIMINGS;
use world::tried::{self, For};

/// The planet one is on, among the book's: the first.
pub const HERE: u32 = 1;

/// A world of the book: its name, its seed, its gate's address and point of origin; whether its gate is gone and why; what the game says of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    pub name: String,
    pub seed: u32,
    pub address: String,
    pub poo: GlyphId,
    pub gone: Option<&'static str>,
    pub about: Option<&'static str>,
    /// Listed to be tested on, and for what (`world::tried`): in the book for who works on the game alone.
    pub tried: Option<For>,
}
impl World {
    /// The world of a seed: the canon one, or one of its own (today's `worldOf`: "World <seed>", its seed's address and its own point of origin).
    pub fn of(seed: u32) -> World {
        match canon_of(seed) {
            Some(c) => World::from(c),
            None => {
                let (address, poo) = seeded_address(seed, |_| false).unwrap_or_default();
                World { name: format!("World {seed}"), seed, address, poo, gone: None, about: None, tried: None }
            }
        }
    }
    /// A gate to test on: its world's, by the name of what it stands on.
    fn tried((what, seed): (For, u32)) -> World {
        World { name: what.name(), tried: Some(what), ..World::of(seed) }
    }
}
impl From<&rules::canon::Canon> for World {
    fn from(c: &rules::canon::Canon) -> World {
        World { name: c.name.into(), seed: c.seed, address: c.address.into(), poo: c.poo, gone: c.gone, about: c.about, tried: None }
    }
}

#[derive(Clone)]
pub struct Dialling {
    world: GateWorld,
    /// Those whose gate is there: a gone one's is not, so dialling it fails.
    planets: BTreeMap<u32, PlanetInfo>,
    /// The book's worlds, by their planet's number less one.
    worlds: Vec<World>,
    /// What was last heard of: what its rules cued, to be played and shown (till sound and the screens are there, said).
    pub outcome: Option<Outcome>,
    /// What its rules cued last, to be heard (`heard.rs`): the latest `CUES`, some still to come.
    pub cues: Vec<rules::gate::Cue>,
    /// How many it cued in all.
    pub cued: u64,
}
/// The world this player began on, once it is theirs (`away.rs`): any gate's book has it.
static OWN: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
pub fn began_on(seed: u32) {
    let _ = OWN.set(seed);
}
/// So many cues kept.
const CUES: usize = 64;
impl Dialling {
    /// The book of the world of `here`: it first, then the canon worlds, Earth first (today's `canonGates`), then the gates to test on, whether the book lists them or not (`booked.rs`). Every gate dials with its DHD and none
    /// has an iris, in 3D (docs/webgl-features/03-dialling.md).
    pub fn new(here: u32) -> Dialling {
        Dialling::with(here, OWN.get().copied())
    }
    /// The same, for a player whose first world is `own`: theirs is no other list's, and the game closed on another world, no gate led home any more (ticket 255).
    fn with(here: u32, own: Option<u32>) -> Dialling {
        let own = own.filter(|o| *o != here && canon_of(*o).is_none());
        let (canon, tried) = (CANON.iter().filter(|c| c.seed != here).map(World::from), tried::gates().filter(|t| t.1 != here && Some(t.1) != own).map(World::tried));
        let worlds: Vec<World> = std::iter::once(World::of(here)).chain(canon).chain(own.map(World::of)).chain(tried).collect();
        let planets = (1..)
            .zip(&worlds)
            .filter(|(id, w)| *id == HERE || w.gone.is_none())
            .map(|(id, w)| {
                (id, PlanetInfo { id, address: w.address.clone(), poo: w.poo, dial_mode: DialMode::Dhd, has_iris: false, hidden: false, leads_nowhere: collapsed(w.seed) })
            })
            .collect();
        Dialling { world: GateWorld::default(), planets, worlds, outcome: None, cues: Vec::with_capacity(CUES * 2), cued: 0 }
    }
    /// How many worlds the book has.
    pub fn count(&self) -> u32 {
        self.worlds.len() as u32
    }
    /// A world of the book, by its planet's number.
    pub fn world(&self, planet: u32) -> Option<&World> {
        self.worlds.get(planet.checked_sub(1)? as usize)
    }
    /// A planet's seed, and the planet of a seed.
    pub fn seed_of(&self, planet: u32) -> Option<u32> {
        self.world(planet).map(|w| w.seed)
    }
    pub fn planet(&self, id: u32) -> Option<&PlanetInfo> {
        self.planets.get(&id)
    }
    /// Whether that planet's gate leads nowhere (`PlanetInfo`).
    pub fn nowhere(&self, id: u32) -> bool {
        self.planet(id).is_some_and(|p| p.leads_nowhere)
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
        self.cued += result.cues.len() as u64;
        self.cues.extend(result.cues);
        if self.cues.len() > CUES {
            self.cues.drain(..self.cues.len() - CUES);
        }
        self.outcome = Some(result.outcome);
        result.outcome
    }
    /// Those cued since it had cued so many in all.
    pub fn cued_since(&self, taken: u64) -> &[rules::gate::Cue] {
        let new = usize::try_from(self.cued.saturating_sub(taken)).unwrap_or(usize::MAX).min(self.cues.len());
        &self.cues[self.cues.len() - new..]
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
        let mut d = Dialling::new(3000);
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

    /// From any other world a gate leads back to the one the player began on, listed once.
    #[test]
    fn one_s_own_first_world_is_in_every_book() {
        for here in [CANON[1].seed, 12] {
            let d = Dialling::with(here, Some(4321));
            let own: Vec<u32> = (1..=d.count()).filter(|id| d.seed_of(*id) == Some(4321)).collect();
            assert_eq!(own.len(), 1);
            let w = d.world(own[0]).expect("listed");
            assert!(w.name == "World 4321" && w.tried.is_none() && d.planet(own[0]).is_some());
            assert_eq!(d.count(), Dialling::with(here, None).count() + 1);
        }
        let as_many = |here, own| Dialling::with(here, own).count();
        assert_eq!(as_many(4321, Some(4321)), as_many(4321, None), "at home it is the first of them already");
        assert_eq!(as_many(4321, Some(CANON[1].seed)), as_many(4321, None), "the show's are there");
    }

    #[test]
    fn the_book_is_today_s_canon_worlds_with_the_one_one_is_on() {
        let d = Dialling::new(3000);
        assert_eq!(d.world(HERE).map(|w| (w.name.as_str(), w.poo)), Some(("World 3000", rules::glyphs::OWN_ORIGIN)));
        let tried = tried::gates().count();
        assert_eq!(d.count() as usize, CANON.len() + 1 + tried);
        assert_eq!(d.world(2).map(|w| w.name.as_str()), Some("Earth"));
        // (On a canon world, it is that one, not twice.)
        let abydos = CANON.iter().find(|c| c.name == "Abydos").expect("Abydos");
        let there = Dialling::new(abydos.seed);
        assert_eq!((there.world(HERE).map(|w| w.address.as_str()), there.count() as usize), (Some("aGOfLd"), CANON.len() + tried));
        // (A gone gate is not there to answer.)
        let gone = (1..=d.count()).find(|id| d.world(*id).is_some_and(|w| w.gone.is_some())).expect("a gone one");
        assert!(d.planet(gone).is_none() && d.planet(2).is_some());
    }
}
