use base::stream::Stream;
use serde::{Deserialize, Serialize};

use crate::glyphs::{GLYPHS, GlyphId, OWN_ORIGIN, glyph_by_id, glyph_by_letter};

/// Without its point of origin.
pub const ADDRESS_LENGTH: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DialMode {
    Earth,
    Dhd,
}

/// What the gates' rules need of a planet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanetInfo {
    pub id: u32,
    /// Six letters.
    pub address: String,
    /// Its point of origin.
    pub poo: GlyphId,
    pub dial_mode: DialMode,
    #[serde(default)]
    pub has_iris: bool,
    /// Never found before all of its address is in.
    #[serde(default)]
    pub hidden: bool,
    /// Whatever is dialled from it, it opens for a moment and shuts, and no other gate knows of it (P3W-451's, held by its black hole: `collapsed`).
    #[serde(default)]
    pub leads_nowhere: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AddressProblem {
    Length,
    UnknownGlyph,
    RepeatedGlyph,
    ExclusiveGlyph,
    UnknownPoo,
    ExclusivePoo,
    PooInAddress,
}
/// In the order they are found, each once.
pub fn check_address(address: &str, poo: GlyphId, allow_exclusive_poo: bool) -> Vec<AddressProblem> {
    use AddressProblem::*;
    let mut problems = Vec::new();
    let mut add = |problem: AddressProblem, there: bool| {
        if there && !problems.contains(&problem) {
            problems.push(problem);
        }
    };
    let letters: Vec<char> = address.chars().collect();
    add(Length, letters.len() != ADDRESS_LENGTH);
    for (k, letter) in letters.iter().enumerate() {
        let glyph = glyph_by_letter(*letter);
        add(UnknownGlyph, glyph.is_none());
        add(ExclusiveGlyph, glyph.is_some_and(|g| g.exclusive));
        add(RepeatedGlyph, letters[..k].contains(letter));
    }
    let origin = glyph_by_id(poo);
    add(UnknownPoo, origin.is_none());
    add(ExclusivePoo, origin.is_some_and(|g| g.exclusive) && poo != OWN_ORIGIN && !allow_exclusive_poo);
    add(PooInAddress, origin.is_some_and(|g| letters.contains(&g.letter)));
    problems
}

/// Letters that are no glyph's dropped.
pub fn address_glyphs(address: &str) -> Vec<GlyphId> {
    address.chars().filter_map(glyph_by_letter).map(|g| g.id).collect()
}
pub fn glyph_letters(ids: &[GlyphId]) -> String {
    ids.iter().filter_map(|id| glyph_by_id(*id)).map(|g| g.letter).collect()
}

/// How a planet stands from another, by who can dial whom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RouteKind {
    #[serde(rename = "self")]
    Here,
    /// It has our point of origin in its address.
    Unreachable,
    /// We have its own in ours.
    OneWay,
    TwoWay,
}
pub fn route_kind(from: &PlanetInfo, to: &PlanetInfo) -> RouteKind {
    let has = |p: &PlanetInfo, poo: GlyphId| glyph_by_id(poo).is_some_and(|g| p.address.contains(g.letter));
    if from.id == to.id {
        RouteKind::Here
    } else if has(to, from.poo) {
        RouteKind::Unreachable
    } else if has(from, to.poo) {
        RouteKind::OneWay
    } else {
        RouteKind::TwoWay
    }
}
/// The seven letters to press; none: it cannot be dialled from there.
pub fn dial_sequence(from: &PlanetInfo, to: &PlanetInfo) -> Option<String> {
    let dialled = !matches!(route_kind(from, to), RouteKind::Here | RouteKind::Unreachable);
    dialled.then(|| to.address.chars().chain(glyph_by_id(from.poo).map(|g| g.letter)).collect())
}

/// Those but `from` whose address has what is dialled so far in it, side by side. Never a hidden one.
pub fn match_destinations<'a>(dialed: &[GlyphId], planets: impl Iterator<Item = &'a PlanetInfo>, from: u32) -> Vec<&'a PlanetInfo> {
    let letters = glyph_letters(dialed);
    planets.filter(|p| !letters.is_empty() && p.id != from && !p.hidden && p.address.contains(&letters)).collect()
}

/// A seed's own address, and its point of origin: its own (the owner, 2026-12-17: `OWN_ORIGIN`), so that every gate reaches it and it reaches every gate;
/// drawn again while it is `taken`. (Lore worlds have others: `lore`.) None: all are, a thousand times over.
pub fn seeded_address(seed: u32, taken: impl Fn(&str) -> bool) -> Option<(String, GlyphId)> {
    (0..1000).find_map(|attempt| {
        let mut random = Stream::new(seed, attempt + 306);
        let mut pool: Vec<_> = GLYPHS.iter().filter(|g| !g.exclusive).collect();
        let mut pick = || pool.remove((random.share() * pool.len() as f64) as usize);
        let address: String = (0..ADDRESS_LENGTH).map(|_| pick().letter).collect();
        (!taken(&address)).then_some((address, OWN_ORIGIN))
    })
}
