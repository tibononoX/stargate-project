// What the DHD shows, from the gate's state (the same for everyone on the planet) and what this player picked: each
// key's light, the dome's, the light of the hour on it. Pure.
import type { GateState } from '@stargate/shared';
import { gateShade } from '../gateLight.ts';
import type { DhdButton } from '../state.ts';

type V3 = [number, number, number];

/** The dome: dark; glowing low once the address is locked, to be pressed; lit from its press until the gate closes. */
export type DomeLight = 'dark' | 'armed' | 'lit';

export function domeOf(gate: GateState | null): DomeLight {
  if (!gate) return 'dark';
  if (gate.phase === 'sealing' || gate.phase === 'locked') return 'armed';
  return gate.phase === 'opening' || gate.phase === 'open' || gate.phase === 'closing' ? 'lit' : 'dark';
}

/** The light on it: the hour's and its shaded side's, the way to it, the open gate's from behind. */
export type DhdLight = { light: V3; shade: V3; from: V3; horizon: V3 };

/** The panel is read at night too: at least this much light on it. */
const LEAST = 0.62;
/** Over the player's left shoulder. */
const FROM: V3 = [-0.46, 0.83, 0.31];

/** The panel's light, as the gate's stone has it (lib/gateLight.ts gateShade), never too dark to read; `open`: the event horizon shines on it. */
export function panelLight(stone: { r: number; g: number; b: number } | null, open: boolean): DhdLight {
  const k = gateShade(stone) ?? [1, 1, 1];
  const light = k.map((c) => Math.round((LEAST + (1 - LEAST) * c) * 250) / 250) as V3;
  // By night the gate's light shows more.
  const dark = 1 - (k[0] + k[1] + k[2]) / 3;
  const shine = open ? 0.5 + 0.5 * Math.min(1, Math.max(0, dark)) : 0;
  return { light, shade: [light[0] * 0.62, light[1] * 0.63, light[2] * 0.68], from: FROM, horizon: [0.3 * shine, 0.6 * shine, 0.95 * shine] };
}

/** All it shows: each key in the layout's order, the key held down and the one pointed at (its place in it, or the dome). */
export type DhdLook = { keys: readonly DhdButton[]; dome: DomeLight; domeNext: boolean; down: number | 'dome' | null; over: number | 'dome' | null; light: DhdLight };
