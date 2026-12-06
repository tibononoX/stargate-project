// The SGC's ramp in front of Earth's gate (lib/sgcRamp.ts; the owner's request, 2026-12-06): a layer of the scene's
// canvas, over the gate's (WebGL2 only: without the graphics card, the gate stands alone as before).
import { useRef } from 'react';
import { eyeOf } from '../lib/character/ground.ts';
import { RampRenderer } from '../lib/glRamp.ts';
import type { GateBox } from '../lib/mount.ts';
import { useGlCanvas } from './useGlCanvas.ts';

export function SgcRamp({ gate, view, onLost }: { gate: GateBox; view: { width: number; height: number }; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  useGlCanvas(holder, RampRenderer.create, (r) => r.draw(eyeOf(gate, 'sgc'), view, window.devicePixelRatio || 1), 'sgc ramp', onLost);
  return <div ref={holder} className="scene-layer scene-sgc-ramp" aria-hidden="true" />;
}
