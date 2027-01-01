//! The DHD of the show (today's `dhd/layout.ts`): its measures and where each key is. Places in metres from the middle of its dish, the dish's own way
//! up (y out of it, x to the right, z towards who stands at it). The keys are in the prop's own order, each symbol turned as it is there. A symbol no
//! other gate has (the planet's own point of origin) is anywhere among the others, by its gate's address, its ring making room for it; Earth's has the
//! place it has on the prop.
use std::f64::consts::PI;

use base::sums::{cos, sin};
use rules::glyphs::GLYPHS;

use super::V3;

/// One of the dial's two steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ring {
    Outer,
    Inner,
}
/// A ring's inner and outer edge, the dial's height at each, m.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub r0: f64,
    pub r1: f64,
    pub y0: f64,
    pub y1: f64,
}
/// The dial's two steps, the pleated collar round the dome, the dome: radii and heights, m.
pub struct Head {
    pub outer: Step,
    pub inner: Step,
    pub collar: f64,
    pub dome: f64,
}
pub const HEAD: Head = Head { outer: Step { r0: 0.283, r1: 0.41, y0: 0.056, y1: 0.04 }, inner: Step { r0: 0.153, r1: 0.264, y0: 0.108, y1: 0.093 }, collar: 0.152, dome: 0.115 };
impl Head {
    pub const fn of(&self, ring: Ring) -> Step {
        match ring {
            Ring::Outer => self.outer,
            Ring::Inner => self.inner,
        }
    }
}

/// An oval: half its width, half its depth in front and behind, m.
#[derive(Clone, Copy, Debug)]
pub struct Oval {
    pub across: f64,
    pub front: f64,
    pub back: f64,
}
/// The dish; the middle of the thick rim round it, and behind it of the arms the rim goes on as.
pub const OVAL_DISH: Oval = Oval { across: 0.63, front: 0.48, back: 0.492 };
pub const OVAL_RIM: Oval = Oval { across: 0.656, front: 0.508, back: 0.6 };

/// A place on one of those ovals, `turn` radians clockwise from the front (a quarter turn is its side): x, z.
pub fn on_oval(o: Oval, turn: f64) -> [f64; 2] {
    let c = cos(turn);
    [-sin(turn) * o.across, c * (if c > 0.0 { o.front } else { o.back })]
}

/// Between two keys, m; how much a key stands out of the dial.
pub const GAP: f64 = 0.006;
pub const KEY_HEIGHT: f64 = 0.009;
/// The dial's top comes up by this much at a ring's outer edge, m.
pub const DIAL_LIP: f64 = 0.004;
/// How far a key goes down as it is pressed, m.
pub const KEY_PRESS: f64 = 0.0014;
/// Keys on a ring, the planet's own symbol apart.
pub const RING_KEYS: usize = 19;
/// The most keys a DHD has.
pub const MAX_KEYS: usize = 2 * RING_KEYS + 1;

/// A glyph as a DHD has it (shared `glyphs.ts`): `origin`, on a gate's DHD, its own point of origin's address, and its world's seed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyGlyph {
    pub id: u32,
    pub letter: char,
    pub exclusive: bool,
    pub origin: Option<(String, u32)>,
}
/// A gate's own point of origin, on every world but those whose the show tells (shared `OWN_ORIGIN`).
pub const OWN_ORIGIN: u32 = 41;

/// The glyphs a planet's DHD shows (today's `state.ts` `dhdGlyphs`, over all the glyphs): an exclusive one only on its own planet, told whose it is.
pub fn dhd_glyphs(poo: u32, gate: Option<(&str, u32)>) -> Vec<KeyGlyph> {
    let all = GLYPHS.iter().map(|g| (g.id, g.letter, g.exclusive)).chain([(OWN_ORIGIN, 'o', true)]);
    all.filter(|g| !g.2 || g.0 == poo)
        .map(|(id, letter, exclusive)| KeyGlyph { id, letter, exclusive, origin: if exclusive { gate.map(|(address, world)| (address.into(), world)) } else { None } })
        .collect()
}

/// A key: the middle of it (`angle`, radians clockwise from the front as seen from above), half of what it takes of its ring, how far its symbol is
/// turned from the way the font draws it, degrees clockwise.
#[derive(Clone, Debug, PartialEq)]
pub struct DhdKey {
    pub glyph: KeyGlyph,
    pub ring: Ring,
    pub angle: f64,
    pub half: f64,
    pub turn: f64,
    pub own: bool,
}

