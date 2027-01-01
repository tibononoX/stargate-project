//! A world dialled by hand, a step at a time: which one a name means, and what is to be pressed next for the gate here to lead there, by how its machine
//! is now. Pure: who looks at it and presses it is `goals.rs`. No address book is opened: whoever dials so knows the address, and a symbol looked at
//! through one's own eyes is pressed by the use key.
use forms::dhd::layout::DhdKey;
use rules::address::{dial_sequence, glyph_letters};
use rules::gate::{Direction, GatePhase, GateState};
use sim::dhd_use::Spot;

use crate::dialled::Dialled;
use crate::dialling::Dialling;

/// What is next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Next {
    /// It leads there, its wormhole calm.
    Open,
    /// For what, how long at the most, s.
    Wait(&'static str, f64),
    Press(Spot),
}
/// The gate's own times, s: its locks, its vortex, its shutting; an address locked by another that nobody opens (15, `rules::timings`).
const GATE: f64 = 15.0;
const LETS_GO: f64 = 20.0;
/// So many worlds told where a name is several's.
const TOLD: usize = 8;

/// The planet of the book so named: its name, whole, else its beginning, else a part of it; its address; its world's seed.
pub fn named(m: &Dialling, here: u32, what: &str) -> Result<u32, String> {
    let want = what.trim().to_lowercase();
    let all: Vec<(u32, String)> = (1..=m.count()).filter_map(|id| Some((id, m.world(id)?.name.to_lowercase()))).collect();
    let by = |is: &dyn Fn(&(u32, String)) -> bool| all.iter().filter(|w| is(w)).map(|w| w.0).collect::<Vec<_>>();
    let known =
        |id: u32| m.world(id).is_some_and(|w| w.address == what.trim() || w.seed.to_string() == want || super::named::code(w.about).is_some_and(|c| c.eq_ignore_ascii_case(&want)));
    let found = [by(&|w| w.1 == want || known(w.0)), by(&|w| w.1.starts_with(&want)), by(&|w| w.1.contains(&want))].into_iter().find(|v| !v.is_empty());
    match found.as_deref() {
        _ if want.is_empty() => Err("which world?".into()),
        Some([id]) if *id == here => Err(format!("{} is the world one is on", name(m, *id))),
        Some([id]) => Ok(*id),
        None => Err(format!("no world \"{what}\" in the address book: its name, its address or its number")),
        Some(several) => {
            let more = if several.len() > TOLD { format!(" and {} more", several.len() - TOLD) } else { String::new() };
            Err(format!("\"{what}\" is several: {}{more}", several.iter().take(TOLD).map(|id| name(m, *id)).collect::<Vec<_>>().join(", ")))
        }
    }
}
/// A planet's name, with its world's number where that is not in it.
pub fn name(m: &Dialling, planet: u32) -> String {
    m.world(planet).map_or("nowhere".into(), |w| if w.name.contains(&w.seed.to_string()) { w.name.clone() } else { format!("{} (world {})", w.name, w.seed) })
}

