// The SGC's ramp in front of Earth's gate (lib/sgcRamp.ts; the owner's request, 2026-12-06): a layer of the scene's
// canvas, over the gate's (WebGL2 only: without the graphics card, the gate stands alone as before), lit by the gate's
// chevrons; a second one over it, the event horizon's light on it, added as light (docs/CHARACTER_PLAN.md phase 3).
import { useMemo, useRef, type RefObject } from 'react';
import { eyeOf } from '../lib/character/ground.ts';
import type { Shine } from '../lib/gateShine.ts';
import type { Spill } from '../lib/gateSpill.ts';
import { RampRenderer } from '../lib/glRamp.ts';
import type { GateBox } from '../lib/mount.ts';
import { serverNow } from '../lib/store.ts';
import { useGlCanvas } from './useGlCanvas.ts';

/** `flicker`: how bright the event horizon is now, 0 to 1, read at each beat. */
export function SgcRamp({ gate, view, shine, spill, flicker, onLost }: { gate: GateBox; view: { width: number; height: number }; shine: Shine | null; spill: Spill | null; flicker: RefObject<number>; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const lit = useRef<HTMLDivElement>(null);
  const eye = useMemo(() => eyeOf(gate, 'sgc'), [gate.cx, gate.top, gate.size, gate.raised]);
  useGlCanvas(holder, RampRenderer.create, (r) => r.draw(eye, view, window.devicePixelRatio || 1, shine), 'sgc ramp', onLost);
  useGlCanvas(lit, RampRenderer.create, (r, now) => r.drawShine(eye, view, window.devicePixelRatio || 1, spill, flicker.current, serverNow(), now), 'sgc ramp light', onLost);
  return (
    <>
      <div ref={holder} className="scene-layer scene-sgc-ramp" aria-hidden="true" />
      <div ref={lit} className="scene-layer scene-sgc-ramp" style={{ mixBlendMode: 'screen' }} aria-hidden="true" />
    </>
  );
}
