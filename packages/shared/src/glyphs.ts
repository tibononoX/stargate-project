// The 40 Milky Way glyphs, as the old app's `gateSymbols.js` and the `glyph` table define them.
// `letter` is the character the sg1Glyph font draws, and what gate addresses are stored as.
// `ringSlot` is the glyph's place on Earth's ring (0 at the top, counted clockwise as the ring turns); on another gate's, see ring.ts.
// Glyph 1 (Earth), glyph 40 (Abydos) and glyph 41 (every other gate's own point of origin, each drawn its own way: origin.ts) are
// `exclusive`: a DHD only shows an exclusive glyph on the planet whose point of origin it is, and no address may use one.

export type GlyphId = number;

export interface Glyph {
  readonly id: GlyphId;
  readonly letter: string;
  readonly label: string;
  readonly ringSlot: number;
  readonly exclusive: boolean;
  /** On a gate's DHD, its own point of origin: the gate's address, which says where it is among the others (ring.ts) and, for glyph 41, what it looks like (origin.ts). */
  readonly origin?: string;
}

/** Number of glyph slots on the ring. */
export const RING_SLOTS = 39;
/** Degrees between two neighbouring ring slots. */
export const DEGREES_PER_SLOT = 360 / RING_SLOTS;

const LABELS = [
  'Earth', 'Crater', 'Virgo', 'Bootes', 'Centaurus', 'Libra', 'Serpens Caput', 'Norma', 'Scorpio', 'Cra',
  'Scutum', 'Sagittarius', 'Aquila', 'Mic', 'Capricorn', 'Pisces Austrinus', 'Equuleus', 'Aquarius', 'Pegasus',
  'Sculptor', 'Pisces', 'Andromeda', 'Triangulum', 'Aries', 'Perseus', 'Cetus', 'Taurus', 'Auriga', 'Eridanus',
  'Orion', 'Canis Minor', 'Monoceros', 'Gemini', 'Hydra', 'Lynx', 'Cancer', 'Sextans', 'Leo Minor', 'Leo', 'Abydos',
  'Point of origin',
] as const;

const LETTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmno';

/** A gate's own point of origin, on every world but those whose the show tells: one glyph to the rules, each gate's drawn its own way (origin.ts). */
export const OWN_ORIGIN: GlyphId = 41;

export const GLYPHS: readonly Glyph[] = LABELS.map((label, index) => {
  const id = index + 1;
  return {
    id,
    letter: LETTERS.charAt(index),
    label,
    ringSlot: id >= 40 ? 0 : index,
    exclusive: id === 1 || id >= 40,
  };
});

const byId = new Map(GLYPHS.map((glyph) => [glyph.id, glyph]));
const byLetter = new Map(GLYPHS.map((glyph) => [glyph.letter, glyph]));

export function glyphById(id: GlyphId): Glyph | undefined {
  return byId.get(id);
}

export function glyphByLetter(letter: string): Glyph | undefined {
  return byLetter.get(letter);
}

/** Whether a DHD on a planet whose point of origin is `poo` shows this glyph. */
export function isOnDhd(glyph: Glyph, poo: GlyphId): boolean {
  return !glyph.exclusive || glyph.id === poo;
}