/// The prop's keys, clockwise from the front: each one's symbol, by its letter, and how it is turned there.
const PROP_OUTER: [(char, f64); 19] = [
    ('D', 270.0),
    ('T', 24.0),
    ('I', 348.0),
    ('E', 192.0),
    ('f', 264.0),
    ('M', 0.0),
    ('S', 324.0),
    ('V', 156.0),
    ('G', 121.0),
    ('l', 234.0),
    ('F', 348.0),
    ('c', 180.0),
    ('X', 190.0),
    ('h', 260.0),
    ('L', 270.0),
    ('k', 180.0),
    ('K', 78.0),
    ('U', 318.0),
    ('C', 165.0),
];
const PROP_INNER: [(char, f64); 19] = [
    ('Y', 342.0),
    ('j', 60.0),
    ('H', 264.0),
    ('a', 84.0),
    ('e', 252.0),
    ('O', 211.0),
    ('i', 61.0),
    ('d', 270.0),
    ('P', 4.0),
    ('b', 78.0),
    ('J', 174.0),
    ('g', 242.0),
    ('m', 198.0),
    ('Z', 108.0),
    ('W', 33.0),
    ('R', 252.0),
    ('N', 258.0),
    ('Q', 264.0),
    ('B', 153.0),
];
/// Whose place is the point of origin's on the prop: Earth's goes there, before it.
const ORIGIN: char = 'M';

/// A number of an address's own (shared `origin.ts` `addressSeed`: FNV-1a).
pub fn address_seed(address: &str) -> u32 {
    address.encode_utf16().fold(0x811c_9dc5u32, |h, c| (h ^ u32::from(c)).wrapping_mul(0x0100_0193))
}
/// Where a gate's own point of origin is on its DHD (shared `ring.ts` `originKey`): the ring of keys, and how many of that ring's keys come before it,
/// clockwise from the front. None: Earth's and the shared ones, at their own place.
pub fn origin_key(address: &str, poo: u32) -> Option<(Ring, usize)> {
    // (The glyphs no other gate has, Earth's aside.)
    if poo != 40 && poo != OWN_ORIGIN {
        return None;
    }
    let place = ((f64::from(address_seed(&format!("dhd{address}"))) / 4_294_967_296.0) * 38.0).floor() as usize;
    Some(if place < 19 { (Ring::Outer, place) } else { (Ring::Inner, place - 19) })
}

/// The keys of these symbols: the outer ring's, then the inner one's, clockwise from the front.
pub fn dhd_keys(glyphs: &[KeyGlyph]) -> Vec<DhdKey> {
    let own = glyphs.iter().find(|g| g.exclusive);
    let on_prop = || PROP_OUTER.iter().position(|p| p.0 == ORIGIN).map(|before| (Ring::Outer, before));
    let place = own.and_then(|own| own.origin.as_ref().and_then(|address| origin_key(address, own.id)).or_else(on_prop));
    let mut all = Vec::new();
    for (ring, prop) in [(Ring::Outer, &PROP_OUTER), (Ring::Inner, &PROP_INNER)] {
        let mut keys: Vec<(&KeyGlyph, f64, bool)> =
            prop.iter().flat_map(|(letter, turn)| glyphs.iter().filter(move |g| g.letter == *letter).map(move |g| (g, *turn, false))).collect();
        if let (Some(own), Some((its, before))) = (own, place)
            && its == ring
        {
            keys.insert(before.min(keys.len()), (own, 0.0, true));
        }
        let half = PI / keys.len() as f64;
        all.extend(keys.into_iter().enumerate().map(|(i, (glyph, turn, own))| DhdKey { glyph: glyph.clone(), ring, angle: (2 * i + 1) as f64 * half, half, turn, own }));
    }
    all
}

/// A place so far from the dial's middle, so far round from the front: x, z.
pub fn around(r: f64, angle: f64) -> [f64; 2] {
    [-sin(angle) * r, cos(angle) * r]
}

/// The dial's height at `r` on a ring, its keys aside.
pub fn dial_height(ring: Ring, r: f64) -> f64 {
    let Step { r0, r1, y0, y1 } = HEAD.of(ring);
    y0 + ((y1 - y0) * (r - r0)) / (r1 - r0)
}

/// A key's outline on its top, `inset` m inside what it takes of its ring (half a gap: its own edge): its outer arc, then its inner one back.
/// (Today's leaves out `inset` 0, `segments` 4 and `up` `KEY_HEIGHT`.)
pub fn key_outline(key: &DhdKey, inset: f64, segments: usize, up: f64) -> Vec<V3> {
    let Step { r0, r1, .. } = HEAD.of(key.ring);
    let arc = |r: f64, from: f64| {
        (0..=segments).map(move |i| {
            let [x, z] = around(r, key.angle + (key.half - inset / r) * from * (1.0 - (2 * i) as f64 / segments as f64));
            [x, dial_height(key.ring, r) + up, z]
        })
    };
    arc(r1 - inset, -1.0).chain(arc(r0 + inset, 1.0)).collect()
}

/// The dome's outline, its collar with it (today's leaves out 24 segments).
pub fn dome_outline(segments: usize) -> Vec<V3> {
    (0..segments)
        .map(|i| {
            let [x, z] = around(HEAD.collar, (i as f64 / segments as f64) * 2.0 * PI);
            [x, HEAD.inner.y0 + 0.02, z]
        })
        .collect()
}
