/// From 1 to 40.
pub type GlyphId = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
    pub id: GlyphId,
    /// What an address is written with.
    pub letter: char,
    /// Its place on the ring, from the top, clockwise.
    pub ring_slot: u32,
    /// Only the planet whose point of origin it is has it.
    pub exclusive: bool,
}

pub const RING_SLOTS: u32 = 39;
pub const DEGREES_PER_SLOT: f64 = 360.0 / RING_SLOTS as f64;
const LETTERS: &[u8; 40] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmn";

/// A gate's own point of origin, on every world but those whose the show tells: one glyph to the rules, each gate's drawn its own way (`origin`). It is
/// not among `GLYPHS`, as today's 41st is: who needs it asks for it by this.
pub const OWN_ORIGIN: GlyphId = 41;

/// The first is Earth's, the last Abydos's.
pub const GLYPHS: [Glyph; 40] = {
    let mut all = [Glyph { id: 1, letter: 'A', ring_slot: 0, exclusive: true }; 40];
    let mut k = 1;
    while k < 40 {
        let last = k == 39;
        all[k] = Glyph { id: k as u32 + 1, letter: LETTERS[k] as char, ring_slot: if last { 0 } else { k as u32 }, exclusive: last };
        k += 1;
    }
    all
};

/// A gate's own point of origin as the rules know it (today's 41st glyph): its letter, at the top of its own ring, its own gate's alone.
pub const OWN: Glyph = Glyph { id: OWN_ORIGIN, letter: 'o', ring_slot: 0, exclusive: true };

/// Among `GLYPHS`, or a gate's own, `OWN`.
pub fn glyph_by_id(id: GlyphId) -> Option<&'static Glyph> {
    GLYPHS.iter().chain([&OWN]).find(|g| g.id == id)
}
pub fn glyph_by_letter(letter: char) -> Option<&'static Glyph> {
    GLYPHS.iter().chain([&OWN]).find(|g| g.letter == letter)
}
/// How far the ring turns to bring it to the top, degrees.
pub fn ring_angle(glyph: &Glyph) -> f64 {
    if glyph.ring_slot == 0 { 0.0 } else { 360.0 - f64::from(glyph.ring_slot) * DEGREES_PER_SLOT }
}
/// Whether the dialling device of a planet of that point of origin has it.
pub fn is_on_dhd(glyph: &Glyph, poo: GlyphId) -> bool {
    !glyph.exclusive || glyph.id == poo
}
