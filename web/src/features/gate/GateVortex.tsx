// The unstable vortex in front of the gate as it opens (lib/vortex.ts when, lib/glVortex.ts how): a layer of the scene's
// canvas (WebGL2 only: without the graphics card the gate opens without it).
import { useMemo, useRef } from 'react';
import { eyeOf, type Footing } from '../../lib/character/ground.ts';
import type { GateLights, Veil } from '../../lib/gateLight.ts';
import { centreOf } from '../../lib/gateShine.ts';
import { VortexRenderer } from '../../lib/glVortex.ts';
import type { GateBox } from '../../lib/mount.ts';
import { serverNow } from '../../lib/store.ts';
import { VORTEX_DEFAULTS, type Medium, type VortexParams } from '../../lib/vortex.ts';
import { useGlCanvas } from '../useGlCanvas.ts';

/** How much of its light blooms (lib/glBloom.ts), as the event horizon's does. */
const VORTEX_BLOOM = 0.16;

export function GateVortex({ gate, footing, view, lights, medium, veil = null, params = VORTEX_DEFAULTS, clock = serverNow }: { gate: GateBox; footing: Footing; view: { width: number; height: number }; lights: GateLights | undefined; medium: Medium; veil?: Veil | null; params?: VortexParams; clock?: () => number }) {
  const holder = useRef<HTMLDivElement>(null);
  const eye = useMemo(() => eyeOf(gate, footing), [gate.cx, gate.top, gate.size, footing]);
  useGlCanvas(
    holder,
    VortexRenderer.create,
    (r, now) => {
      const vortex = lights?.vortex ?? null;
      r.draw(now, { vortex, ms: vortex ? clock() - vortex.at : 0, eye, centre: centreOf(footing), view, dpr: window.devicePixelRatio || 1, medium, veil, params, soon: !!lights && lights.chevrons.length > 0 });
    },
    'vortex',
    undefined,
    { emits: VORTEX_BLOOM },
  );
  return <div ref={holder} className="scene-layer scene-vortex" aria-hidden="true" />;
}
