// Layers of the scene drawn by the graphics card in one canvas (lib/glLand.ts LandRenderer, docs/GL_PLAN.md phase 2):
// the land's layers with the ground and the weather between them (lib/glGround.ts), the particles; boxed to what it
// holds, drawn on the game clock's beat (lib/frameClock.ts), as every animation of the page. `screen`: the canvas adds
// to what is under it as light (the gate's glows in thick air, over the gate). `wind`: the wind at the gate, its gusts
// worked out at each beat (shared weather.ts `gustFactor`, server time: the gusts every player sees and hears), the
// plants swaying (lib/sway.ts) and what falls leaning and racing as each crosses the view (lib/gusts.ts).
import { gustFactor } from '@stargate/shared';
import { memo, useEffect, useRef } from 'react';
import { LandRenderer, type SceneItem } from '../lib/glLand.ts';
import { GustTrail, STEADY } from '../lib/gusts.ts';
import type { Spill } from '../lib/gateSpill.ts';
import type { Rush } from '../lib/rush.ts';
import { serverNow } from '../lib/store.ts';
import type { SwayWind } from '../lib/sway.ts';
import { madeWith, useGlCanvas } from './useGlCanvas.ts';

export const GlScene = memo(function GlScene({
  items,
  vars,
  width,
  height,
  flicker,
  spill = null,
  wind = null,
  snow = 0,
  picked = 0,
  rush = null,
  screen = false,
  className = 'scene-layer',
  onLost,
}: {
  items: SceneItem[];
  /** The scene's colours, as its CSS variables (--<slot>, --night). */
  vars: Record<string, string>;
  width: number;
  height: number;
  /** The gate's light on what is round it (lib/gateSpill.ts), null while it is dark. */
  spill?: Spill | null;
  /** The event horizon's flicker now (0 to 1), read each frame. */
  flicker?: { current: number };
  wind?: SwayWind | null;
  /** How deep the snow piled on what stands on the ground is, 0 to 1. */
  snow?: number;
  /** Goes up as something is picked by hand (another world, weather or moment): what hangs among the mountains is then drawn so at once, else it changes gently. */
  picked?: number;
  /** The time as it is moved by hand: what hangs among the mountains goes along (lib/rush.ts, stepped by the clouds' renderer). */
  rush?: Rush | null;
  screen?: boolean;
  className?: string;
  /** The graphics card can't draw it (useGlCanvas.ts). */
  onLost?: () => void;
}) {
  const holder = useRef<HTMLDivElement>(null);
  const trail = useRef(new GustTrail());
  const latest = useRef({ items, vars, width, height, flicker, spill, wind, snow, picked, rush });
  latest.current = { items, vars, width, height, flicker, spill, wind, snow, picked, rush };
  const setup = (r: LandRenderer) => {
    const l = latest.current;
    r.flicker = l.flicker ?? null;
    r.setVars(l.vars);
    r.setItems(l.items, l.width, l.height, window.devicePixelRatio || 1);
  };
  const draw = (r: LandRenderer, now: number) => {
    const w = latest.current.wind;
    const ms = serverNow();
    const blows = w && w.mean > 0 && !w.sea;
    r.gust = blows ? gustFactor(w.seed, ms, w.intensity) : 1;
    r.gusts = blows ? trail.current.about(w.seed, w.intensity, ms) : STEADY;
    r.wind = w;
    r.spill = latest.current.spill;
    r.clock = ms;
    r.snow = latest.current.snow;
    r.picked = latest.current.picked;
    r.rushed = latest.current.rush?.gone ?? 0;
    r.draw(now);
  };
  const renderer = useGlCanvas(holder, madeWith(LandRenderer.create, setup), draw, 'gl scene', onLost);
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
