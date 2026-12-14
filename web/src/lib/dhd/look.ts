// What the DHD shows, from the gate's state (the same for everyone on the planet) and what this player picked: each
// key's light, the dome's, the light of the hour on it. Pure.
import type { GateState } from '@stargate/shared';
import type { CharacterLight } from '../character/glPerson.ts';
import type { Sunlight } from '../character/glShadow.ts';
import { landLight } from '../gateLight.ts';
import { dhdButton, redButtonClass, type DhdButton } from '../state.ts';
import type { DhdKey } from './layout.ts';
import { toHead, toWorld, type DhdPlace } from './place.ts';

type V3 = [number, number, number];
type V4 = [number, number, number, number];

/** The dome: dark; glowing low once the address is locked, to be pressed; lit from its press until the gate closes. */
export type DomeLight = 'dark' | 'armed' | 'lit';

export function domeOf(gate: GateState | null): DomeLight {
  if (!gate) return 'dark';
  if (gate.phase === 'sealing' || gate.phase === 'locked') return 'armed';
  return gate.phase === 'opening' || gate.phase === 'open' || gate.phase === 'closing' ? 'lit' : 'dark';
}

/**
 * The light on it, ways in the head's frame: the hour's and its shaded side's, the way to it; the open gate's and the way to that;
 * the air before it (its colour, how much); the sun's shadow of it on the ground (its way, colour and strength; 0: none); how dark the
 * ground is under it; our own gate's shadow, in which its own is no darker (`RingOver`; none: []).
 */
export type DhdLight = { light: V3; shade: V3; from: V3; horizon: V3; shine: V3; veil: V4; sun: V3; shadow: V4; under: number; ring: RingOver };
/** From the head's frame to the world's (its three axes, where it is), then how high the gate's middle is, whether its opening is filled. */
export type RingOver = readonly number[];

/** Over the player's left shoulder: until the one standing by the gate is there to say where the light comes from. */
const FROM: V3 = [-0.46, 0.83, 0.31];

/** The gate behind it, its light from a little above. */
const BEHIND: V3 = [0, 0.2425, -0.9701];

/**
 * The panel's light: the place's, as the gate's stone has it (lib/gateLight.ts landLight; the owner's rule: the DHD is lit as the rest is), from
 * where it falls on the one `standing` by the gate; `open`: the event horizon shines on it, as much as on that one.
 */
export function panelLight(stone: { r: number; g: number; b: number } | null, open: boolean, standing: DhdLight | null = null): DhdLight {
  const k = landLight(stone);
  const light = k.map(near) as V3;
  // (Until that one is there to say: more of it by night, as the eye gets used to the dark.)
  const shine = open ? 0.2 * (1 - 0.8 * ((k[0] + k[1] + k[2]) / 3)) : 0;
  return { light, shade: [light[0] * 0.62, light[1] * 0.63, light[2] * 0.68], from: standing?.from ?? FROM, horizon: standing?.horizon ?? [0.3 * shine, 0.6 * shine, 0.95 * shine], shine: BEHIND, veil: [0, 0, 0, 0], sun: FROM, shadow: [0, 0, 0, 0], under: 0.5, ring: [] };
}

const near = (v: number) => Math.round(v * 250) / 250;
const part = (v: number) => Math.min(1, Math.max(0, v));
/** The DHD standing by the gate, lit as the characters are (lib/character/light.ts) and casting its shadow as they do. */
export function standingLight(place: DhdPlace, lit: CharacterLight, sun: Sunlight | null, gate: { centre: number; filled: boolean } | null = null): DhdLight {
  const way = (v: readonly [number, number, number]) => toHead(place, v).map(near) as V3;
  const glow = lit.glows[0];
  return {
    // (Dark bronze by daylight: lighter than in the hand, or it is only a shape.)
    light: lit.light.map((c) => near(c * 1.3)) as V3,
    shade: lit.shade.map((c) => near(c * 1.2)) as V3,
    from: way(lit.from),
    // (In steps the eye hardly sees: it flickers. Stronger than on a person: the dark bronze shines, and mostly its far side is lit.)
    horizon: glow.color.map((c) => Math.round(c * 1.8 * 60) / 60) as V3,
    shine: way(glow.from),
    veil: lit.veil ? ([...lit.veil.color, lit.veil.amount].map(near) as V4) : [0, 0, 0, 0],
    sun: sun ? way(sun.from) : way(lit.from),
    shadow: sun ? ([...sun.color, sun.strength].map(near) as V4) : [0, 0, 0, 0],
    under: 0.34 * lit.under,
    ring: gate ? [...([[1, 0, 0], [0, 1, 0], [0, 0, 1]] as const).flatMap((v) => toHead(place, v)), ...toWorld(place, [0, 0, 0]), gate.centre, gate.filled ? 1 : 0] : [],
  };
}

/** All it shows: each key in the layout's order, the key held down and the one the keyboard is on (its place in it, or the dome). */
export type DhdLook = { keys: readonly DhdButton[]; dome: DomeLight; domeNext: boolean; down: number | 'dome' | null; over: number | 'dome' | null; light: DhdLight };

/** What is lit on its keys and its dome: what the gate has dialled, the next symbol of the address picked (`selected`, its whole sequence; '': none). */
export function lookOf(keys: readonly DhdKey[], gate: GateState | null, cameFrom: number | null, selected: string): Pick<DhdLook, 'keys' | 'dome' | 'domeNext'> {
  const dome = domeOf(gate);
  return { keys: keys.map((k) => dhdButton(k.glyph, gate, selected)), dome, domeNext: dome === 'armed' && redButtonClass(gate, cameFrom, selected).includes('next') };
}
