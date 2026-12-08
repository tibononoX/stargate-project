// The gate's light on the SGC's gate room (lib/glRoom.ts): a layer of the scene's canvas behind Earth's gate.
import { useRef, type RefObject } from 'react';
import type { Spill } from '../lib/gateSpill.ts';
import { RoomRenderer } from '../lib/glRoom.ts';
import { serverNow } from '../lib/store.ts';
import { useGlCanvas } from './useGlCanvas.ts';

/** `warned`: its warning light is on (./SgcWarning.tsx); `flicker`: how bright the event horizon is now, 0 to 1, read at each beat. */
export function GateRoom({ view, spill, warned, flicker, onLost }: { view: { width: number; height: number }; spill: Spill | null; warned: boolean; flicker: RefObject<number>; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  useGlCanvas(holder, RoomRenderer.create, (r, now) => r.draw(view, spill, warned, flicker.current, serverNow(), now), 'gate room light', onLost);
  return <div ref={holder} className="scene-layer scene-gate-room" aria-hidden="true" />;
}
