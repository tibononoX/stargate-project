// Where each symbol is on a gate's ring and on its DHD (the owner, 2026-12-17: a point of origin anywhere among the others, not at the same place on every gate, and the ring
// turned so that it is the one on top at rest). The ring keeps the others' usual order, round: what changes from a gate to another is which two its own is between, by its address.
// The dialling (gate.ts), the ring as drawn and the DHD all read it here. Earth's is the show's. Pure.
import { DEGREES_PER_SLOT, GLYPHS, RING_SLOTS, glyphById, type GlyphId } from './glyphs.js';
import { addressSeed } from './origin.js';

/** What says where a gate's symbols are: its address and its point of origin. */
export type GateSymbols = { readonly address: string; readonly poo: GlyphId };

/** The glyphs every gate has, in the ring's order. */
const SHARED: readonly GlyphId[] = GLYPHS.filter((g) => !g.exclusive).map((g) => g.id);
const EARTH = 1;
const rings = new Map<string, readonly GlyphId[]>();

/** A number from 0 to `n` - 1 of this gate's own; `salt`: another for another use. */
const pickOf = (address: string, salt: string, n: number) => Math.floor((addressSeed(salt + address) / 4294967296) * n);

/** A gate's ring: its symbols by slot, clockwise from the top at rest, its point of origin the first. */
export function ringOf({ address, poo }: GateSymbols): readonly GlyphId[] {
  const key = `${address} ${poo}`;
  const had = rings.get(key);
  if (had) return had;
  const own = glyphById(poo)?.exclusive ?? true;
  // (A point of origin that is one of the shared glyphs has its own place among them; Earth's then fills the 39th, as on the prop.)
  const order = own ? SHARED : [EARTH, ...SHARED];
  const from = poo === EARTH ? 0 : own ? pickOf(address, 'ring', SHARED.length) : order.indexOf(poo);
  const round = [...order.slice(from), ...order.slice(0, from)];
  const ring = own ? [poo, ...round] : round;
  rings.set(key, ring);
  return ring;
}

/** The slot of a glyph on a gate's ring; -1: it is not on it. */
export const ringSlotOf = (gate: GateSymbols, glyph: GlyphId): number => ringOf(gate).indexOf(glyph);

/**
 * The ring's rotation, degrees, that brings this glyph to the top chevron, from 0, the point of origin there (slot 1 at 350.77, ..., slot 38 at 9.23): it never
 * goes past 0, so a roll from the first slot to the second goes nearly all the way round, as in the old app.
 */
export function ringAngleOf(gate: GateSymbols, glyph: GlyphId): number {
  const slot = ringSlotOf(gate, glyph);
  return slot <= 0 ? 0 : 360 - slot * DEGREES_PER_SLOT;
}

/** Where a gate's own point of origin is on its DHD: the ring of keys, and how many of that ring's keys come before it, clockwise from the front (0 to 18). Null: Earth's and the shared ones, at their own place. */
export function originKey({ address, poo }: GateSymbols): { ring: 'outer' | 'inner'; before: number } | null {
  if (poo === EARTH || !glyphById(poo)?.exclusive) return null;
  const place = pickOf(address, 'dhd', RING_SLOTS - 1);
  return place < 19 ? { ring: 'outer', before: place } : { ring: 'inner', before: place - 19 };
}
