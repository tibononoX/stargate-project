// The characters' traces in the scene (lib/character/effects.ts): the prints of their boots under them, what they throw up
// and their breath over them. Two layers of the scene's canvas, worked out on the beat, and only while there is something.
// With reduced motion, the prints alone.
import { useEffect, useRef, type RefObject } from 'react';
import { onCue, type CharacterCue } from '../lib/character/cues.ts';
import { Traces, type Traced } from '../lib/character/effects.ts';
import { TraceRenderer } from '../lib/character/glEffects.ts';
import type { Ground } from '../lib/character/ground.ts';
import type { Casters } from '../lib/character/light.ts';
import { useGlCanvas } from './useGlCanvas.ts';

/** The longest step worked out at once, s. */
const LONGEST = 0.1;

export function CharacterTraces({ here, casters, onLost }: { here: RefObject<{ ground: Ground; traced: Traced | null; world: number }>; casters: RefObject<Casters>; onLost?: () => void }) {
  const traces = useRef<Traces | null>(null);
  traces.current ??= new Traces();
  const world = useRef(here.current.world);
  useEffect(
    () =>
      onCue((c: CharacterCue) => {
        const l = here.current;
        if (!l.traced) return;
        if (world.current !== l.world) {
          world.current = l.world;
          traces.current!.clear();
        }
        const caster = casters.current.all.get(c.who || 'me');
        traces.current!.take(c, l.traced, caster?.facing ?? Math.atan2(c.vx, c.vz), caster?.model.size ?? 1, l.ground);
      }),
    [here, casters],
  );
  const under = useRef<HTMLDivElement>(null);
  const over = useRef<HTMLDivElement>(null);
  const last = useRef(0);
  const drawn = useRef<{ by: TraceRenderer; printed: number; ground: Ground; at: number } | null>(null);
  useGlCanvas(
    over,
    (target) => TraceRenderer.create(target, 'puffs'),
    (r, now) => {
      const l = here.current;
      const dt = Math.min(LONGEST, Math.max(0, (now - last.current) / 1000));
      last.current = now;
      if (!l.traced) return r.hide();
      const busy = traces.current!.step(dt, l.traced, l.ground);
      const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      if (!busy || still) return r.hide();
      r.draw(traces.current!.puffs, l.ground, window.devicePixelRatio || 1);
    },
    'character traces',
    onLost,
  );
  useGlCanvas(
    under,
    (target) => TraceRenderer.create(target, 'prints'),
    (r, now) => {
      const l = here.current;
      const t = traces.current!;
      const d = drawn.current;
      // (They fade slowly: once a second will do.)
      if (d?.by === r && d.printed === t.printed && d.ground === l.ground && (t.prints.length === 0 || now - d.at < 1000)) return;
      if (!l.traced || t.prints.length === 0) r.hide();
      const g = l.traced?.ground ?? [0, 0, 0];
      const done = !l.traced || t.prints.length === 0 || r.draw(t.prints, l.ground, window.devicePixelRatio || 1, [g[0] * 0.25, g[1] * 0.25, g[2] * 0.3]);
      drawn.current = done ? { by: r, printed: t.printed, ground: l.ground, at: now } : null;
    },
    'character prints',
    onLost,
  );
  return (
    <>
      <div ref={under} className="scene-layer scene-character" aria-hidden="true" />
      <div ref={over} className="scene-layer scene-character" aria-hidden="true" />
    </>
  );
}
