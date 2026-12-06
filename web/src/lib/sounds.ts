// Which sound plays when, as in the live app (services/audio.js and the components that call it). Pure:
// the AudioManager (audio.ts) plays what these return. Keys are paths under src/assets/sounds, without .mp3.
import type { CueName, GateState } from '@stargate/shared';
import { wormholeVisible } from './gateGeometry.ts';

export const LOOPS = {
  wormhole: 'stargate/wormholeLoop',
  sgcAlarm: 'alarms/sgc_alarm',
  offworldAlarm: 'alarms/sgc_offworld-alarm',
} as const;
export type LoopKey = (typeof LOOPS)[keyof typeof LOOPS];

export const CHAT_NOTIFICATION = 'ui/notif';

const chevron = (n: number | undefined) => Math.min(7, Math.max(1, Math.trunc(n ?? 1)));

/** The sound for a server cue. `travelWormhole` is one of the 7 teleport sounds the live app used: the one the server picked, the same for everyone (none picked: any). */
export function cueSound(name: CueName, n?: number, random: () => number = Math.random): string {
  switch (name) {
    case 'dhdInput':
      return `dhd/dhd_usual_${chevron(n)}`;
    case 'dhdChev':
      return `stargate/chev_usual_${chevron(n)}`;
    case 'dhdLock':
      return 'stargate/chev_usual_7';
    case 'dhdOpen':
      return 'dhd/dhd_usual_dial';
    case 'earthChev':
      return 'stargate/chev_lock1';
    case 'earthLock':
      return 'stargate/chev_usual_lock2';
    case 'earthLockFail':
      return 'stargate/chev_usual_lock_fail';
    case 'chevEnd':
      return 'stargate/chev_usual_end';
    case 'gateOpen':
      return 'stargate/gateOpen';
    case 'gateClose':
      return 'stargate/gateClose';
    case 'dialFail':
      return 'dhd/dhd_usual_fail';
    case 'irisOpen':
      return 'stargate/iris_open';
    case 'irisClose':
      return 'stargate/iris_close';
    case 'irisHit':
      return 'stargate/iris_hit';
    case 'travelWormhole':
      return `stargate/teleport_${n === undefined ? 1 + Math.min(6, Math.floor(random() * 7)) : chevron(n)}`;
    case 'death':
      return 'stargate/death';
    case 'startAutoDial':
      return 'ui/startAutoDial';
  }
}

/**
 * The looped sounds a gate wants. The wormhole hums while it shows. On a planet with the SGC alarm
 * (Earth): the dialling alarm while the SGC dials out, the offworld alarm while a gate dials in, until the
 * gate is back to idle. (The live app's offworld alarm also sounded on other planets, through an operator
 * precedence slip in `offworld || (offworldIncoming && earth)`; here it is the SGC's only.)
 */
export function loopsFor(gate: GateState | null, alarm: boolean): LoopKey[] {
  if (!gate) return [];
  const loops: LoopKey[] = [];
  if (wormholeVisible(gate)) loops.push(LOOPS.wormhole);
  if (alarm && gate.phase !== 'idle') {
    if (gate.direction === 'inbound') loops.push(LOOPS.offworldAlarm);
    else if (gate.direction === 'outbound' && (gate.dialed.length > 0 || gate.auto || gate.aborting)) loops.push(LOOPS.sgcAlarm);
  }
  return loops;
}

/** The ring roll sound: what's left of the current roll (the reset roll has its own sound), or null. */
export function ringRoll(gate: GateState | null, now: number): { key: string; durationMs: number; id: string } | null {
  if (!gate) return null;
  const { ring } = gate;
  const remaining = ring.startedAt + ring.durationMs - now;
  if (ring.durationMs <= 0 || remaining <= 0) return null;
  const reset = gate.phase === 'resetting' || gate.phase === 'failing';
  return {
    key: reset ? 'stargate/ringRollFail' : 'stargate/ringRoll',
    durationMs: remaining,
    id: `${gate.planetId}:${ring.startedAt}:${ring.to}`,
  };
}
