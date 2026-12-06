// Where one of the graphics card's renderers draws (lib/glLand.ts, glSky.ts, glAurora.ts, ...): a layer of the scene's
// one canvas when a compositor is above it in the page (features/GlCompositor.tsx, docs/GL_PLAN.md phase 3), else a
// canvas of its own put in `holder`; drawn on the game clock's beat (lib/frameClock.ts). `holder` stays in the page
// either way: as a layer, its place among the others is its order, its blend mode and transform how it is laid.
// `onLost`: the browser could not make its context (no WebGL2) or took it back (too many on the page, the graphics
// driver reset); the scene then draws that part as it did before the graphics card did, with SVG and CSS
// (PlanetScene's `gl`). In the shared canvas, a context taken back is the compositor's to make again
// (features/GlCompositor.tsx): the layer is made anew on the new one. A renderer whose programs (compiled aside,
// lib/glProgram.ts) turn out not to compile says so with `failed`: the same as a context it could not make.
import { createContext, useContext, useEffect, useRef, type RefObject } from 'react';
import { onBeat } from '../lib/frameClock.ts';
import type { Compositor, LayerHandle, LayerOptions } from '../lib/glCompositor.ts';
import type { Surface } from '../lib/glSurface.ts';

/** The compositor of the canvas the scene's layers share, if any. */
export const CompositorContext = createContext<Compositor | null>(null);

export function useGlCanvas<R extends { dispose(): void }>(
  holder: RefObject<HTMLDivElement | null>,
  create: (target: HTMLCanvasElement | Surface) => R | null,
  draw: (renderer: R, now: number) => void,
  beat: string,
  onLost?: () => void,
  /** `anchored`: in the shared canvas, laid where `holder` is in the page (its surface's box from there). */
  options: LayerOptions = {},
): RefObject<R | null> {
  const renderer = useRef<R | null>(null);
  const latest = useRef({ draw, onLost });
  latest.current = { draw, onLost };
  // Drawn, then whether its programs turned out not to compile (said once).
  const drawn = (r: R, now: number, failed: { said: boolean }) => {
    latest.current.draw(r, now);
    if (!failed.said && (r as { failed?: boolean }).failed) {
      failed.said = true;
      latest.current.onLost?.();
    }
  };
  const compositor = useContext(CompositorContext);
  const handle = useRef<LayerHandle | null>(null);
  // How much of its own light blooms, as it changes (a cave's sky through its opening).
  const emits = options.emits ?? 0;
  useEffect(() => handle.current?.setEmits(emits), [emits]);
  useEffect(() => {
    const lost = () => latest.current.onLost?.();
    // A layer of the shared canvas (none while its context is lost: made again on the new one).
    if (compositor) {
      if (compositor.lost) return;
      const layer = compositor.add(holder.current!, options);
      const r = create(layer.surface);
      if (!r) {
        layer.remove();
        lost();
        return;
      }
      renderer.current = r;
      const failed = { said: false };
      layer.setDraw((now) => drawn(r, now, failed));
      layer.setEmits(emits);
      handle.current = layer;
      return () => {
        handle.current = null;
        r.dispose();
        layer.remove();
        renderer.current = null;
      };
    }
    // A canvas of its own each time: a context lost on the way out (to free the card's memory at once) stays lost.
    const canvas = document.createElement('canvas');
    canvas.style.position = 'absolute';
    holder.current!.append(canvas);
    const r = create(canvas);
    renderer.current = r;
    if (!r) {
      lost();
      canvas.remove();
      return;
    }
    canvas.addEventListener('webglcontextlost', lost);
    const failed = { said: false };
    const stop = onBeat((now) => drawn(r, now, failed), beat);
    return () => {
      // Not a loss: the renderer frees its context itself (which the browser reports as one).
      canvas.removeEventListener('webglcontextlost', lost);
      stop();
      r.dispose();
      canvas.remove();
      renderer.current = null;
    };
  }, [compositor]);
  return renderer;
}

/**
 * `create`, then `setup` on what it made: what a renderer needs before its first frame (its size, what it shows), each
 * time it is made, so also on the new canvas after a lost context, when the effects that set it as it changes do not
 * run again (`setup` reads the latest from refs).
 */
export function madeWith<R>(create: (target: HTMLCanvasElement | Surface) => R | null, setup: (renderer: R) => void): (target: HTMLCanvasElement | Surface) => R | null {
  return (target) => {
    const r = create(target);
    if (r) setup(r);
    return r;
  };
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
