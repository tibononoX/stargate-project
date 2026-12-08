// How strongly the gate's lights show on the world round it and on the gate itself (the owner's request, 2026-12-08): each a share of what
// its lamps give (lib/gateShine.ts). The game's numbers are LIGHTING_DEFAULTS, the owner's; the scene viewer's "Gate light" sliders
// (src/viewer/GateLightControls.tsx) change them live, for the page they are on alone, and save them as the game's (src/defaults).

import kept from '../defaults/gateLight.ts';
import { saved } from './saved.ts';

export type GateLighting = {
  /** On the land, the ramp, the DHD, the characters. */
  worldHorizon: number;
  worldKawoosh: number;
  worldChevrons: number;
  /** How much the event horizon's waves show in its light. */
  waves: number;
  /** On the gate's own stone. */
  selfHorizon: number;
  selfKawoosh: number;
  selfChevrons: number;
  /** How far a chevron's light goes, on the world and on the gate. */
  reach: number;
  /** The lit chevrons themselves: how bright their glass is, how much it blooms. */
  glass: number;
  bloom: number;
};

export const LIGHTING_DEFAULTS: GateLighting = saved({ worldHorizon: 1, worldKawoosh: 1, worldChevrons: 1, waves: 1, selfHorizon: 1, selfKawoosh: 1, selfChevrons: 0.35, reach: 1, glass: 1, bloom: 1 }, kept);

/** The sliders, in their groups: each from nothing to `max`. */
export const LIGHTING_SLIDERS: readonly { title: string; sliders: readonly { key: keyof GateLighting; label: string; max: number }[] }[] = [
  {
    title: 'On the world',
    sliders: [
      { key: 'worldHorizon', label: 'Event horizon, on the world', max: 3 },
      { key: 'waves', label: 'Its waves', max: 1.35 },
      { key: 'worldKawoosh', label: 'Kawoosh, on the world', max: 3 },
      { key: 'worldChevrons', label: 'Chevrons, on the world', max: 3 },
    ],
  },
  {
    title: 'On the gate itself',
    sliders: [
      { key: 'selfHorizon', label: 'Event horizon, on the gate', max: 3 },
      { key: 'selfKawoosh', label: 'Kawoosh, on the gate', max: 3 },
      { key: 'selfChevrons', label: 'Chevrons, on the gate', max: 3 },
    ],
  },
  {
    title: 'The chevrons',
    sliders: [
      { key: 'reach', label: 'How far their light goes', max: 3 },
      { key: 'glass', label: 'Their glass', max: 1.5 },
      { key: 'bloom', label: 'Their bloom', max: 3 },
    ],
  },
];

/** What a lamp gives where its light falls: the world, or the gate. */
export type LampShares = { horizon: number; kawoosh: number; chevrons: number; reach: number; waves: number };
export const onWorld = (l: GateLighting): LampShares => ({ horizon: l.worldHorizon, kawoosh: l.worldKawoosh, chevrons: l.worldChevrons, reach: l.reach, waves: l.waves });
export const onGate = (l: GateLighting): LampShares => ({ horizon: l.selfHorizon, kawoosh: l.selfKawoosh, chevrons: l.selfChevrons, reach: l.reach, waves: l.waves });

const ALL = LIGHTING_SLIDERS.flatMap((g) => g.sliders);

/** Kept or pasted choices as numbers the sliders can show: anything else left out. */
export function validLighting(v: unknown): Partial<GateLighting> {
  const from = (v && typeof v === 'object' ? v : {}) as Record<string, unknown>;
  return Object.fromEntries(ALL.flatMap(({ key, max }) => (typeof from[key] === 'number' && from[key] >= 0 && from[key] <= max ? [[key, from[key]]] : [])));
}

/** What was changed, a line each, to paste back. */
export function lightingLines(changed: Partial<GateLighting>): string {
  const lines = ALL.flatMap(({ key, label }) => (changed[key] === undefined || changed[key] === LIGHTING_DEFAULTS[key] ? [] : [`- ${label} (${key}): ${LIGHTING_DEFAULTS[key]} -> ${changed[key]}`]));
  return lines.length ? `Gate light (web/src/lib/gateLighting.ts):\n${lines.join('\n')}` : '';
}

let now = LIGHTING_DEFAULTS;
const told = new Set<() => void>();

export const lightingNow = () => now;
export function setLighting(changed: Partial<GateLighting>) {
  now = { ...LIGHTING_DEFAULTS, ...changed };
  for (const tell of told) tell();
}
export function onLighting(tell: () => void) {
  told.add(tell);
  return () => void told.delete(tell);
}
