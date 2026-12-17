import { GLYPHS, OWN_ORIGIN, glyphById, glyphByLetter, type GlyphId } from './glyphs.js';

/** Number of glyphs in an address, not counting the point of origin. */
export const ADDRESS_LENGTH = 6;

export type DialMode = 'earth' | 'dhd';

/** What the rules need to know about a planet. The server builds these from the `planet` table. */
export interface PlanetInfo {
  readonly id: number;
  /** Six glyph letters, as stored in the database (for example `"aBcDeF"`). */
  readonly address: string;
  /** Glyph id of the planet's point of origin. */
  readonly poo: GlyphId;
  readonly dialMode: DialMode;
  /** Whether the gate has an iris (Earth today). */
  readonly hasIris: boolean;
  /** A hidden world (server db/hidden.ts): never recognised before its whole address is in (`matchDestinations`). */
  readonly hidden?: boolean;
}

export type AddressProblem =
  | 'length'
  | 'unknown_glyph'
  | 'repeated_glyph'
  | 'exclusive_glyph'
  | 'unknown_poo'
  | 'exclusive_poo'
  | 'poo_in_address';

/**
 * Checks an address and its point of origin, as signup will. Earth's and Abydos's
 * points of origin are theirs alone: `allowExclusivePoo` lets the importer accept them.
 */
export function checkAddress(
  address: string,
  poo: GlyphId,
  options: { allowExclusivePoo?: boolean } = {},
): AddressProblem[] {
  const problems = new Set<AddressProblem>();
  const letters = [...address];
  if (letters.length !== ADDRESS_LENGTH) problems.add('length');
  const seen = new Set<string>();
  for (const letter of letters) {
    const glyph = glyphByLetter(letter);
    if (!glyph) problems.add('unknown_glyph');
    else if (glyph.exclusive) problems.add('exclusive_glyph');
    if (seen.has(letter)) problems.add('repeated_glyph');
    seen.add(letter);
  }
  const pooGlyph = glyphById(poo);
  if (!pooGlyph) problems.add('unknown_poo');
  else {
    if (pooGlyph.exclusive && poo !== OWN_ORIGIN && !options.allowExclusivePoo) problems.add('exclusive_poo');
    if (seen.has(pooGlyph.letter)) problems.add('poo_in_address');
  }
  return [...problems];
}

/** Glyph ids of an address's letters; unknown letters are dropped. */
export function addressGlyphs(address: string): GlyphId[] {
  const ids: GlyphId[] = [];
  for (const letter of address) {
    const glyph = glyphByLetter(letter);
    if (glyph) ids.push(glyph.id);
  }
  return ids;
}

/** Letters of a list of glyph ids, joined. */
export function glyphLetters(ids: readonly GlyphId[]): string {
  return ids.map((id) => glyphById(id)?.letter ?? '').join('');
}

/**
 * How `to` looks from `from`, in the address book:
 * - `self`: the current planet.
 * - `unreachable`: `to`'s address contains our point of origin, so it can't be dialled (the DHD refuses a
 *   glyph twice).
 * - `oneWay`: reachable, but our address contains `to`'s point of origin, so nobody can dial back.
 * - `twoWay`: reachable both ways.
 */
export type RouteKind = 'self' | 'unreachable' | 'oneWay' | 'twoWay';

export function routeKind(from: PlanetInfo, to: PlanetInfo): RouteKind {
  if (from.id === to.id) return 'self';
  if (to.address.includes(letterOf(from.poo))) return 'unreachable';
  if (from.address.includes(letterOf(to.poo))) return 'oneWay';
  return 'twoWay';
}

/** The seven glyph letters to press on `from`'s DHD to reach `to`, or `null` if it can't be dialled. */
export function dialSequence(from: PlanetInfo, to: PlanetInfo): string | null {
  const kind = routeKind(from, to);
  if (kind === 'self' || kind === 'unreachable') return null;
  return to.address + letterOf(from.poo);
}

/**
 * Planets, other than `fromId`, whose address contains the glyphs dialled so far, in that order and
 * side by side. Same rule as the old app (a substring match, not only a prefix), so a destination can be
 * recognised before its whole address is dialled. Never a hidden world: its address could then be guessed a few glyphs at a
 * time (the gate looks for it once the point of origin is in: gate.ts `checkLock`).
 */
export function matchDestinations(
  dialed: readonly GlyphId[],
  planets: Iterable<PlanetInfo>,
  fromId: number,
): PlanetInfo[] {
  const letters = glyphLetters(dialed);
  const matches: PlanetInfo[] = [];
  if (letters.length === 0) return matches;
  for (const planet of planets) {
    if (planet.id !== fromId && !planet.hidden && planet.address.includes(letters)) matches.push(planet);
  }
  return matches;
}

function letterOf(id: GlyphId): string {
  // An unknown id gives a character no address contains, so it never matches.
  return glyphById(id)?.letter ?? '\u0000';
}

/**
 * A planet's gate address and point of origin, from its seed (the owner's rule, 2026-12-05: a planet's seed is
 * final, and its address with it): six glyphs, all different, none of them one gate's own; its point of origin, its own (the owner,
 * 2026-12-17), so that every gate reaches it and it reaches every gate. Seeds are unique but two could draw the same six glyphs: while `taken` says another planet has the
 * address, the seed draws again (its next draw: the same seed and the same planets give the same address).
 */
export function seededAddress(seed: number, taken: (address: string) => boolean = () => false): { address: string; poo: GlyphId } {
  const pickable = GLYPHS.filter((g) => !g.exclusive);
  for (let attempt = 0; attempt < 1000; attempt++) {
    // mulberry32, salted by the attempt.
    let a = (Math.imul(seed | 0, 0x9e3779b1) ^ Math.imul(attempt + 307, 0x85ebca77)) >>> 0;
    const random = () => {
      a = (a + 0x6d2b79f5) >>> 0;
      let t = a;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
    const pool = [...pickable];
    const address = Array.from({ length: ADDRESS_LENGTH }, () => pool.splice(Math.floor(random() * pool.length), 1)[0]!.letter).join('');
    if (!taken(address)) return { address, poo: OWN_ORIGIN };
  }
  throw new Error('no free gate address for this seed');
}
