// The sky and its bodies on the graphics card (lib/glSky.ts): a canvas over the part of the scene on screen, behind
// everything else. Drawn again as the sky changes, before the page paints (in the same frame as the gas giant's light,
// which is drawn the same way), and on the game clock's beat while something in it moves.
import { useLayoutEffect, useRef } from 'react';
import { SkyRenderer, type SkyFrame } from '../lib/glSky.ts';
import { madeWith, useGlCanvas } from './useGlCanvas.ts';

/** `emits`: how much of the sky shown blooms as light (a cave's: the daylight through its opening; else none). */
export function GlSky({ frame, onLost, emits = 0 }: { frame: SkyFrame; onLost?: () => void; emits?: number }) {
  const holder = useRef<HTMLDivElement>(null);
  const latest = useRef(frame);
  latest.current = frame;
  // Set and drawn as it is made (useGlCanvas makes it after the layout effects have run; again on a new canvas).
  const setup = (r: SkyRenderer) => {
    r.set(latest.current, window.devicePixelRatio || 1);
    r.draw(performance.now(), true);
  };
  const renderer = useGlCanvas(holder, madeWith(SkyRenderer.create, setup), (r, now) => r.draw(now), 'gl sky', onLost, { emits });
  // Each render brings the sky of the moment (the scene renders as the sky changes).
  useLayoutEffect(() => {
    renderer.current?.set(frame, window.devicePixelRatio || 1);
    renderer.current?.draw(performance.now(), true);
    // What it drew from, for src/tuner/glCompare.ts (development only).
    if (import.meta.env.DEV) Object.assign(holder.current!, { skyDrawn: frame });
  });
  return <div ref={holder} className="scene-layer scene-sky-gl" aria-hidden="true" />;
}
