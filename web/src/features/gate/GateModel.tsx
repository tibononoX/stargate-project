// Our own gate in a scene (lib/gate3d/, docs/GATE_PLAN.md): everyone's where the graphics card draws the scene (Gate.tsx). It moves by the same motions as the art's
// (./useGateMoves.ts), from the server's gate state. A layer of the scene's canvas; over it, unseen, what is clicked: the open event horizon (stepping through, rippling where it is pressed),
// which a shut iris stops. Its light: the scene's (lib/gate3d/look.ts), and its own lamps' on its stone, as on the land round it (lib/gateSpill.ts).
import type { GateSymbols } from '@stargate/shared';
import { useEffect, useRef, type MouseEvent } from 'react';
import type { Footing } from '../../lib/character/ground.ts';
import { HORIZON } from '../../lib/eventHorizon.ts';
import { LIGHTS_THROUGH_VEIL, gateLights, type GateLights, type Veil } from '../../lib/gateLight.ts';
import { GateModelRenderer, type OwnLight } from '../../lib/gate3d/glGate3d.ts';
import { BAND, RADIUS, RAISED } from '../../lib/gate3d/layout.ts';
import { filledAt, skyLookOf, type GateSky } from '../../lib/gate3d/look.ts';
import { lightingNow, onGate } from '../../lib/gateLighting.ts';
import { shineOf } from '../../lib/gateShine.ts';
import { FLICKER_MAX, glowColor, glowNow, type Rgb01 } from '../../lib/horizonGlow.ts';
import { PLATFORM, RING_METRES } from '../../lib/mount.ts';
import { RAMP } from '../../lib/sgcRamp.ts';
import { send } from '../../lib/socket.ts';
import { serverNow } from '../../lib/store.ts';
import { plumeLamp } from '../../lib/vortex.ts';
import { useGlCanvas } from '../useGlCanvas.ts';
import { EventHorizon, type HorizonHandle } from './EventHorizon.tsx';
import { motionAt, useGateMotion, useGateMoves, type Played, type Shown } from './useGateMoves.ts';

type Props = {
  size: number;
  /** The gate whose symbols its ring has (shared ring.ts); none: Earth's. */
  symbols?: GateSymbols | undefined;
  /** The idle gate, not the planet's and not clickable. */
  still?: boolean;
  light?: { r: number; g: number; b: number } | null;
  veil?: Veil | null;
  /** Where the scene's light comes from. */
  sky?: GateSky | null;
  footing: Footing;
  show?: Shown | null;
  played?: Played | null;
  /** The symbol ring turned by hand, degrees. */
  turned?: number;
  onLights?: (lights: GateLights) => void;
  /** The card can't draw it. */
  onLost?: () => void;
};

/** Its opening on the art's 800, where the event horizon is clicked. */
const OPENING = (BAND.opening * RADIUS * 756) / RING_METRES;
const NO_SKY: GateSky = { sun: null, pair: null, exposure: 0.75 };

/** Its own lights as they are now, in steps the eye hardly sees (it is drawn again at each). */
function ownLight(lights: GateLights, footing: Footing, exposure: number): OwnLight | null {
  const step = (v: number, by: number) => Math.round(v * by) / by;
  const ms = serverNow();
  const level = step(Math.min(1, glowNow() / FLICKER_MAX), 10 + 30 * exposure);
  const color = glowColor().map((c) => step(c, 25) * FLICKER_MAX) as Rgb01;
  const shine = shineOf(lights, footing, exposure, color, RAISED, onGate(lightingNow()));
  if (!shine) return null;
  const vortex = lights.vortex ?? null;
  const plume = plumeLamp(vortex, ms - (vortex?.at ?? 0));
  const low = footing === 'ramp' ? PLATFORM.height : footing === 'sgc' ? RAMP.top : 0;
  return { spill: { shine, vortex, low }, level, ms, key: [...Object.values(lightingNow()), level, ...color, exposure, shine.chevrons.length, shine.horizon ? 1 : 0, ...(plume ? [plume.z, plume.r, plume.power].map((v) => step(v, 40)) : [])].join() };
}

export function GateModel({ size, symbols, still = false, light = null, veil = null, sky = null, footing, show = null, played = null, turned = 0, onLights, onLost }: Props) {
  const holder = useRef<HTMLDivElement>(null);
  const horizon = useRef<HorizonHandle>(null);
  const moves = useGateMoves(still, show, played);
  const motion = useGateMotion(moves);
  const { lit, lockLit, wormhole, irisClosed } = moves;
  const open = wormhole !== null;
  const vortex = wormhole?.vortex ?? null;
  const report = useRef(onLights);
  report.current = onLights;
  const lights = gateLights(lit, lockLit, open, vortex);
  useEffect(() => report.current?.(gateLights(lit, lockLit, open, vortex)), [lit, lockLit, open, vortex]);
  useEffect(() => () => report.current?.(gateLights(0, false, false)), []);
  useGlCanvas(
    holder,
    GateModelRenderer.create,
    (r, now) => {
      const { ring, lockTop, lockBottom, iris } = motionAt(motion, now);
      const from = sky ?? NO_SKY;
      const pose = { ring: ring + turned, lockTop, lockBottom, iris, lit, lockLit, filled: filledAt(wormhole?.passage ?? null, serverNow()), look: skyLookOf(light, veil, from) };
      r.wear(symbols);
      r.draw(size, footing, window.devicePixelRatio || 1, pose, now, null, ownLight(lights, footing, from.exposure));
    },
    'gate model',
    onLost,
    { anchored: true },
  );
  // (Where it was clicked, for the other players' event horizon to ripple there.)
  const enter = (e: MouseEvent) => {
    const at = horizon.current?.placeOf(e.clientX, e.clientY);
    void send('gate:enter', at ? { at } : {});
  };
  return (
    <div className="gateContainer" data-gl-z="2">
      <div style={{ position: 'relative', width: size, height: size }}>
        {wormhole && <EventHorizon ref={horizon} size={size} veil={veil ? { color: veil.color, amount: veil.amount * LIGHTS_THROUGH_VEIL } : null} passage={wormhole.passage} clock={serverNow} />}
        <div ref={holder} className="scene-gate-gl" style={{ position: 'absolute', left: 0, top: 0, width: 0, height: 0 }} />
        <svg width={size} height={size} viewBox="0 0 800 800" role="img" aria-label="The stargate" style={{ position: 'absolute', left: 0, top: 0, overflow: 'visible', pointerEvents: 'none' }}>
          {/* (Nothing to press until people may step through, nor behind a shut iris.) */}
          {!still && wormhole?.ready && !irisClosed && (
            <circle className="wormhole" cx={HORIZON.cx} cy={HORIZON.cy} r={OPENING} fill="none" style={{ pointerEvents: 'all' }} onPointerDown={(e) => horizon.current?.ripple(e.clientX, e.clientY)} onClick={enter} />
          )}
        </svg>
      </div>
    </div>
  );
}
