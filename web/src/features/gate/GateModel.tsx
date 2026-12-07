// Our own gate in a scene (lib/gate3d/, docs/GATE_PLAN.md), in GateArt's place and given what it is given; it moves by the same motions
// (./useGateMoves.ts). Only the tool that compares the two shows it (src/tuner/GateTool.tsx): the game's is GateArt. Nothing to click on it
// yet.
import { useEffect, useRef } from 'react';
import type { Footing } from '../../lib/character/ground.ts';
import type { CharacterSun } from '../../lib/character/light.ts';
import { LIGHTS_THROUGH_VEIL, gateLights, type GateLights, type Veil } from '../../lib/gateLight.ts';
import { GateModelRenderer } from '../../lib/gate3d/glGate3d.ts';
import { filledAt, gateLook } from '../../lib/gate3d/look.ts';
import { serverNow } from '../../lib/store.ts';
import { useGlCanvas } from '../useGlCanvas.ts';
import { EventHorizon } from './EventHorizon.tsx';
import { motionAt, useGateMotion, useGateMoves, type Played, type Shown } from './useGateMoves.ts';

type Props = {
  size: number;
  still?: boolean;
  light?: { r: number; g: number; b: number } | null;
  veil?: Veil | null;
  sun?: CharacterSun | null;
  footing: Footing;
  show?: Shown | null;
  played?: Played | null;
  /** The symbol ring turned by hand, degrees. */
  turned?: number;
  onLights?: (lights: GateLights) => void;
};

export function GateModel({ size, still = false, light = null, veil = null, sun = null, footing, show = null, played = null, turned = 0, onLights }: Props) {
  const holder = useRef<HTMLDivElement>(null);
  const moves = useGateMoves(still, show, played);
  const motion = useGateMotion(moves);
  const { lit, lockLit, wormhole } = moves;
  const open = wormhole !== null;
  const vortex = wormhole?.vortex ?? null;
  const report = useRef(onLights);
  report.current = onLights;
  useEffect(() => report.current?.(gateLights(lit, lockLit, open, vortex)), [lit, lockLit, open, vortex]);
  useEffect(() => () => report.current?.(gateLights(0, false, false)), []);
  useGlCanvas(
    holder,
    GateModelRenderer.create,
    (r, now) => {
      const { ring, lockTop, lockBottom, iris } = motionAt(motion, now);
      r.draw(size, footing, window.devicePixelRatio || 1, { ring: ring + turned, lockTop, lockBottom, iris, lit, lockLit, filled: filledAt(wormhole?.passage ?? null, serverNow()), look: gateLook(light, veil, sun) }, now);
    },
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
