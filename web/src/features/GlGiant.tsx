// The gas giant's light on the graphics card (lib/glGiant.ts): a canvas boxed to it, screen-blended over the sky as
// GasGiant.tsx's light layer is, drawn as it changes, before the page paints (with its dark side, in the same frame).
import { memo, useLayoutEffect, useRef } from 'react';
import type { Box } from '../lib/bounds.ts';
import { GiantRenderer, type GiantLight } from '../lib/glGiant.ts';
import { madeWith, useGlCanvas } from './useGlCanvas.ts';
import { useAirShimmerCss, type AirLook } from './AirShimmer.tsx';

export const GlGiant = memo(function GlGiant({ box, light, onLost, seeing }: { box: Box; light: GiantLight; onLost?: () => void; /** The air's turbulence on it (features/AirShimmer.tsx). */ seeing?: { look: AirLook; seed: number } }) {
  const holder = useRef<HTMLDivElement>(null);
  useAirShimmerCss(holder, seeing ? { x: light.x, y: light.y, r: light.r, ...seeing } : null, { x: light.x, y: light.y });
  // Drawn again only when what it shows changed (the scene renders for other reasons too).
  const key = JSON.stringify([box, light]);
  // Moved and drawn before the page paints, in the same frame as its dark side (a CSS disc that React moves): drawn on
  // the next beat instead, Firefox showed the two a frame apart at every sky tick, the giant's rim shimmering.
  const latest = useRef({ box, light });
  latest.current = { box, light };
  // Set and drawn as it is made (useGlCanvas makes it after the layout effects have run; again on a new canvas).
  const setup = (r: GiantRenderer) => {
    r.set(latest.current.box, latest.current.light, window.devicePixelRatio || 1);
    r.draw();
  };
  const renderer = useGlCanvas(holder, madeWith(GiantRenderer.create, setup), (r) => r.draw(), 'giant', onLost);
  useLayoutEffect(() => {
    renderer.current?.set(box, light, window.devicePixelRatio || 1);
    renderer.current?.draw();
    // What it drew from, for src/tuner/glCompare.ts (development only).
    if (import.meta.env.DEV) Object.assign(holder.current!, { giantDrawn: { box, light } });
  }, [key]);
  return <div ref={holder} className="scene-layer scene-giant" style={{ mixBlendMode: 'screen' }} aria-hidden="true" />;
});
