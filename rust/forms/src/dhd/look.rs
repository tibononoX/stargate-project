//! What the DHD shows (today's `dhd/look.ts`), from the gate's state (the same for everyone on the planet) and what this player picked: each key's
//! light, the dome's, the light of the hour on it.

use rules::gate::{Direction, GatePhase, GateState};
use serde::Serialize;

use super::{V3, rounded as round};
use super::layout::{DhdKey, KeyGlyph};
use super::place::{DhdPlace, to_head, to_world};

type V4 = [f64; 4];

/// The dome: dark; glowing low once the address is locked, to be pressed; lit from its press until the gate closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DomeLight {
    Dark,
    Armed,
    Lit,
}

pub fn dome_of(gate: Option<&GateState>) -> DomeLight {
    match gate.map(|g| g.phase) {
        Some(GatePhase::Sealing | GatePhase::Locked) => DomeLight::Armed,
        Some(GatePhase::Opening | GatePhase::Open | GatePhase::Closing) => DomeLight::Lit,
        _ => DomeLight::Dark,
    }
}

/// The light on it, ways in the head's frame: the hour's and its shaded side's, the way to it; the open gate's and the way to that; the air before
/// it (its colour, how much); the sun's shadow of it on the ground (its way, colour and strength; 0: none); how dark the ground is under it; our own
/// gate's shadow, in which its own is no darker (from the head's frame to the world's, its three axes, where it is, then how high the gate's middle
/// is, whether its opening is filled; none: empty).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DhdLight {
    pub light: V3,
    pub shade: V3,
    pub from: V3,
    pub horizon: V3,
    pub shine: V3,
    pub veil: V4,
    pub sun: V3,
    pub shadow: V4,
    pub under: f64,
    pub ring: Vec<f64>,
}

/// Over the player's left shoulder: until the one standing by the gate is there to say where the light comes from.
const FROM: V3 = [-0.46, 0.83, 0.31];
/// The gate behind it, its light from a little above.
const BEHIND: V3 = [0.0, 0.2425, -0.9701];

fn near(v: f64) -> f64 {
    round(v * 250.0) / 250.0
}

/// The panel's light: the place's, as the gate's stone has it (`stone`: red, green, blue to 255; none: white), from where it falls on the one
/// `standing` by the gate; `open`: the event horizon shines on it, as much as on that one.
pub fn panel_light(stone: Option<[f64; 3]>, open: bool, standing: Option<&DhdLight>) -> DhdLight {
    let k = stone.map_or([1.0; 3], |s| s.map(|v| v / 255.0));
    let light = k.map(near);
    // (Until that one is there to say: more of it by night, as the eye gets used to the dark.)
    let shine = if open { 0.2 * (1.0 - 0.8 * ((k[0] + k[1] + k[2]) / 3.0)) } else { 0.0 };
    DhdLight {
        light,
        shade: [light[0] * 0.62, light[1] * 0.63, light[2] * 0.68],
        from: standing.map_or(FROM, |s| s.from),
        horizon: standing.map_or([0.3 * shine, 0.6 * shine, 0.95 * shine], |s| s.horizon),
        shine: BEHIND,
        veil: [0.0; 4],
        sun: FROM,
        shadow: [0.0; 4],
        under: 0.5,
        ring: Vec::new(),
    }
}

/// One of the gate's lights on a character (today's `gateShine.ts` `Glow`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub from: V3,
    pub color: V3,
    pub round: f64,
}
/// The light on a character (today's `character/glPerson.ts` `CharacterLight`); `veil`: the air before him, its colour and how much.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharacterLight {
    pub light: V3,
    pub from: V3,
    pub shade: V3,
    pub veil: Option<(V3, f64)>,
    pub glows: [Glow; 2],
    pub under: f64,
}
/// The sun's light for shadows (today's `character/glShadow.ts` `Sunlight`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sunlight {
    pub from: V3,
    pub strength: f64,
    pub color: V3,
    pub spread: f64,
}

