// Our own gate in a scene (lib/gate3d/, docs/GATE_PLAN.md phase 1: standing still), in GateArt's place and given what it is given: only the
// tool that compares the two shows it (src/tuner/GateTool.tsx); the game's is GateArt. Nothing to click on it yet.
import { useEffect, useRef } from 'react';
import type { Footing } from '../../lib/character/ground.ts';
import type { CharacterSun } from '../../lib/character/light.ts';
import { LIGHTS_THROUGH_VEIL, gateLights, type GateLights, type Veil } from '../../lib/gateLight.ts';
import { GateModelRenderer } from '../../lib/gate3d/glGate3d.ts';
import { gateLook, litSectors } from '../../lib/gate3d/look.ts';
import { serverNow } from '../../lib/store.ts';
import { useGlCanvas } from '../useGlCanvas.ts';
import { EventHorizon } from './EventHorizon.tsx';
import { useWormhole } from './useWormhole.ts';

type Props = {
  size: number;
  light?: { r: number; g: number; b: number } | null;
  veil?: Veil | null;
  sun?: CharacterSun | null;
  footing: Footing;
  show?: { chevrons: number; lock: boolean; open: boolean } | null;
  /** The symbol ring's turn, degrees. */
  ring?: number;
  onLights?: (lights: GateLights) => void;
};

export function GateModel({ size, light = null, veil = null, sun = null, footing, show = null, ring = 0, onLights }: Props) {
  const holder = useRef<HTMLDivElement>(null);
  const wormhole = useWormhole(null, show?.open ?? false, serverNow());
  const shutting = !show?.open && wormhole !== null;
  const lit = shutting ? 7 : (show?.chevrons ?? 0);
  const lock = shutting || (show?.lock ?? false);
  const open = wormhole !== null;
  const vortex = wormhole?.vortex ?? null;
  const report = useRef(onLights);
  report.current = onLights;
  useEffect(() => report.current?.(gateLights(lit, lock, open, vortex)), [lit, lock, open, vortex]);
  useEffect(() => () => report.current?.(gateLights(0, false, false)), []);
  useGlCanvas(
    holder,
    GateModelRenderer.create,
    (r) => r.draw(size, footing, window.devicePixelRatio || 1, { ring, lit: litSectors(lit, lock), open, look: gateLook(light, veil, sun) }),
    'gate model',
    undefined,
    { anchored: true },
  );
  return (
    <div className="gateContainer" data-gl-z="2">
      <div style={{ position: 'relative', width: size, height: size }} role="img" aria-label="The stargate">
        {wormhole && <EventHorizon size={size} veil={veil ? { color: veil.color, amount: veil.amount * LIGHTS_THROUGH_VEIL } : null} passage={wormhole.passage} clock={serverNow} />}
        <div ref={holder} className="scene-gate-gl" style={{ position: 'absolute', left: 0, top: 0, width: 0, height: 0 }} />
      </div>
    </div>
  );
}
