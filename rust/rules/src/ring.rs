//! Where each symbol is on a gate's ring and on its DHD (today's shared `ring.ts`): a point of origin anywhere among the others, not at the same place on
//! every gate, and the ring turned so that it is the one on top at rest. The ring keeps the others' usual order, round: what changes from a gate to
//! another is which two its own is between, by its address. Earth's is the show's.
use crate::glyphs::{DEGREES_PER_SLOT, GLYPHS, GlyphId, OWN_ORIGIN, RING_SLOTS, glyph_by_id};
use crate::origin::address_seed;

/// What says where a gate's symbols are: its address and its point of origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GateSymbols<'a> {
    pub address: &'a str,
    pub poo: GlyphId,
}
/// The ring of keys of a DHD.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyRing {
    Outer,
    Inner,
}

const EARTH: GlyphId = 1;
/// The glyphs every gate has, in the ring's order.
fn shared() -> impl Iterator<Item = GlyphId> {
    GLYPHS.iter().filter(|g| !g.exclusive).map(|g| g.id)
}
/// Whether only the planet whose point of origin it is has this glyph; none: the rules do not know it. (A gate's own, today's glyph 41, is not among
/// `GLYPHS` here.)
fn exclusive(poo: GlyphId) -> Option<bool> {
    if poo == OWN_ORIGIN { Some(true) } else { glyph_by_id(poo).map(|g| g.exclusive) }
}
/// A number from 0 to `n` - 1 of this gate's own; `salt`: another for another use.
fn pick_of(address: &str, salt: &str, n: u32) -> u32 {
    ((f64::from(address_seed(&format!("{salt}{address}"))) / 4_294_967_296.0) * f64::from(n)).floor() as u32
}

/// A gate's ring: its symbols by slot, clockwise from the top at rest, its point of origin the first.
pub fn ring_of(gate: GateSymbols) -> Vec<GlyphId> {
    // (A glyph the rules do not know is taken for a gate's own.)
    let own = exclusive(gate.poo).unwrap_or(true);
    // (A point of origin that is one of the shared glyphs has its own place among them; Earth's then fills the 39th, as on the prop.)
    let order: Vec<GlyphId> = if own { shared().collect() } else { std::iter::once(EARTH).chain(shared()).collect() };
    let from = if gate.poo == EARTH {
        0
    } else if own {
        pick_of(gate.address, "ring", order.len() as u32) as usize
    } else {
        order.iter().position(|id| *id == gate.poo).unwrap_or(0)
    };
    own.then_some(gate.poo).into_iter().chain(order[from..].iter().copied()).chain(order[..from].iter().copied()).collect()
}

/// The slot of a glyph on a gate's ring; none: it is not on it.
pub fn ring_slot_of(gate: GateSymbols, glyph: GlyphId) -> Option<usize> {
    ring_of(gate).iter().position(|id| *id == glyph)
}

/// The ring's rotation, degrees, that brings this glyph to the top chevron, from 0, the point of origin there (slot 1 at 350.77, ..., slot 38 at
/// 9.23): it never goes past 0, so a roll from the first slot to the second goes nearly all the way round, as in the old app.
pub fn ring_angle_of(gate: GateSymbols, glyph: GlyphId) -> f64 {
    ring_slot_of(gate, glyph).filter(|slot| *slot > 0).map_or(0.0, |slot| 360.0 - slot as f64 * DEGREES_PER_SLOT)
}

/// Where a gate's own point of origin is on its DHD: the ring of keys, and how many of that ring's keys come before it, clockwise from the front (0
/// to 18). None: Earth's and the shared ones, at their own place.
pub fn origin_key(gate: GateSymbols) -> Option<(KeyRing, u32)> {
    // (A glyph the rules do not know has none, though the ring takes it for a gate's own: today's.)
    if gate.poo == EARTH || exclusive(gate.poo) != Some(true) {
        return None;
    }
    let place = pick_of(gate.address, "dhd", RING_SLOTS - 1);
    Some(if place < 19 { (KeyRing::Outer, place) } else { (KeyRing::Inner, place - 19) })
}
