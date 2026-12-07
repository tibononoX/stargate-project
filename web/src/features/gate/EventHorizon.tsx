// The rippling event horizon (lib/eventHorizon.ts, drawn by lib/glHorizon.ts) over the art's wormhole disc: a layer
// of the scene's canvas when the gate is drawn there (docs/GL_PLAN.md phase 3), else a canvas of its own. Without
// WebGL2, or if the context is lost, it draws nothing and the art's flat gradient shows instead.
import { useEffect, useImperativeHandle, useRef, type Ref } from 'react';
import type { Veil } from '../../lib/gateLight.ts';
import { HORIZON, HORIZON_DEFAULTS, MAX_WAVES, WAVE_SECONDS, onHorizonTouch, type HorizonParams } from '../../lib/eventHorizon.ts';
import { HorizonRenderer } from '../../lib/glHorizon.ts';
import { VORTEX_DEFAULTS, type Passage, type VortexParams } from '../../lib/vortex.ts';
import { useGlCanvas } from '../useGlCanvas.ts';

/**
 * How much of the surface's own light blooms (lib/glBloom.ts): less than the lit chevrons (lib/glGate.ts CHEVRON_BLOOM),
 * the surface being large and bright all over (the owner's tuning, 2026-12-05).
 */
export const HORIZON_BLOOM = 0.3;

/**
 * Pixels drawn per CSS pixel: at least 2 (on a screen of 1 or 1.5 the browser scales it down, which smooths the
 * fine glints: drawn at such a screen's own resolution they flickered at their edges); on a screen already that
 * dense (phones), its own resolution, up to 3: more is drawn and then thrown away.
 */
export const horizonResolution = () => Math.min(3, Math.max(2, window.devicePixelRatio || 1));

/** What the gate can do with the surface: ripple it from a point on the screen (a click), say where on it that is (its own coordinates; null: off it). */
export type HorizonHandle = { ripple: (clientX: number, clientY: number) => void; placeOf: (clientX: number, clientY: number) => { x: number; y: number } | null };

/** A wormhole open since always. */
export const OPEN: Passage = { kind: 'opening', at: -Infinity };

/**
 * `size`: the gate's size in CSS pixels. `passage`: what the wormhole is doing, and since when (lib/vortex.ts), by the
 * `clock` (the server's, for a gate that opens and closes), read every frame. `params`, `vortex`: the look (the defaults
 * unless the tuning page sets them), read every frame, so they change live. `resolution`: pixels drawn per CSS pixel
 * (`horizonResolution` by default).
 * `ref`: `ripple(x, y)` sends a ripple out from that point of the screen, if it is on the surface.
 */
export function EventHorizon({
  size,
  passage = OPEN,
  clock = Date.now,
  params = HORIZON_DEFAULTS,
  vortex = VORTEX_DEFAULTS,
  resolution,
  veil = null,
  ref,
  measure = true,
  power = 'low-power',
}: {
  size: number;
  passage?: Passage;
  clock?: () => number;
  params?: HorizonParams;
  vortex?: VortexParams;
  resolution?: number;
  /** The air in front of the gate (lib/gateLight.ts Veil), already reduced to what hides the surface. */
  veil?: Veil | null;
  ref?: Ref<HorizonHandle>;
  /** Measures its light for the ground (the bench can turn it off, to see what it costs). */
  measure?: boolean;
  /** The context's power preference (the bench can try another). */
  power?: WebGLPowerPreference;
}) {
  const air = useRef(veil);
  air.current = veil;
  const waves = useRef<{ x: number; y: number; at: number }[]>([]);
  const look = useRef(params);
  look.current = params;
  const box = useRef<HTMLDivElement>(null);
  const doing = useRef({ passage, clock, vortex });
  doing.current = { passage, clock, vortex };
  const k = size / 800;
  const diameter = HORIZON.r * 2 * k;

  // A ripple from a point of the disc (as the shader's, y up).
  const rippleFrom = (x: number, y: number) => {
    if (x * x + y * y > 1 || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const now = performance.now();
    waves.current = [...waves.current.filter((w) => now - w.at < WAVE_SECONDS * 1000), { x, y, at: now }].slice(-MAX_WAVES);
  };
  useImperativeHandle(ref, () => {
    const placeOf = (clientX: number, clientY: number) => {
      const rect = box.current?.getBoundingClientRect();
      if (!rect || rect.width === 0) return null;
      const half = rect.width / 2;
      const [x, y] = [(clientX - rect.left - half) / half, -(clientY - rect.top - half) / half];
      return x * x + y * y > 1 ? null : { x, y };
    };
    return {
      placeOf,
      ripple(clientX, clientY) {
        const at = placeOf(clientX, clientY);
        if (at) rippleFrom(at.x, at.y);
      },
    };
  }, []);
  // The experimental character walking through it, another player stepping through.
  useEffect(() => onHorizonTouch(rippleFrom), []);

  // Drawn on the game clock's beat (lib/frameClock.ts): at most the frame rate limit (60 by default) on any screen,
  // in step with everything else that moves. Its context's power preference and its light meter are set when it is
  // made (the bench's choices).
  useGlCanvas(
    box,
    (target) => HorizonRenderer.create(target, measure, power),
    (r, now) =>
      r.draw(now, {
        params: look.current,
        vortex: doing.current.vortex,
        waves: waves.current,
        passage: doing.current.passage,
        ms: doing.current.clock() - doing.current.passage.at,
        veil: air.current,
        px: Math.max(1, Math.round(diameter * (resolution ?? horizonResolution()))),
        size: diameter,
      }),
    'event horizon',
    undefined,
    { anchored: true, emits: HORIZON_BLOOM },
  );

  return (
    <div
      ref={box}
      className="gate-horizon"
      aria-hidden="true"
      style={{
        position: 'absolute',
        left: (HORIZON.cx - HORIZON.r) * k,
        top: (HORIZON.cy - HORIZON.r) * k,
        width: diameter,
        height: diameter,
        pointerEvents: 'none',
      }}
    />
  );
}
