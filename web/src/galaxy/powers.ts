// Who holds what part of the galaxy, era by era (the owner's request, 2026-12-07: "powerplay"; shared loreFactions.ts; the galaxy
// explorer's, /galaxyexplorer). A power's space is round its home and the worlds it holds, as far as it is strong; where two
// meet, it goes to the one nearer for its strength. Beyond them all, nobody's. Pure.
import { LORE_FACTIONS, LORE_HELD, seededRandom, type LoreFactionId } from '@stargate/shared';
import { HOMES, type CanonWorld } from '../lib/galaxy/atlas.ts';

export const POWERS = Object.keys(LORE_FACTIONS) as LoreFactionId[];

/** Each power's colour: neighbours in the galaxy look unlike each other. */
export const POWER_COLOURS: Readonly<Record<LoreFactionId, string>> = {
  ra: '#ffc93c',
  apophis: '#58c26a',
  heruur: '#4f9dff',
  cronus: '#c86bff',
  sokar: '#e8442e',
  yu: '#e0566f',
  baal: '#8f7bff',
  anubis: '#9aa3ad',
  nirrti: '#ff8fc7',
  ares: '#d98a4a',
  moloc: '#ff7043',
  morrigan: '#2fbf9f',
  svarog: '#ffab5e',
  olokun: '#3fb6d9',
  kali: '#d4624a',
  bastet: '#d9c27a',
  camulus: '#7fae3f',
  amaterasu: '#ff9aa2',
  goauld: '#b58a5a',
  replicators: '#cfd8e3',
  jaffa: '#e5a93a',
  haktyl: '#e58ad6',
  sodan: '#5fd0c0',
  lucian: '#3fa7a0',
  ori: '#ff5a1f',
  asgard: '#a8d8ff',
  tokra: '#6f8cff',
  aschen: '#c9b8a0',
  tollan: '#b7e36b',
  nox: '#86e08a',
  hebridan: '#62c7e8',
  tauri: '#ffffff',
};

type Anchor = { x: number; y: number; reach: number };
export type Power = { id: LoreFactionId; anchors: Anchor[] };

/** The powers there are in an era, with where they hold from, and how far. */
export function powersIn(era: number, worlds: readonly CanonWorld[]): Power[] {
  return POWERS.flatMap((id) => {
    const power = LORE_FACTIONS[id].power[era]!;
    if (power === 0) return [];
    const home = HOMES[id];
    const anchors: Anchor[] = worlds.filter((w) => LORE_HELD[w.name]?.[era] === id).map((w) => ({ x: w.at[0], y: w.at[1], reach: 700 + 260 * power }));
    if (home) anchors.unshift({ x: home[0], y: home[1], reach: 4100 * Math.sqrt(power) });
    return anchors.length > 0 ? [{ id, anchors }] : [];
  });
}

/** Borders that wander a little, as a coast does: smooth noise, the same for every era. */
const random = seededRandom(1, 214);
const WAVES = Array.from({ length: 8 }, (_, i) => ({ x: ((random() - 0.5) * 2) / (3200 + i * 700), y: ((random() - 0.5) * 2) / (3200 + i * 700), at: random() * 7 }));
const wander = (x: number, y: number, from: number) => WAVES.slice(from, from + 4).reduce((sum, w) => sum + Math.sin(x * w.x * 2 + y * w.y * 2 + w.at), 0) * 420;

/** Whose space a place is in (seen from above), or null. */
export function holderAt(powers: readonly Power[], x: number, y: number): LoreFactionId | null {
  const [px, py] = [x + wander(x, y, 0), y + wander(x, y, 4)];
  let best = 1;
  let holder: LoreFactionId | null = null;
  for (const { id, anchors } of powers)
    for (const a of anchors) {
      const near = Math.hypot(px - a.x, py - a.y) / a.reach;
      if (near < best) {
        best = near;
        holder = id;
      }
    }
  return holder;
}

/** The galaxy's plane as squares, each with its holder (an index in `POWERS`, -1: nobody): `cells` a side, over `wide` light years. */
export function territory(powers: readonly Power[], cells: number, wide: number, edge: number): Int8Array {
  const map = new Int8Array(cells * cells).fill(-1);
  for (let j = 0; j < cells; j++)
    for (let i = 0; i < cells; i++) {
      const [x, y] = [((j + 0.5) / cells - 0.5) * wide, ((i + 0.5) / cells - 0.5) * wide];
      if (Math.hypot(x, y) > edge) continue;
      const id = holderAt(powers, x, y);
      if (id) map[j * cells + i] = POWERS.indexOf(id);
    }
  return map;
}
