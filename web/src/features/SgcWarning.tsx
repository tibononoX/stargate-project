// The SGC's warning light while a gate dials in (lib/glWarning.ts): a layer of the scene's canvas over Earth's gate, its ramp and whoever is there.
import { useRef } from 'react';
import { WarningRenderer } from '../lib/glWarning.ts';
import type { GateBox } from '../lib/mount.ts';
import { serverNow } from '../lib/store.ts';
import { useGlCanvas } from './useGlCanvas.ts';

/** `level`: how strong (lib/gateAlert.ts `warningOf`); `shines`: the wormhole is there. */
export function SgcWarning({ gate, view, level, shines, onLost }: { gate: GateBox; view: { width: number; height: number }; level: number; shines: boolean; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  useGlCanvas(holder, WarningRenderer.create, (r, now) => r.draw(view, gate, level, shines, serverNow(), now), 'sgc warning light', onLost);
  return <div ref={holder} className="scene-layer" style={{ mixBlendMode: 'multiply' }} aria-hidden="true" />;
}
