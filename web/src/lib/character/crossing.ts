// Crossing the gate with the experimental character (the owner's request, 2026-12-06; docs/CHARACTER_PLAN.md): he walks
// into the open event horizon, which hides what of him is past it, and is taken through as a click on it does (the
// server's own rules: an incoming wormhole or a closed iris at the other end is the end of him); on the world he comes
// to, he walks out of its gate, as far from its middle as he went in and as fast (the owner's request, 2026-12-07). Pure.
import type { Ack, CharacterState, GateState, OnHorizon, Pace } from '@stargate/shared';
import { wormholeVisible } from '../gateGeometry.ts';
import { HORIZON } from '../eventHorizon.ts';
import { GROUND_LINE, RING_METRES } from '../mount.ts';
import { RING_BACK, THROUGH, isBehind, surfaceAt, type Ground } from './ground.ts';
import { WALK, standing, type Input, type Mover, type Way } from './moves.ts';

/** What became of him: on another world, lost, or nothing (no wormhole after all: he comes back out). */
export type Crossed = 'travel' | 'lost' | 'back';
export function crossedOf(ack: Ack): Crossed {
  if (!ack.ok) return 'back';
  return ack.outcome === 'travel' ? 'travel' : ack.outcome === 'wrongWay' || ack.outcome === 'irisHit' ? 'lost' : 'back';
}

/**
 * The gate as he meets it: `filled`, its event horizon or its iris hides what is past it; `open`, he can step through;
 * `empty`, it is a bare ring he can walk through to what is behind it (not as a wormhole forms in it); `deadly`, its event
 * horizon is there, and kills whoever walks into its back (the owner's rule, 2026-12-07), an iris in front of it or not; `bursts`, its wormhole is
 * forming;
 * `enter`, when he has (`how`: into its back, and where; or caught in the vortex as it opens, which kills too: lib/vortex.ts). `shared`, in the game: the other players here are told of him (`say`, null: gone), as this
 * player on this planet (`as`: another connection or planet, and they are told again), and of his steps into the event
 * horizon and out of it (`touch`).
 */
export type CharacterGate = { filled: boolean; open: boolean; empty: boolean; deadly: boolean; bursts: boolean; enter: (how?: OnHorizon | 'vortex') => Promise<Crossed>; shared?: { as: string; say: (state: CharacterState | null) => void; touch: (way: 'in' | 'out', at: OnHorizon) => void } };

/** How he went in: how far to the right of the gate's middle and over its floor, m, his speed (m/s, `ahead` into it), his pace. */
export type Entry = { x: number; over: number; vx: number; vy: number; ahead: number; pace: Pace };
export function entryOf(m: Mover, before: Mover, g: Ground, pace: Pace): Entry {
  // (As fast as he was: past it, the gate has stopped him.)
  return { x: m.x, over: m.grounded ? 0 : Math.max(0, m.y - surfaceAt(g, m.x, m.z, m.y + 0.05)), vx: m.vx, vy: m.grounded ? 0 : m.vy, ahead: -before.vz, pace };
}
/**
 * Him just past the event horizon, on his way out: at the same place of it, so on the other side of its middle (he went in
 * with his back to the viewer, and comes out facing), as high if he jumped in, and as fast. None known (a click on the
 * event horizon): at its middle, walking.
 */
export function comingOut(entry: Entry | null, g: Ground): Mover {
  const x = entry ? 0 - entry.x : 0;
  const m = standing({ x, y: surfaceAt(g, x, THROUGH), z: THROUGH });
  if (!entry) return { ...m, vz: WALK };
  const air = entry.over > 0;
  return { ...m, y: m.y + entry.over, vx: 0 - entry.vx, vy: air ? entry.vy : 0, vz: Math.max(WALK, entry.ahead), grounded: !air, off: air ? 1 : 0 };
}

/** The game's gate: an iris stops him as it starts closing, as it does a click. */
export function characterGate(gate: GateState | null, enter: CharacterGate['enter']): CharacterGate {
  const shut = gate?.iris?.closed === true;
  const filled = wormholeVisible(gate) || shut;
  return { filled, open: gate?.phase === 'open' && !shut, empty: !!gate && !filled && gate.phase !== 'opening', deadly: gate?.phase === 'open', bursts: gate?.phase === 'opening' && !shut, enter };
}
/** How far to each side of its middle he meets the event horizon's back, m (from the floor beside Earth's deck, head first): further, the ring's stone. */
const BACK = 1.75;
/** Whether he walks into the event horizon's back: up against it, and on towards the viewer. */
export const intoItsBack = (m: Mover, asked: Input) => isBehind(m) && m.z > RING_BACK - 0.02 && Math.abs(m.x) <= BACK && asked.z > 0.2;
export const wayOf = (gate: CharacterGate): Way => gate.open || (gate.empty ? 'empty' : false);

/**
 * The keys he walked into the gate with are still held as he comes out, and would turn him straight back into it: what
 * was asked then (`held`) counts for nothing until it is let go, or another way is asked. What is left of `held`.
 */
export function stillHeld(held: Input | null, asked: Input): Input | null {
  if (!held) return null;
  const [a, b] = [Math.hypot(held.x, held.z), Math.hypot(asked.x, asked.z)];
  return a > 0 && b > 0 && (held.x * asked.x + held.z * asked.z) / (a * b) > 0.5 ? held : null;
}

/** A point of him on the event horizon's disc (its own coordinates: lib/eventHorizon.ts), `up` m over the ground at the gate; `raised`: how much higher that stands. */
export function onDisc(x: number, up: number, raised = 0): { x: number; y: number } {
  const unit = RING_METRES / 756;
  return { x: x / (HORIZON.r * unit), y: (up - ((GROUND_LINE + raised) * 800 - HORIZON.cy) * unit) / (HORIZON.r * unit) };
}
