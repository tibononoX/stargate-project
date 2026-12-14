// The grounds of worlds for Play in 3D's star system map (groundWorker.ts; the owner's requests, 2026-12-13) and its sky (docs/real-sky-plan/08 phase 2):
// a gate's world's, asked for by its seed, and its system's other planets' (each a world of our own generation: neighbours.ts), asked for by the gate's
// world's seed and their place in the system; made in workers of their own that end with them, kept for the visit (none kept in the browser). A gate's
// world's made ahead, in the background, for the world one is on, once its land has loaded (renderers.ts `prepareMapFor`: the owner's request, "so it
// doesn't just pop in view after a while when opening the map"): from the map the page already has, its six faces shared among a few workers, some 2 s.
// Another world's, when its system is shown: its map made first, in one worker. Its other planets' after (`later`), each in one worker, its map then a
// small cube (`NEIGHBOUR_SIDE`), some 2 s each; sooner when the map shows one big. One at a time, the last asked for first (the one on screen), what is
// asked for later after all the rest. Till one has come its world keeps the map's own look, and it fades in when it does (glMap.ts); in the sky, its light
// by its Environment.
import type { GlobeMap } from '../globeMap.ts';
import type { V3 } from '../heavens.ts';
import type { Placed } from '../place.ts';
import type { FromGround, ToGround } from './groundWorker.ts';

/**
 * A world's ground: its cube's six faces, each with its smaller copies, `side` texels a face; what takes a way of its ball onto its map (by columns); what
 * its ground reflects on the mean over its whole face (linear, by colour). `neighbour`: its place in its gate's world's system, if it is another planet there.
 */
export type Ground = { seed: number; neighbour: number | null; side: number; faces: Uint8ClampedArray[][]; frame: number[]; mean: V3 };
/** Texels a face's side: about 0.1° each, as fine as the map shows the planet at its nearest. */
export const GROUND_SIDE = 512;
/** A system's other planets': about 0.7° each (some 500 round its equator), as fine as the sky shows the nearest (some hundreds of pixels across). */
export const NEIGHBOUR_SIDE = 128;
/** A world's map and its gate's place, when the page has them (the world one is on: globe.ts `planet()`). */
export type Given = { map: GlobeMap; placed: Placed };

const keyOf = (seed: number, neighbour: number | null) => (neighbour === null ? `${seed}` : `${seed}:${neighbour}`);
const grounds = new Map<string, Ground>();
/** Asked for and not made yet, the last asked last (what is asked for `later` first); the one being made. */
type Job = { key: string; seed: number; neighbour: number | null; given: Given | null };
const asked: Job[] = [];
let making: string | null = null;
const told = new Set<() => void>();

/** A world's ground if it has been made, without asking for it. */
export const groundIf = (seed: number, neighbour: number | null = null): Ground | null => grounds.get(keyOf(seed, neighbour)) ?? null;

/** A gate's world's ground if it has been made; else null, and it is asked for (`onGround` says when it comes). */
export function groundOf(seed: number, given: Given | null = null): Ground | null {
  return ask(seed, null, given, false);
}
/** One of its system's other planets' (`index`: its place in it), the same; `later`: after all else asked for (the sky's, in the background). */
export function neighbourGroundOf(seed: number, index: number, later = false): Ground | null {
  return ask(seed, index, null, later);
}

function ask(seed: number, neighbour: number | null, given: Given | null, later: boolean): Ground | null {
  const key = keyOf(seed, neighbour);
  const g = grounds.get(key);
  if (g) return g;
  if (typeof Worker === 'undefined' || making === key) return null;
  const was = asked.findIndex((a) => a.key === key);
  // (Asked for later again: where it is. Asked for now: to the end of the line, made next.)
  if (was >= 0 && later) return null;
  if (was >= 0) given ??= asked.splice(was, 1)[0]!.given;
  const job = { key, seed, neighbour, given };
  if (later) asked.unshift(job);
  else asked.push(job);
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
  const { key, seed, neighbour, given } = job;
  making = key;
  const parts = sharedBy(given);
  const side = neighbour === null ? GROUND_SIDE : NEIGHBOUR_SIDE;
  const faces: Uint8ClampedArray[][] = [];
  let frame: number[] = [];
  const sum = [0, 0, 0, 0];
  let left = parts;
  const workers = Array.from({ length: parts }, (_, k) => {
    const worker = new Worker(new URL('./groundWorker.ts', import.meta.url), { type: 'module' });
    worker.onmessage = (e: MessageEvent<FromGround>) => {
      for (const f of e.data.faces) faces[f.face] = f.mips;
      frame = e.data.frame;
      e.data.light.forEach((v, c) => (sum[c]! += v));
      worker.terminate();
      if (--left > 0) return;
      const mean = [0, 1, 2].map((c) => sum[c]! / Math.max(1e-9, sum[3]!)) as unknown as V3;
      grounds.set(key, { seed, neighbour, side, faces, frame, mean });
      making = null;
      next();
      for (const f of told) f();
    };
    worker.onerror = () => {
      for (const w of workers) w.terminate();
      if (making === key) making = null;
      next();
    };
    worker.postMessage({ seed, neighbour, side, faces: [0, 1, 2, 3, 4, 5].filter((f) => f % parts === k), given } satisfies ToGround);
    return worker;
  });
}

/** Told each time a ground has come; returns what stops it. */
export function onGround(f: () => void): () => void {
  told.add(f);
  return () => void told.delete(f);
}
