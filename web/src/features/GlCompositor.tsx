// The scene's one canvas (lib/glCompositor.ts, docs/GL_PLAN.md phase 3): the graphics card's layers inside it (GlSky,
// GlGiant, GlAurora, GlDecks, GlScene, GlBeam; the gate, features/gate/useGlGate.ts, and its event horizon)
// draw into textures of a context they share, laid in the page's order. Its canvas sits under them (their
// placeholders hold nothing to see), the size of the scene.
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { Compositor } from '../lib/glCompositor.ts';
import { prepareOwnGate } from '../lib/gate3d/glGate3d.ts';
import { maxSamples } from '../lib/glLimits.ts';
import { CompositorContext } from './useGlCanvas.ts';

/** How long a lost context may take to come back before the scene goes back to the browser's drawing. */
const RESTORE_WAIT_MS = 5000;
/** How many times a minute the canvas is made again; more often, the browser's drawing takes over. */
const REBUILDS_A_MINUTE = 3;

/**
 * The compositor of a canvas put in `holder` while `on`, or null (not yet, off, or no WebGL2: `onLost` is told); a new
 * one if the holder is another element (the page drawn anew, Earth's empty scene and another world's). A
 * context the browser takes back (a driver reset, the graphics card's memory needed elsewhere) is made again when the
 * browser gives it back: a new canvas, every layer made again and its pictures uploaded again (they make themselves
 * on the new compositor). Not given back in time, or lost too often, `onLost` is told.
 */
export function useCompositor(holder: HTMLDivElement | null, on: boolean, width: number, height: number, onLost?: () => void): Compositor | null {
  const [compositor, setCompositor] = useState<Compositor | null>(null);
  const [generation, setGeneration] = useState(0);
  const rebuilds = useRef<number[]>([]);
  const latest = useRef(onLost);
  latest.current = onLost;
  useEffect(() => {
    if (!on || !holder) return;
    const canvas = document.createElement('canvas');
    canvas.style.position = 'absolute';
    holder.append(canvas);
    const c = Compositor.create(canvas);
    if (!c) {
      canvas.remove();
      latest.current?.();
      return;
    }
    c.size(width, height, window.devicePixelRatio || 1);
    // The gate's program first, before the scene's (lib/gate3d/glGate3d.ts prepareOwnGate); what the scene's renderers will ask of
    // the card, asked now, before anything compiles (lib/glLimits.ts).
    maxSamples(c.gl);
    prepareOwnGate(c.gl);
    let wait = 0;
    const off = c.onContextLost(() => {
      wait = window.setTimeout(() => latest.current?.(), RESTORE_WAIT_MS);
    });
    const restored = () => {
      window.clearTimeout(wait);
      const now = performance.now();
      rebuilds.current = [...rebuilds.current.filter((t) => now - t < 60_000), now];
      if (rebuilds.current.length > REBUILDS_A_MINUTE) latest.current?.();
      else setGeneration((g) => g + 1);
    };
    canvas.addEventListener('webglcontextrestored', restored);
    setCompositor(c);
    return () => {
      window.clearTimeout(wait);
      off();
      canvas.removeEventListener('webglcontextrestored', restored);
      setCompositor(null);
      c.dispose();
      canvas.remove();
    };
  }, [holder, on, generation]);
  useEffect(() => {
    compositor?.size(width, height, window.devicePixelRatio || 1);
  }, [compositor, width, height]);
  return compositor;
}

/** A canvas of its own for the layers inside it (rendered once it is there). */
export function GlCompositor({ width, height, onLost, className = 'scene-layer', children }: { width: number; height: number; onLost?: () => void; className?: string; children: ReactNode }) {
  const [holder, setHolder] = useState<HTMLDivElement | null>(null);
  const compositor = useCompositor(holder, true, width, height, onLost);
  return (
    <>
      <div ref={setHolder} className={className} aria-hidden="true" />
      {/* The layers once the canvas is there (each takes its place in it as it mounts). */}
      {compositor && <CompositorContext.Provider value={compositor}>{children}</CompositorContext.Provider>}
    </>
  );
}
