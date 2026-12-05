// Layers of the land drawn by the graphics card (lib/glLand.ts): a canvas boxed to what it holds, drawn on the game
// clock's beat (lib/frameClock.ts), as every animation of the page.
import { memo, useEffect, useRef } from 'react';
import { LandRenderer, type GlLayer } from '../lib/glLand.ts';
import type { Particle } from '../lib/scene.ts';
import { madeWith, useGlCanvas } from './useGlCanvas.ts';

const NO_PARTICLES: Particle[] = [];

export const GlLand = memo(function GlLand({
  layers,
  particles = NO_PARTICLES,
  vars,
  width,
  height,
  fall = 0,
  className = 'scene-layer',
  onLost,
}: {
  layers: GlLayer[];
  particles?: Particle[];
  /** The scene's colours, as its CSS variables (--<slot>, --night). */
  vars: Record<string, string>;
  width: number;
  height: number;
  /** How far rain and snow fall, px. */
  fall?: number;
  className?: string;
  /** The graphics card can't draw it (useGlCanvas.ts). */
  onLost?: () => void;
}) {
  const holder = useRef<HTMLDivElement>(null);
  const latest = useRef({ layers, particles, vars, width, height, fall });
  latest.current = { layers, particles, vars, width, height, fall };
  const setup = (r: LandRenderer) => {
    const l = latest.current;
    r.setScene(l.layers, l.particles, l.width, l.height, l.fall, window.devicePixelRatio || 1);
    r.setVars(l.vars);
  };
  const renderer = useGlCanvas(holder, madeWith(LandRenderer.create, setup), (r, now) => r.draw(now), 'gl land', onLost);
  useEffect(() => {
    renderer.current?.setScene(layers, particles, width, height, fall, window.devicePixelRatio || 1);
  }, [layers, particles, width, height, fall]);
  useEffect(() => {
    renderer.current?.setVars(vars);
  }, [vars]);
  return <div ref={holder} className={className} aria-hidden="true" />;
});
