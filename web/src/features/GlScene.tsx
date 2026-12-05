// Layers of the scene drawn by the graphics card in one canvas (lib/glLand.ts LandRenderer, docs/GL_PLAN.md phase 2):
// the land's layers with the ground and the weather between them (lib/glGround.ts), the particles; boxed to what it
// holds, drawn on the game clock's beat (lib/frameClock.ts), as every animation of the page. `screen`: the canvas adds
// to what is under it as light (the gate's glows in thick air, over the gate).
import { memo, useEffect, useRef } from 'react';
import { LandRenderer, type SceneItem } from '../lib/glLand.ts';
import { madeWith, useGlCanvas } from './useGlCanvas.ts';

export const GlScene = memo(function GlScene({
  items,
  vars,
  width,
  height,
  flicker,
  screen = false,
  className = 'scene-layer',
  onLost,
}: {
  items: SceneItem[];
  /** The scene's colours, as its CSS variables (--<slot>, --night). */
  vars: Record<string, string>;
  width: number;
  height: number;
  /** The event horizon's flicker now (0 to 1), read each frame. */
  flicker?: { current: number };
  screen?: boolean;
  className?: string;
  /** The graphics card can't draw it (useGlCanvas.ts). */
  onLost?: () => void;
}) {
  const holder = useRef<HTMLDivElement>(null);
  const latest = useRef({ items, vars, width, height, flicker });
  latest.current = { items, vars, width, height, flicker };
  const setup = (r: LandRenderer) => {
    const l = latest.current;
    r.flicker = l.flicker ?? null;
    r.setVars(l.vars);
    r.setItems(l.items, l.width, l.height, window.devicePixelRatio || 1);
  };
  const renderer = useGlCanvas(holder, madeWith(LandRenderer.create, setup), (r, now) => r.draw(now), 'gl scene', onLost);
  useEffect(() => {
    if (renderer.current) renderer.current.flicker = flicker ?? null;
  }, [flicker]);
  useEffect(() => {
    renderer.current?.setVars(vars);
  }, [vars]);
  useEffect(() => {
    renderer.current?.setItems(items, width, height, window.devicePixelRatio || 1);
  }, [items, width, height]);
  return <div ref={holder} className={className} style={screen ? { mixBlendMode: 'screen' } : undefined} aria-hidden="true" />;
});
