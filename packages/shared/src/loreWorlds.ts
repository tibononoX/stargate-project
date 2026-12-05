// The canon worlds (lore.ts) as the game shows them (the owner's choices of 2026-12-05): the Milky Way's, Earth aside
// (the game's own home, built in). Their gate addresses as the game takes them: canon wherever it can be dialled; a
// repeated glyph, or Earth's or Abydos's glyph, changed for one drawn from the world's seed; a point of origin that
// sat in its own address moved; an address two worlds share kept by the first, the others' drawn from their seeds as a
// player's planet's are (address.ts seededAddress), as are the addresses canon never shows. A world with no canon point
// of origin takes the glyph that blocks the fewest routes to the others. Also what canon builds on them (kept for the
// civilisation layer to come: docs/LORE_PLANETS.md), and the one world whose gate is gone. Pure.
import { ADDRESS_LENGTH, checkAddress, seededAddress } from './address.js';
import { seededRandom } from './environment.js';
import { GLYPHS, glyphById, glyphByLetter, type GlyphId } from './glyphs.js';
import { LORE_PLANETS, type LorePlanet } from './lore.js';

/** Whether the game shows a canon world: the Milky Way's (the other galaxies later), Earth aside. */
export const LORE_SHOWN = (world: Pick<LorePlanet, 'galaxy' | 'name'>) => world.galaxy === 'milky-way' && world.name !== 'Earth';

/** The canon worlds the game shows. */
export const LORE_WORLDS: readonly LorePlanet[] = LORE_PLANETS.filter(LORE_SHOWN);

/**
 * Worlds listed in the address book whose gate is gone, and why (the owner's choice, 2026-12-05: the worlds canon
 * destroys, and one whose gate was broken): dialling them fails.
 */
export const LORE_GONE: Readonly<Record<string, string>> = {
  Abydos: 'Destroyed by Anubis; Oma Desala had its people ascend first.',
  'Icarus planet': "Blown apart by its own naquadria core when Icarus Base was attacked as it dialled the gate's ninth chevron.",
  Kallana: 'Crushed into a singularity to power the Ori Supergate.',
  'P3X-116': "Its gate lies split in two, struck by a crashing Al'kesh.",
  'P3Y-229': 'Collapsed into a singularity to power the second Ori Supergate.',
  'PGG-002': 'Consumed by a black hole to power an Ori Supergate.',
  Tollana: 'Destroyed by Anubis, the Tollan with it.',
  Vorash: "Its star was made to go supernova by the Tok'ra, to wipe out Apophis's fleet: the world went with it.",
};

/** What the game says of a canon world: its description (lore.ts notes, in our own words), or null. */
export function loreAbout(name: string | null): string | null {
  if (name === null) return null;
  return LORE_PLANETS.find((w) => w.name === name)?.notes ?? null;
}

/** Of the worlds sharing a canon address, the one that keeps it (the owner's choice: the best known). */
export const LORE_KEEPERS: Readonly<Record<string, string>> = { aGOfLd: 'Abydos', cHRVDY: 'Altair', UMZQEk: 'Hanka' };

/** Abydos's point of origin is its own glyph, the game's 40: the only one allowed an exclusive glyph. */
const EXCLUSIVE_POO_OK = new Set(['Abydos']);

/** A canon address as the game can dial it, or null when it can't be kept (shared and not the keeper's). */
function canonAddress(world: LorePlanet, seed: number): string | null {
  const address = world.address;
  if (!address) return null;
  if (world.problems.includes('duplicate_address') && LORE_KEEPERS[address] !== world.name) return null;
  // A repeated glyph (the second one) or Earth's or Abydos's glyph: one drawn from the seed in its place, among the
  // glyphs the address doesn't have.
  const random = seededRandom(seed, 171);
  const letters = [...address];
  for (let i = 0; i < letters.length; i++) {
    const glyph = glyphByLetter(letters[i]!);
    const repeated = letters.indexOf(letters[i]!) < i;
    if (!glyph || glyph.exclusive || repeated) {
      const free = GLYPHS.filter((g) => !g.exclusive && !letters.includes(g.letter));
      letters[i] = free[Math.floor(random() * free.length)]!.letter;
    }
  }
  return letters.join('');
}

/** How many of the canon addresses kept hold each glyph: a point of origin there makes those worlds unreachable. */
const KEPT = LORE_WORLDS.map((w) => canonAddress(w, 0)).filter((a): a is string => a !== null);
const blocks = (letter: string) => KEPT.filter((a) => a.includes(letter)).length;

/**
 * The point of origin for a world canon gives none (or one inside its own address): of the glyphs not in its address,
 * one of those in the fewest canon addresses, the seed choosing among them.
 */
export function quietPoo(address: string, seed: number): GlyphId {
  const free = GLYPHS.filter((g) => !g.exclusive && !address.includes(g.letter));
  const least = Math.min(...free.map((g) => blocks(g.letter)));
  const quiet = free.filter((g) => blocks(g.letter) === least);
  return quiet[Math.floor(seededRandom(seed, 172)() * quiet.length)]!.id;
}

/**
 * A canon world's gate address and point of origin, and whether the address is canon's (perhaps with a glyph changed):
 * else drawn from its seed, `taken` saying which addresses other planets have.
 */
export function loreAddress(world: LorePlanet, seed: number, taken: (address: string) => boolean = () => false): { address: string; poo: GlyphId; canon: boolean } {
  const address = canonAddress(world, seed);
  if (address && address.length === ADDRESS_LENGTH && !taken(address)) {
    const canonPoo = world.poo !== null && glyphById(world.poo) ? world.poo : null;
    const poo = canonPoo !== null && checkAddress(address, canonPoo, { allowExclusivePoo: EXCLUSIVE_POO_OK.has(world.name) }).length === 0 ? canonPoo : quietPoo(address, seed);
    return { address, poo, canon: true };
  }
  const seeded = seededAddress(seed, taken);
  return { ...seeded, canon: false };
}

