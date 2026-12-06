// Crossing the gate with the experimental character (the owner's request, 2026-12-06; docs/CHARACTER_PLAN.md): he walks
// into the open event horizon, which hides what of him is past it, and is taken through as a click on it does (the
// server's own rules: an incoming wormhole or a closed iris at the other end is the end of him); on the world he comes
// to, he walks out of its gate. Pure.
import type { Ack, CharacterState, GateState } from '@stargate/shared';
import { wormholeVisible } from '../gateGeometry.ts';
import { HORIZON } from '../eventHorizon.ts';
import { GROUND_LINE, RING_METRES } from '../mount.ts';
import type { Input } from './moves.ts';

/** What became of him: on another world, lost, or nothing (no wormhole after all: he comes back out). */
export type Crossed = 'travel' | 'lost' | 'back';
export function crossedOf(ack: Ack): Crossed {
  if (!ack.ok) return 'back';
  return ack.outcome === 'travel' ? 'travel' : ack.outcome === 'wrongWay' || ack.outcome === 'irisHit' ? 'lost' : 'back';
}

/**
 * The gate as he meets it: `filled`, its event horizon or its iris hides what is past it; `open`, he can step through;
 * `enter`, when he has. `shared`, in the game: the other players here are told of him (`say`, null: gone), as this
 * player on this planet (`as`: another connection or planet, and they are told again).
 */
export type CharacterGate = { filled: boolean; open: boolean; enter: () => Promise<Crossed>; shared?: { as: string; say: (state: CharacterState | null) => void } };

/** The game's gate: an iris stops him as it starts closing, as it does a click. */
export function characterGate(gate: GateState | null, enter: () => Promise<Crossed>): CharacterGate {
  const shut = gate?.iris?.closed === true;
  return { filled: wormholeVisible(gate) || shut, open: gate?.phase === 'open' && !shut, enter };
}

/**
 * The keys he walked into the gate with are still held as he comes out, and would turn him straight back into it: what
 * was asked then (`held`) counts for nothing until it is let go, or another way is asked. What is left of `held`.
 */
export function stillHeld(held: Input | null, asked: Input): Input | null {
  if (!held) return null;
  const [a, b] = [Math.hypot(held.x, held.z), Math.hypot(asked.x, asked.z)];
  return a > 0 && b > 0 && (held.x * asked.x + held.z * asked.z) / (a * b) > 0.5 ? held : null;
}

/** A point of him on the event horizon's disc (its own coordinates: lib/eventHorizon.ts), `up` m over the ground at the gate. */
export function onDisc(x: number, up: number): { x: number; y: number } {
  const unit = RING_METRES / 756;
  return { x: x / (HORIZON.r * unit), y: (up - (GROUND_LINE * 800 - HORIZON.cy) * unit) / (HORIZON.r * unit) };
}
