// What the player must know, told as it comes (the owner's request, 2026-12-08, in place of the live app's big capitals over the gate): a gate
// dialling in, its wormhole, ours, a dialling stopped; the connection lost, an account without a planet. One at a time. A slim strip over the gate says it, then the line in the corner (features/GateAlert.tsx,
// features/Dhd.tsx `whereabouts`). Pure, tested.
import type { GateState } from '@stargate/shared';
import type { Planet } from './api.ts';

/**
 * `key`: one thing that happens, from its start to its end; `text`: what, for the strip and the corner, `short`: for a phone's corner; `note`: what
 * one can do; `chevrons`: how many of the seven the far gate has locked; `stays`: the strip stays up as long as it lasts, `once`: it comes up once a visit; `action`: what its link says.
 */
export type GateAlert = { key: string; tone: 'incoming' | 'open' | 'abort' | 'link' | 'todo'; text: string; short: string; note?: string; chevrons?: number; stays: boolean; once?: boolean; action?: string };

/** How long the strip stays up once it has said something that lasts, ms. */
export const STRIP_FOR = 6000;

/** `touch`: a phone's player taps. */
export function gateAlert(gate: GateState | null, planets: readonly Planet[], touch = false): GateAlert | null {
  if (!gate) return null;
  if (gate.aborting) return { key: 'abort', tone: 'abort', text: 'Dialling aborted', short: 'Aborted', stays: true };
  if (gate.direction === 'inbound') {
    const incoming = { tone: 'incoming', text: 'Incoming wormhole', short: 'Incoming' } as const;
    if (gate.phase === 'open') return { ...incoming, key: 'in', note: "One way: you can't enter", stays: false };
    if (gate.phase === 'idle' || gate.phase === 'closing' || gate.phase === 'failing' || gate.phase === 'resetting') return null;
    // (The seventh, the lock, once a link holds.)
    const linked = gate.phase === 'locked' || gate.phase === 'opening';
    return { ...incoming, key: 'dialling in', chevrons: linked ? 7 : Math.min(6, gate.chevrons), stays: true };
  }
  if (gate.direction === 'outbound' && gate.phase === 'open' && gate.peer !== null) {
    const to = planets.find((p) => p.id === gate.peer)?.name ?? 'an unknown planet';
    return { key: `out ${gate.peer}`, tone: 'open', text: `Wormhole to ${to}`, short: `To ${to}`, note: gate.iris?.closed ? 'The iris is shut' : `${touch ? 'Tap' : 'Click'} the gate to travel`, stays: false };
  }
  return null;
}

/** What is told now: the connection first, then the gate, then an account whose planet is still to make (`homeless`). */
export function pageAlert(connection: 'connecting' | 'online' | 'offline', gate: GateAlert | null, homeless: boolean): GateAlert | null {
  if (connection === 'connecting') return { key: 'connecting', tone: 'link', text: 'Connecting', short: 'Connecting', stays: true };
  if (connection === 'offline') return { key: 'offline', tone: 'link', text: 'Connection lost', short: 'Offline', note: 'Trying again', stays: true };
  return gate ?? (homeless ? { key: 'homeless', tone: 'todo', text: 'Your account has no planet yet', short: 'No planet', action: 'Create it', stays: false, once: true } : null);
}

/** How strong the SGC's warning light is (lib/glWarning.ts): while its offworld alarm sounds (lib/sounds.ts `loopsFor`), low once the wormhole itself lights the room. */
export const warningOf = (gate: GateState | null): number => (gate?.direction !== 'inbound' || gate.phase === 'idle' ? 0 : gate.phase === 'opening' || gate.phase === 'open' || gate.phase === 'closing' ? 0.3 : 1);
