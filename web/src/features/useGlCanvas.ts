// A canvas of its own for one of the graphics card's renderers (lib/glLand.ts, glAurora.ts, glClouds.ts), put in
// `holder` and drawn on the game clock's beat (lib/frameClock.ts). `onLost`: the browser could not make its context
// (no WebGL2) or took it back (too many on the page, the graphics driver reset); the scene then draws that part as
// it did before the graphics card did, with SVG and CSS (PlanetScene's `gl`).
import { useEffect, useRef, type RefObject } from 'react';
import { onBeat } from '../lib/frameClock.ts';

export function useGlCanvas<R extends { dispose(): void }>(
  holder: RefObject<HTMLDivElement | null>,
  create: (canvas: HTMLCanvasElement) => R | null,
  draw: (renderer: R, now: number) => void,
  beat: string,
  onLost?: () => void,
): RefObject<R | null> {
  const renderer = useRef<R | null>(null);
  const latest = useRef({ draw, onLost });
  latest.current = { draw, onLost };
  useEffect(() => {
    // A canvas of its own each time: a context lost on the way out (to free the card's memory at once) stays lost.
    const canvas = document.createElement('canvas');
    canvas.style.position = 'absolute';
    holder.current!.append(canvas);
    const r = create(canvas);
    renderer.current = r;
    const lost = () => latest.current.onLost?.();
    if (!r) {
      lost();
      canvas.remove();
      return;
    }
    canvas.addEventListener('webglcontextlost', lost);
    const stop = onBeat((now) => latest.current.draw(r, now), beat);
    return () => {
      // Not a loss: the renderer frees its context itself (which the browser reports as one).
      canvas.removeEventListener('webglcontextlost', lost);
      stop();
      r.dispose();
      canvas.remove();
      renderer.current = null;
    };
  }, []);
  return renderer;
}

let available: boolean | undefined;
/** Whether this browser draws with WebGL2 at all: asked once, the context given back at once. */
export function webgl2Available(): boolean {
  if (available === undefined) {
    const gl = document.createElement('canvas').getContext('webgl2');
    available = !!gl && !gl.isContextLost();
    gl?.getExtension('WEBGL_lose_context')?.loseContext();
  }
  return available;
}