/**
 * What canon builds on a world, for the civilisation layer to come (the owner's request, 2026-12-05: kept, not drawn
 * yet): a city or town, a village, a base (a Goa'uld fortress, a mine, an outpost, an SGC site), a temple or palace,
 * ruins; `indoors` where the gate itself stands inside a building.
 */
export type LoreBuilt = { kind: 'city' | 'village' | 'base' | 'temple' | 'ruins'; indoors?: true };

export const LORE_BUILT: Readonly<Record<string, LoreBuilt>> = {
  '865': { kind: 'village' },
  Abydos: { kind: 'city' },
  'Alpha Site': { kind: 'base' },
  Altair: { kind: 'base' },
  "Apophis's training camp": { kind: 'base' },
  Argos: { kind: 'city' },
  "Arkad's planet": { kind: 'base' },
  "Arkhan's planet": { kind: 'village' },
  "Baal's outpost": { kind: 'base' },
  'BP6-3Q1': { kind: 'ruins' },
  "Burrock's homeworld": { kind: 'city' },
  'Cal Mah': { kind: 'village' },
  Cartego: { kind: 'village' },
  Castiana: { kind: 'ruins' },
  Cimmeria: { kind: 'village' },
  Dakara: { kind: 'temple' },
  Delmak: { kind: 'base' },
  Edora: { kind: 'village' },
  Erebus: { kind: 'base' },
  Euronda: { kind: 'base', indoors: true },
  Galar: { kind: 'city' },
  "Hak'tyl (I)": { kind: 'village' },
  "Hak'tyl (III)": { kind: 'village' },
  "Hathor's planet": { kind: 'base' },
  Hebridan: { kind: 'city' },
  Heliopolis: { kind: 'ruins' },
  'Icarus planet': { kind: 'base' },
  "K'Tau": { kind: 'village' },
  Kheb: { kind: 'temple' },
  "Khonsu's planet": { kind: 'base' },
  Langara: { kind: 'city' },
  Latona: { kind: 'ruins' },
  "Lizan's planet": { kind: 'base' },
  Madrona: { kind: 'village' },
  "Martin's homeworld": { kind: 'ruins' },
  'Medieval Christian planet': { kind: 'village' },
  Nassya: { kind: 'village' },
  Orban: { kind: 'city' },
  'P2C-257': { kind: 'base' },
  'P2M-903': { kind: 'base' },
  'P2X-338': { kind: 'temple' },
  'P2X-416': { kind: 'village' },
  'P2X-885': { kind: 'village' },
  'P2X-887': { kind: 'base' },
  'P3L-997': { kind: 'ruins' },
  'P3R-118': { kind: 'base' },
  'P3R-233': { kind: 'ruins' },
  'P3R-272': { kind: 'ruins', indoors: true },
  'P3R-636': { kind: 'base' },
  'P3S-452': { kind: 'base' },
  'P3X-367': { kind: 'village' },
  'P3X-439': { kind: 'ruins' },
  'P3X-584': { kind: 'base' },
  'P3X-666': { kind: 'ruins' },
  'P3X-775': { kind: 'city' },
  'P4A-771': { kind: 'base' },
  'P4M-328': { kind: 'city' },
  'P4S-237': { kind: 'base' },
  'P4X-347': { kind: 'ruins' },
  'P4X-650': { kind: 'base' },
  'P4X-884': { kind: 'base' },
  'P5C-353': { kind: 'ruins' },
  'P5S-117': { kind: 'base' },
  'P7S-441': { kind: 'base' },
  'P7X-377': { kind: 'temple' },
  'P8X-412': { kind: 'base' },
  'P9X-391': { kind: 'ruins' },
  Pangar: { kind: 'city' },
  'Planet of Camelot': { kind: 'ruins' },
  'Planet of the Linvers': { kind: 'ruins' },
  'Planet of the water lifeforms': { kind: 'ruins' },
  Praxeon: { kind: 'base' },
  Proclarush: { kind: 'ruins' },
  'PXY-887': { kind: 'village' },
  "Reese's homeworld": { kind: 'ruins' },
  Revanna: { kind: 'base' },
  'Rogue N.I.D. planet': { kind: 'ruins' },
  Sahal: { kind: 'ruins' },
  Sartorus: { kind: 'village' },
  'Shavadai homeworld': { kind: 'village' },
  Tagrea: { kind: 'city' },
  Tartarus: { kind: 'base' },
  Tegalus: { kind: 'city' },
  "Tok'ra homeworld": { kind: 'city' },
  Tollana: { kind: 'city' },
  'Utopian planet': { kind: 'ruins' },
  Vagonbrei: { kind: 'village' },
  Velona: { kind: 'ruins' },
  'Vis Uban': { kind: 'ruins' },
  Volia: { kind: 'city' },
  Vorash: { kind: 'base' },
  Vyus: { kind: 'city' },
  "Yu's homeworld": { kind: 'temple' },
};

/**
 * What a canon world's sky must show beyond its land and air (loreFit.ts): a black hole for its sun, or a world
 * tidally locked with its gate on its night side (the owner's choices of 2026-12-05).
 */
export const LORE_SKIES: Readonly<Record<string, { star?: 'black hole'; locked?: 'night' }>> = {
  'P3W-451': { star: 'black hole' },
  'Land of Light': { locked: 'night' },
};
