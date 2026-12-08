// The unstable vortex in front of the gate as it opens (lib/vortex.ts when, lib/glVortex.ts how): a layer of the scene's
// canvas (WebGL2 only: without the graphics card the gate opens without it).
import { useMemo, useRef } from 'react';
import { eyeOf, type Footing } from '../../lib/character/ground.ts';
import type { GateLights, Veil } from '../../lib/gateLight.ts';
import { centreOf } from '../../lib/gateShine.ts';
import { VortexRenderer } from '../../lib/glVortex.ts';
import type { GateBox } from '../../lib/mount.ts';
import { serverNow } from '../../lib/store.ts';
import { VORTEX_DEFAULTS, type VortexParams } from '../../lib/vortex.ts';
import { useGlCanvas } from '../useGlCanvas.ts';
import { HORIZON_BLOOM } from './EventHorizon.tsx';

export function GateVortex({ gate, footing, view, lights, sea = false, veil = null, params = VORTEX_DEFAULTS, clock = serverNow }: { gate: GateBox; footing: Footing; view: { width: number; height: number }; lights: GateLights | undefined; sea?: boolean; veil?: Veil | null; params?: VortexParams; clock?: () => number }) {
  const holder = useRef<HTMLDivElement>(null);
  const eye = useMemo(() => eyeOf(gate, footing), [gate.cx, gate.top, gate.size, gate.raised, footing]);
  useGlCanvas(
    holder,
    VortexRenderer.create,
    (r, now) => {
      const vortex = lights?.vortex ?? null;
      r.draw(now, { vortex, ms: vortex ? clock() - vortex.at : 0, eye, centre: centreOf(footing, gate.raised), view, dpr: window.devicePixelRatio || 1, sea, veil, params, soon: !!lights && lights.chevrons.length > 0 });
    },
    'vortex',
    undefined,
    // (A light as the event horizon is, and as much of it blooms: the owner's rule.)
    { emits: HORIZON_BLOOM },
  );
  return <div ref={holder} className="scene-layer scene-vortex" aria-hidden="true" />;
}
