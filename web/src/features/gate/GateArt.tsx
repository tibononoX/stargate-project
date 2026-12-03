// The gate, drawn with the live app's art (./art), layered as its SG1Render.jsx: gradients, wormhole,
// iris, back rings, the glyph ring, the frame (with the moving lock chevron), then the lit chevrons.
// Everything it shows comes from the server's gate state.
import { ringAngleAt, type GateState } from '@stargate/shared';
import { useEffect, useId, useLayoutEffect, useRef, useState } from 'react';
import { animating, lockChevron, wormholeVisible } from '../../lib/gateGeometry.ts';
import { gateShade } from '../../lib/gateLight.ts';
import { send } from '../../lib/socket.ts';
import { currentPlanet, serverNow, useStore } from '../../lib/store.ts';
import { ChevEight, ChevFive, ChevFour, ChevNine, ChevOne, ChevSeven, ChevSix, ChevThree, ChevTwo } from './art/Chevrons.tsx';
import GateBg from './art/GateBg.tsx';
import GateFrame from './art/GateFrame.tsx';
import Iris from './art/Iris.tsx';
import Ring from './art/Ring.tsx';
import SvgDef from './art/SvgDef.tsx';
import Wormhole from './art/Wormhole.tsx';

const CHEVRONS = [ChevOne, ChevTwo, ChevThree, ChevFour, ChevFive, ChevSix, ChevSeven, ChevEight];

/**
 * `still`: the idle gate, not the planet's and not clickable (the planet editor's preview).
 * `light`: the light of the planet's hour (0-255 per channel), multiplied onto the stone: the gate darkens
 * at night like the land around it. The wormhole, the iris and lit chevrons keep their own light; what
 * they cast falls on the land around (PlanetScene), not on the gate's own stone (the owner's choice).
 */
export function GateArt({ size, still = false, light = null }: { size: number; still?: boolean; light?: { r: number; g: number; b: number } | null }) {
  const live = useStore((s) => s.world.gate);
  const gate = still ? null : live;
  const planet = useStore(currentPlanet);
  const now = useServerClock(gate);
  const ring = useRingTransition(gate);
  const lock = lockChevron(gate, planet?.dialMode ?? 'dhd', now);
  const lit = gate?.chevrons ?? 0;
  const shade = gateShade(light);
  const filterId = `gate-light-${useId().replace(/:/g, '')}`;

  return (
    <div className="gateContainer">
      <svg xmlns="http://www.w3.org/2000/svg" width={size} height={size} version="1.1" viewBox="0 0 800 800" role="img" aria-label="The stargate" style={{ overflow: 'visible' }}>
        <SvgDef />
        {shade && (
          <filter id={filterId} colorInterpolationFilters="sRGB">
            <feColorMatrix type="matrix" values={`${shade[0]} 0 0 0 0 0 ${shade[1]} 0 0 0 0 0 ${shade[2]} 0 0 0 0 0 1 0`} />
          </filter>
        )}
        {wormholeVisible(gate) && <Wormhole onEnter={() => void send('gate:enter', {})} />}
        <Iris irisAnim={gate?.iris?.closed === true} />
        <g filter={shade ? `url(#${filterId})` : undefined}>
          <GateBg />
          <Ring angle={ring.angle} durationMs={ring.durationMs} />
          <GateFrame locking={lock.locking} />
        </g>
        {CHEVRONS.map((Chevron, i) => (i < lit ? <Chevron key={i} /> : null))}
        {lock.lit && <ChevNine locking={lock.locking} />}
      </svg>
    </div>
  );
}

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
    const frame = requestAnimationFrame(() => setState({ angle: gate.ring.to, durationMs: remaining }));
    return () => cancelAnimationFrame(frame);
  }, [gate]);
  return state;
}
