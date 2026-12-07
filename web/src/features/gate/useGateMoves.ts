// What the gate shows and how it moves, the same for the art's gate (GateArt.tsx, useGlGate.ts) and our own (GateModel.tsx): from the server's
// gate state and clock, or as shown by hand (the scene viewer's, the editor's); a gate played by a tool in the server's place (`Played`).
import { ringAngleAt, type DialMode, type GateState } from '@stargate/shared';
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { animating, lockChevron } from '../../lib/gateGeometry.ts';
import { IRIS, LOCK, RING_EASE, Tween, linear } from '../../lib/gateMotion.ts';
import type { GatePose } from '../../lib/glGate.ts';
import { irisOver } from '../../lib/horizonGlow.ts';
import { currentPlanet, serverNow, useStore } from '../../lib/store.ts';
import { useWormhole, type Wormhole } from './useWormhole.ts';

/** A gate a tool plays itself, on the server's clock. */
export type Played = { gate: GateState; dialMode: DialMode };
/** A state shown by hand: lit chevrons, the lock chevron, open (it opens and closes as it changes). */
export type Shown = { chevrons: number; lock: boolean; open: boolean };

export type GateMoves = {
  /** The ring's way: to this angle, in so long. */
  ring: { angle: number; durationMs: number };
  /** Lit chevrons (of eight), the lock chevron lit, pulled in. */
  lit: number;
  lockLit: boolean;
  locking: boolean;
  wormhole: Wormhole | null;
  irisClosed: boolean;
};

/** `still`: at rest, not the planet's. */
export function useGateMoves(still: boolean, show: Shown | null, played: Played | null): GateMoves {
  const live = useStore((s) => s.world.gate);
  const planet = useStore(currentPlanet);
  const gate = played ? played.gate : still ? null : live;
  const now = useServerClock(gate);
  const ring = useRingTransition(gate);
  const lock = lockChevron(gate, (played ? played.dialMode : planet?.dialMode) ?? 'dhd', now);
  const wormhole = useWormhole(gate, show ? show.open : null, now);
  // (Shown by hand, its chevrons stay lit until the wormhole has closed, as a real gate's do.)
  const shutting = show && !show.open && wormhole !== null;
  const irisClosed = gate?.iris?.closed === true;
  // The iris in front of the event horizon keeps its light in (lib/horizonGlow.ts).
  const irisOf = useRef<number | null>(null);
  const whose = played ? played.gate.planetId : (planet?.id ?? null);
  const own = still && !played;
  useEffect(() => {
    // (A preview's gate has none, and says nothing of the game's.)
    if (own) return;
    irisOver(irisClosed, irisOf.current !== whose);
    irisOf.current = whose;
  }, [own, irisClosed, whose]);
  return {
    ring,
    lit: shutting ? 7 : show ? show.chevrons : (gate?.chevrons ?? 0),
    lockLit: shutting || (show ? show.lock : lock.lit),
    locking: show ? false : lock.locking,
    wormhole,
    irisClosed,
  };
}

type Motion = { ring: Tween; lockTop: Tween; lockBottom: Tween; nineTop: Tween; nineBottom: Tween; iris: Tween };

/** The moving parts, as the art's CSS transitions move them (each starts where the art's would: when React sets it). */
export function useGateMotion(shown: Pick<GateMoves, 'ring' | 'locking' | 'lockLit' | 'irisClosed'>): Motion {
  const motion = useRef<Motion | null>(null);
  if (!motion.current) {
    const down = (to: number) => new Tween(shown.locking ? to : 0);
    motion.current = { ring: new Tween(shown.ring.angle), lockTop: down(LOCK.top), lockBottom: down(LOCK.bottom), nineTop: down(LOCK.top), nineBottom: down(LOCK.bottom), iris: new Tween(shown.irisClosed ? IRIS.closed : 0) };
  }
  const m = motion.current;
  useLayoutEffect(() => {
    m.ring.set(shown.ring.angle, performance.now(), shown.ring.durationMs, RING_EASE);
  }, [shown.ring.angle, shown.ring.durationMs]);
  useLayoutEffect(() => {
    const now = performance.now();
    m.lockTop.set(shown.locking ? LOCK.top : 0, now, LOCK.ms, linear);
    m.lockBottom.set(shown.locking ? LOCK.bottom : 0, now, LOCK.ms, linear);
    // The lit lock chevron is only in the art while lit: it comes in already where it is to be.
    const ms = shown.lockLit ? LOCK.litMs : 0;
    m.nineTop.set(shown.locking ? LOCK.top : 0, now, ms, linear);
    m.nineBottom.set(shown.locking ? LOCK.bottom : 0, now, ms, linear);
  }, [shown.locking, shown.lockLit]);
  useLayoutEffect(() => {
    m.iris.set(shown.irisClosed ? IRIS.closed : 0, performance.now(), IRIS.ms, IRIS.ease);
  }, [shown.irisClosed]);
  return m;
}

/** Where they are at `now` (performance.now()'s time). */
export const motionAt = (m: Motion, now: number): Pick<GatePose, keyof Motion> => ({
  ring: m.ring.value(now),
  lockTop: m.lockTop.value(now),
  lockBottom: m.lockBottom.value(now),
  nineTop: m.nineTop.value(now),
  nineBottom: m.nineBottom.value(now),
  iris: m.iris.value(now),
});

/** Re-renders while a timed step runs, so the lock chevron follows the server's timings. */
function useServerClock(gate: GateState | null): number {
  const [now, setNow] = useState(serverNow);
  useEffect(() => {
    setNow(serverNow());
    if (!animating(gate, serverNow())) return;
    const timer = setInterval(() => {
      const t = serverNow();
      setNow(t);
      if (!animating(gate, t)) clearInterval(timer);
    }, 50);
    return () => clearInterval(timer);
  }, [gate]);
  return now;
}

/**
 * The ring turns with a CSS transition, as in the live app. A new roll starts from where the ring is now
 * and lasts what's left of it, so a player who arrives mid-roll sees it finish on time.
 */
function useRingTransition(gate: GateState | null): { angle: number; durationMs: number } {
  const [state, setState] = useState(() => {
    if (!gate) return { angle: 0, durationMs: 0 };
    return { angle: ringAngleAt(gate.ring, serverNow()), durationMs: 0 };
  });
  const last = useRef<GateState['ring'] | null>(null);
  useLayoutEffect(() => {
    if (!gate || last.current === gate.ring) return;
    last.current = gate.ring;
    const remaining = gate.ring.startedAt + gate.ring.durationMs - serverNow();
    if (remaining <= 0) {
      setState({ angle: gate.ring.to, durationMs: 0 });
      return;
    }
    // First show where the ring is, then let the transition run to the target on the next frame.
    setState({ angle: ringAngleAt(gate.ring, serverNow()), durationMs: 0 });
    // Not an animation: one frame's wait (the ring's transition moves on the game clock, lib/frameClock.ts).
    const frame = requestAnimationFrame(() => setState({ angle: gate.ring.to, durationMs: remaining }));
    return () => cancelAnimationFrame(frame);
  }, [gate]);
  return state;
}