/// What is to be done next for the gate here to lead to that planet.
pub fn next(d: &Dialled, keys: &[DhdKey], to: u32) -> Result<Next, String> {
    let m = &d.machine;
    let called = name(m, to);
    let gone = || m.world(to).and_then(|w| w.gone).map_or(String::new(), |why| format!(": {why}"));
    let (here, there) = (m.planet(d.here).ok_or("no gate here")?, m.planet(to).ok_or_else(|| format!("the gate of {called} is gone{}", gone()))?);
    let want = dial_sequence(here, there).ok_or_else(|| format!("{called} cannot be dialled from here: this gate's own point of origin is in its address"))?;
    let gate = m.gate(d.here).ok_or("no gate here")?;
    let calm = d.leads().is_some_and(|l| l.planet == to && l.ready);
    // (The wormhole one came by, open still: shut first, as whoever came through it may.)
    if d.may_shut() && gate.phase == GatePhase::Open {
        return Ok(Next::Press(Spot::Dome));
    }
    of_gate(&gate, &want, (to, calm), |id| name(m, id), |letter| keys.iter().position(|k| k.glyph.letter == letter))
}
/// By how the gate is: `want`, the letters to press; `calm`, whether it leads there and takes one.
fn of_gate(g: &GateState, want: &str, (to, calm): (u32, bool), called: impl Fn(u32) -> String, key: impl Fn(char) -> Option<usize>) -> Result<Next, String> {
    let dialled = glyph_letters(&g.dialed);
    let symbol = |n: usize| {
        let letter = want.chars().nth(n).ok_or("its address is dialled whole already")?;
        key(letter).map(|k| Next::Press(Spot::Key(k))).ok_or(format!("the symbol {letter} is not on this DHD"))
    };
    if calm {
        return Ok(Next::Open);
    }
    let comes_in = g.direction == Some(Direction::Inbound);
    match g.phase {
        GatePhase::Idle => symbol(0),
        // (Another gate dials this one, and is not locked onto it yet: one's own dialling wins.)
        GatePhase::Dialing | GatePhase::Encoding if comes_in => symbol(0),
        GatePhase::Locked | GatePhase::Opening | GatePhase::Open if comes_in => {
            let from = g.peer.map_or(String::new(), |p| format!(" from {}", called(p)));
            Err(format!("a wormhole comes in{from}: nothing is dialled out of this gate till it is shut (`world` opens one anew, its gate at rest)"))
        }
        GatePhase::Dialing | GatePhase::Encoding if want.starts_with(&dialled) => symbol(dialled.chars().count()),
        // (Symbols of another address: the dome lets go of them.)
        GatePhase::Dialing | GatePhase::Encoding => Ok(Next::Press(Spot::Dome)),
        GatePhase::Failed if dialled == want => Err("dialled whole, and the gate did not lock: the gate there is busy, or is not there".into()),
        GatePhase::Failed if g.until.is_none() => Ok(Next::Press(Spot::Dome)),
        GatePhase::Locked if g.peer.is_none_or(|p| p == to) => Ok(Next::Press(Spot::Dome)),
        // (P3W-451's.)
        GatePhase::Open | GatePhase::Closing if g.peer.is_none() => Err("it opened for a moment and leads nowhere: no gate is reached from here".into()),
        GatePhase::Locked => Ok(Next::Wait("waiting for the gate to let go of another address", LETS_GO)),
        GatePhase::Open if g.peer == Some(to) => Ok(Next::Wait("waiting for the wormhole to be calm", GATE)),
        // (Open to elsewhere: shut first.)
        GatePhase::Open => Ok(Next::Press(Spot::Dome)),
        _ => Ok(Next::Wait("waiting for the gate", GATE)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialling::HERE;

    #[test]
    fn a_world_is_found_by_its_name_its_address_or_its_number() {
        let m = Dialling::new(3000);
        let id = |seed: u32| (1..=m.count()).find(|p| m.seed_of(*p) == Some(seed));
        let alaris = m.world((1..=m.count()).find(|p| m.world(*p).is_some_and(|w| w.name == "Alaris")).expect("Alaris")).expect("it").clone();
        for what in ["Alaris", "alaris", "Alar", &alaris.address, &alaris.seed.to_string()] {
            assert_eq!(named(&m, HERE, what).ok(), id(alaris.seed), "{what}");
        }
        assert!(name(&m, id(alaris.seed).expect("it")).contains(&alaris.seed.to_string()));
        assert_eq!(named(&m, HERE, "p4x-636").ok(), named(&m, HERE, "Velona").ok(), "by its code");
        assert!(named(&m, HERE, "Velona").is_ok());
        assert!(named(&m, HERE, "3000").is_err_and(|e| e.contains("the world one is on")));
        assert!(named(&m, HERE, "P").is_err_and(|e| e.contains("several") && e.contains("more")));
        assert!(named(&m, HERE, "nowhere at all").is_err_and(|e| e.contains("no world")) && named(&m, HERE, " ").is_err());
    }

    /// Every step of a dial done as it is told, from a gate at rest and from one with symbols of another address on it: it opens there; then to another
    /// world, the first shut by its dome; a gone one, and one that comes in, refused.
    #[test]
    fn what_is_told_next_opens_the_gate_there() {
        let mut d = Dialled::new(3000, None);
        let keys = forms::dhd::layout::dhd_keys(&forms::dhd::layout::dhd_glyphs(d.machine.planet(HERE).expect("here").poo, None));
        let mut look = forms::dhd::look::look_of(&keys, None, "");
        let (chulak, alaris) = (named(&d.machine, HERE, "Chulak").expect("Chulak"), named(&d.machine, HERE, "Alaris").expect("Alaris"));
        let mut now = 1000.0;
        // (Two symbols of the other's address on it already.)
        let other = d.machine.planet(alaris).expect("Alaris").address.clone();
        for letter in other.chars().take(2) {
            d.press_part(Spot::Key(keys.iter().position(|k| k.glyph.letter == letter).expect("a key")), &keys, now);
            now += 500.0;
            d.beat(&keys, now, &mut look);
        }
        for to in [chulak, alaris] {
            let (from, mut pressed) = (now, Vec::new());
            while next(&d, &keys, to) != Ok(Next::Open) {
                assert!(now - from < 60_000.0, "not open after a minute: {pressed:?}, {:?}", d.machine.gate(HERE));
                if let Next::Press(part) = next(&d, &keys, to).expect("it goes on") {
                    d.press_part(part, &keys, now);
                    pressed.push(part);
                }
                // (As long as a hand takes from one to the next.)
                for _ in 0..25 {
                    now += 16.0;
                    d.beat(&keys, now, &mut look);
                }
            }
            assert_eq!(d.leads().map(|l| l.planet), Some(to));
            assert_eq!(pressed.len(), 9, "what was on it let go of, or the gate shut; its seven symbols; the dome: {pressed:?}");
        }
        let abydos = named(&d.machine, HERE, "Abydos").expect("Abydos");
        assert!(next(&d, &keys, abydos).is_err_and(|e| e.contains("gone") && e.contains("Anubis")));
        // (The other end of the same wormhole: he who came through it shuts it, then dials.)
        let mut there = d.there(alaris);
        assert!(there.may_shut());
        assert_eq!(next(&there, &keys, chulak).ok(), Some(Next::Press(Spot::Dome)));
        there.press_part(Spot::Dome, &keys, now);
        for _ in 0..1000 {
            now += 16.0;
            there.beat(&keys, now, &mut look);
        }
        assert!(there.machine.gate(alaris).is_none_or(|g| g.phase == GatePhase::Idle) && !there.may_shut(), "shut, and no longer his to shut");
        assert!(matches!(next(&there, &keys, chulak), Ok(Next::Press(Spot::Key(_)))));
    }
}
