// The 40 Milky Way glyphs, as the old app's `gateSymbols.js` and the `glyph` table define them.
// `letter` is the character the sg1Glyph font draws, and what gate addresses are stored as.
// `ringSlot` is the glyph's place on the inner ring (0 at the top, counted clockwise as the ring turns).
// Glyph 1 (Earth) and glyph 40 (Abydos) share slot 0 and are `exclusive`: a DHD only shows an exclusive
// glyph on the planet whose point of origin it is, and no address may use one.

export type GlyphId = number;

export interface Glyph {
  readonly id: GlyphId;
  readonly letter: string;
  readonly label: string;
  readonly ringSlot: number;
  readonly exclusive: boolean;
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
] as const;

const LETTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmn';

export const GLYPHS: readonly Glyph[] = LABELS.map((label, index) => {
  const id = index + 1;
  return {
    id,
    letter: LETTERS.charAt(index),
    label,
    ringSlot: id === 40 ? 0 : index,
    exclusive: id === 1 || id === 40,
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

/**
 * The ring's rotation, in degrees, that brings this glyph to the top chevron. Same values as the old
 * app (slot 0 at 0°, slot 1 at 350.77°, ..., slot 38 at 9.23°): the ring never wraps past 0°, so a roll
 * from glyph 1 to glyph 2 goes nearly all the way round, exactly as it does today.
 */
export function ringAngle(glyph: Glyph): number {
  return glyph.ringSlot === 0 ? 0 : 360 - glyph.ringSlot * DEGREES_PER_SLOT;
}

/** Whether a DHD on a planet whose point of origin is `poo` shows this glyph. */
export function isOnDhd(glyph: Glyph, poo: GlyphId): boolean {
  return !glyph.exclusive || glyph.id === poo;
}
