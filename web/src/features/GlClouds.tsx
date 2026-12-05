// The clouds on the graphics card (lib/glClouds.ts): a canvas over their band of sky, drawn on the game clock's
// beat (lib/frameClock.ts).
import { memo, useEffect, useRef } from 'react';
import type { Cloud } from '../lib/clouds.ts';
import { CloudRenderer } from '../lib/glClouds.ts';
import { useGlCanvas } from './useGlCanvas.ts';

export const GlClouds = memo(function GlClouds({
  clouds,
  opacities,
  vars,
  width,
  viewportWidth,
  k,
  horizon,
  sun,
  onLost,
}: {
  clouds: Cloud[];
  /** Each cloud's opacity now (the weather's: clouds.ts cloudShows). */
  opacities: number[];
  /** The scene's colours, as its CSS variables (--cloud, --cloud-shade, --cloud-lit and the tints). */
  vars: Record<string, string>;
  width: number;
  viewportWidth: number;
  /** The scene's scale on narrow screens (their softness is in its pixels times k). */
  k: number;
  /** The horizon's height and the sun's place on the screen and how much of it shows, to shade them as the decks are. */
  horizon: number;
  sun: [number, number, number];
  /** The graphics card can't draw them (useGlCanvas.ts). */
  onLost?: () => void;
}) {
  const holder = useRef<HTMLDivElement>(null);
  const latest = useRef({ opacities, vars, sky: { horizon, sun, k } });
  latest.current = { opacities, vars, sky: { horizon, sun, k } };
  const renderer = useGlCanvas(holder, CloudRenderer.create, (r, now) => r.draw(now, latest.current.opacities, latest.current.vars, latest.current.sky), 'clouds', onLost);
  useEffect(() => {
    renderer.current?.setClouds(clouds, width, viewportWidth, k, window.devicePixelRatio || 1);
  }, [clouds, width, viewportWidth, k]);
  return <div ref={holder} className="scene-layer scene-clouds-gl" aria-hidden="true" />;
});