/// The DHD standing by the gate, lit as the characters are and casting its shadow as they do; `gate`: how high our own gate's middle is, whether its
/// opening is filled.
pub fn standing_light(place: &DhdPlace, lit: &CharacterLight, sun: Option<&Sunlight>, gate: Option<(f64, bool)>) -> DhdLight {
    let way = |v: V3| to_head(place.turn, v).map(near);
    let glow = lit.glows[0];
    let ring = gate.map_or(Vec::new(), |(centre, filled)| {
        let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        axes.into_iter().flat_map(|v| to_head(place.turn, v)).chain(to_world(place, [0.0; 3])).chain([centre, if filled { 1.0 } else { 0.0 }]).collect()
    });
    DhdLight {
        // (Dark bronze by daylight: lighter than in the hand, or it is only a shape.)
        light: lit.light.map(|c| near(c * 1.3)),
        shade: lit.shade.map(|c| near(c * 1.2)),
        from: way(lit.from),
        // (In steps the eye hardly sees: it flickers. Stronger than on a person: the dark bronze shines, and mostly its far side is lit.)
        horizon: glow.color.map(|c| round(c * 1.8 * 60.0) / 60.0),
        shine: way(glow.from),
        veil: lit.veil.map_or([0.0; 4], |(c, amount)| [c[0], c[1], c[2], amount].map(near)),
        sun: sun.map_or_else(|| way(lit.from), |s| way(s.from)),
        shadow: sun.map_or([0.0; 4], |s| [s.color[0], s.color[1], s.color[2], s.strength].map(near)),
        under: 0.34 * lit.under,
        ring,
    }
}

/// What a key shows (today's `state.ts` `DhdButton`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DhdButton {
    Next,
    Active,
    Disabled,
    Idle,
}

fn busy(phase: GatePhase) -> bool {
    use GatePhase::{Closing, Failing, Locked, Locking, Open, Opening, Resetting, Sealing};
    matches!(phase, Locking | Sealing | Locked | Opening | Open | Closing | Failing | Resetting)
}
/// A key's light (today's `state.ts` `dhdButton`); `selected`: the address picked, its whole sequence.
pub fn dhd_button(glyph: &KeyGlyph, gate: Option<&GateState>, selected: &str) -> DhdButton {
    let picked = |n: usize| selected.chars().nth(n) == Some(glyph.letter);
    // EARTH mode: presses build the queue; the queue is what the DHD shows.
    if let Some(g) = gate
        && (!g.queued.is_empty() || g.auto)
    {
        if g.queued.contains(&glyph.id) {
            return DhdButton::Active;
        }
        if g.queued.len() == 7 || g.auto {
            return DhdButton::Disabled;
        }
        if picked(g.queued.len()) {
            return DhdButton::Next;
        }
    }
    let outbound = gate.filter(|g| g.direction == Some(Direction::Outbound));
    let dialed: &[u32] = outbound.map_or(&[], |g| &g.dialed);
    if !outbound.is_some_and(|g| busy(g.phase)) && picked(dialed.len()) {
        return DhdButton::Next;
    }
    if dialed.contains(&glyph.id) {
        return DhdButton::Active;
    }
    if gate.is_some_and(|g| busy(g.phase) || (g.direction == Some(Direction::Inbound) && g.phase != GatePhase::Dialing)) {
        return DhdButton::Disabled;
    }
    DhdButton::Idle
}
/// Whether the dome is the next to press (today's `state.ts` `redButtonClass`, its "next" alone).
fn dome_next(gate: Option<&GateState>, selected: &str) -> bool {
    let Some(g) = gate else { return false };
    let free = g.phase == GatePhase::Idle || (g.direction == Some(Direction::Inbound) && g.phase == GatePhase::Dialing);
    if free && g.queued.len() == 7 && !g.auto && !selected.is_empty() {
        return true;
    }
    use GatePhase::{Closing, Locked, Open, Opening, Sealing};
    matches!(g.phase, Sealing | Locked | Opening | Open | Closing) && !selected.is_empty()
}

/// What is lit on its keys and its dome.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    pub keys: Vec<DhdButton>,
    pub dome: DomeLight,
    pub dome_next: bool,
}
/// What is lit on its keys and its dome: what the gate has dialled, the next symbol of the address picked (`selected`, its whole sequence; "": none).
/// (Today's is also told where the player came from, which changes nothing of this.)
pub fn look_of(keys: &[DhdKey], gate: Option<&GateState>, selected: &str) -> Look {
    let mut look = Look { keys: Vec::with_capacity(keys.len()), dome: DomeLight::Dark, dome_next: false };
    look_into(keys, gate, selected, &mut look);
    look
}
/// `look_of` written into `look`, its list of keys refilled: no memory asked once it is as long.
pub fn look_into(keys: &[DhdKey], gate: Option<&GateState>, selected: &str, look: &mut Look) {
    let dome = dome_of(gate);
    look.keys.clear();
    look.keys.extend(keys.iter().map(|k| dhd_button(&k.glyph, gate, selected)));
    (look.dome, look.dome_next) = (dome, dome == DomeLight::Armed && dome_next(gate, selected));
}
