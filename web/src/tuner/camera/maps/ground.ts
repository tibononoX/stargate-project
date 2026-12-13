// The grounds of gate's worlds for Play in 3D's star system map (groundWorker.ts; the owner's requests, 2026-12-13): asked for by seed, made in workers
// of their own that end with them, kept for the visit (none kept in the browser). Made ahead, in the background, for the world one is on, once its land
// has loaded (renderers.ts `prepareMapFor`: the owner's request, "so it doesn't just pop in view after a while when opening the map"): from the map the
// page already has, its six faces shared among a few workers, some 2 s. Another world's, when its system is shown: its map made first, in one worker. One
// at a time, the last asked for first (the one on screen). Till one has come its world keeps the map's own look, and it fades in when it does (glMap.ts).
import type { GlobeMap } from '../globeMap.ts';
import type { Placed } from '../place.ts';
import type { FromGround, ToGround } from './groundWorker.ts';

/** A world's ground: its cube's six faces, each with its smaller copies, `side` texels a face; and what takes a way of its ball onto its map (by columns). */
export type Ground = { seed: number; side: number; faces: Uint8ClampedArray[][]; frame: number[] };
/** Texels a face's side: about 0.1° each, as fine as the map shows the planet at its nearest. */
export const GROUND_SIDE = 512;
/** A world's map and its gate's place, when the page has them (the world one is on: globe.ts `planet()`). */
export type Given = { map: GlobeMap; placed: Placed };

const grounds = new Map<number, Ground>();
/** Asked for and not made yet, the last asked last; the one being made. */
const asked: { seed: number; given: Given | null }[] = [];
let making: number | null = null;
const told = new Set<() => void>();

/** A world's ground if it has been made, without asking for it. */
export const groundIf = (seed: number): Ground | null => grounds.get(seed) ?? null;

/** A world's ground if it has been made; else null, and it is asked for (`onGround` says when it comes). */
export function groundOf(seed: number, given: Given | null = null): Ground | null {
  const g = grounds.get(seed);
  if (g) return g;
  if (typeof Worker === 'undefined' || making === seed) return null;
  // (Asked again: to the end of the line, made next.)
  const was = asked.findIndex((a) => a.seed === seed);
  if (was >= 0) given ??= asked.splice(was, 1)[0]!.given;
  asked.push({ seed, given });
  next();
  return null;
}

/** Into how many workers a world's faces are shared when its map is given (else one, which makes it): as many as the processor spares, up to 3. */
const sharedBy = (given: Given | null) => (given ? Math.max(1, Math.min(3, (navigator.hardwareConcurrency || 4) - 2)) : 1);

/** The next one made, if none is being made. */
function next() {
  if (making !== null) return;
  const job = asked.pop();
  if (!job) return;
  const { seed, given } = job;
  making = seed;
  const parts = sharedBy(given);
  const faces: Uint8ClampedArray[][] = [];
  let frame: number[] = [];
  let left = parts;
  const workers = Array.from({ length: parts }, (_, k) => {
    const worker = new Worker(new URL('./groundWorker.ts', import.meta.url), { type: 'module' });
    worker.onmessage = (e: MessageEvent<FromGround>) => {
      for (const f of e.data.faces) faces[f.face] = f.mips;
      frame = e.data.frame;
      worker.terminate();
      if (--left > 0) return;
      grounds.set(seed, { seed, side: GROUND_SIDE, faces, frame });
      making = null;
      next();
      for (const f of told) f();
    };
    worker.onerror = () => {
      for (const w of workers) w.terminate();
      if (making === seed) making = null;
      next();
    };
    worker.postMessage({ seed, side: GROUND_SIDE, faces: [0, 1, 2, 3, 4, 5].filter((f) => f % parts === k), given } satisfies ToGround);
    return worker;
  });
}

/** Told each time a ground has come; returns what stops it. */
export function onGround(f: () => void): () => void {
  told.add(f);
  return () => void told.delete(f);
}
