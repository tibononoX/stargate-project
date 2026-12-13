// The grounds of gate's worlds for Play in 3D's star system map (groundWorker.ts; the owner's request, 2026-12-13): asked for by seed, made once in a
// worker of their own that ends with it, kept for the visit (none kept in the browser). Till one has come its world keeps the map's own look.
import type { FromGround, ToGround } from './groundWorker.ts';

/** A world's ground: its cube's six faces, each with its smaller copies, `side` texels a face; and what takes a way of its ball onto its map (by columns). */
export type Ground = { seed: number; side: number; faces: Uint8ClampedArray[][]; frame: number[] };
/** Texels a face's side: about 0.1° each, as fine as the map shows the planet at its nearest. */
export const GROUND_SIDE = 512;

const grounds = new Map<number, Ground | 'making'>();
const told = new Set<() => void>();

/** A world's ground if it has been made; else null, and it is made, once (`onGround` says when). */
export function groundOf(seed: number): Ground | null {
  const g = grounds.get(seed);
  if (g === 'making') return null;
  if (g) return g;
  if (typeof Worker === 'undefined') return null;
  grounds.set(seed, 'making');
  const worker = new Worker(new URL('./groundWorker.ts', import.meta.url), { type: 'module' });
  worker.onmessage = (e: MessageEvent<FromGround>) => {
    grounds.set(seed, e.data);
    worker.terminate();
    for (const f of told) f();
  };
  worker.onerror = () => {
    worker.terminate();
    grounds.delete(seed);
  };
  worker.postMessage({ seed, side: GROUND_SIDE } satisfies ToGround);
  return null;
}
/** Told each time a ground has come; returns what stops it. */
export function onGround(f: () => void): () => void {
  told.add(f);
  return () => void told.delete(f);
}
