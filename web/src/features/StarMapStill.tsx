// The star system at a glance, in the world panel (the scene viewer's and the planet editor's): the same map as
// features/StarMap.tsx, still, drawn again every few seconds and as the world changes. One renderer draws every such
// picture of the page into a canvas no one sees, copied here: no WebGL context of its own.
import { useEffect, useMemo, useRef } from 'react';
import { onBeat } from '../lib/frameClock.ts';
import { MapRenderer } from '../lib/glMap.ts';
import { frameAt, homeShot, modelOf } from '../lib/starMapScene.ts';
import { serverNow } from '../lib/store.ts';
import { useSystemBodies, type MapWorld } from './StarMap.tsx';
import './starMap.css';

let shared: MapRenderer | null | undefined;
const renderer = () => (shared === undefined ? (shared = MapRenderer.create(document.createElement('canvas'))) : shared);

/** How often it is drawn again, ms: its planets hardly move in that time. */
const EVERY = 5000;

export function StarMapStill({ env, seed, system, giant, at, onOpen }: MapWorld & { /** The moment shown instead of now. */ at?: number | undefined; onOpen: () => void }) {
  const map = useSystemBodies({ env, seed, system, giant });
  const canvas = useRef<HTMLCanvasElement>(null);
  const model = useMemo(() => modelOf(map, at ?? serverNow()), [map]);
  useEffect(() => {
    let due = 0;
    return onBeat((beat) => {
      const c = canvas.current;
      if (!c || beat < due || c.clientWidth === 0) return;
      const r = renderer();
      if (!r || r.failed) {
        due = Infinity;
        return;
      }
      // (Not drawn yet while its shaders compile: asked again each beat.)
      if (!r.ready) return;
      const now = at ?? serverNow();
      const width = c.clientWidth;
      const height = Math.round(width / 2.35);
      const dpr = Math.min(2, window.devicePixelRatio || 1);
      const shot = homeShot(model, now, width, height, { top: 8, right: 8, bottom: 8, left: 8 });
      r.draw(frameAt(model, { now, ...shot, width, height, dpr, truth: 0, zone: 0, selected: -1, hover: -1, seconds: 1 }));
      c.width = r.canvas.width;
      c.height = r.canvas.height;
      c.getContext('2d')?.drawImage(r.canvas, 0, 0);
      due = beat + EVERY;
    }, 'star map still');
  }, [model, at]);
  return (
    <button type="button" className="star-map-still" onClick={onOpen} title="Open the star system map" aria-label="Open the star system map">
      <canvas ref={canvas} />
    </button>
  );
}
