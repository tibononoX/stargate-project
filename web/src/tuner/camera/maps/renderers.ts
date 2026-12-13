// The star system maps' renderers, kept for the whole visit (the owner's request, 2026-12-06: opening the map froze the page
// for three quarters of a second in Floorp, each time: its shaders were compiled again). A map takes one and gives it back
// when it closes; one is made ready ahead of time (`prepareMap`), its programs compiled one by one with a pause between, after
// the scene's own: in Firefox the scene holds still while each compiles (lib/glProgram.ts), a fifth of a second at most.
// The game's has the galaxy too (lib/glGalaxy.ts): its programs after the map's, then its stars and its glow.
import { GALAXY_PROGRAMS } from '../../../lib/glGalaxy.ts';
import { MapRenderer, MAP_PROGRAMS } from './glMap.ts';
import { compiling, requestProgram } from '../../../lib/glProgram.ts';
import { groundIf, groundOf, onGround, type Given, type Ground } from './ground.ts';

/** The one waiting for a map, and how many maps are open. */
let free: MapRenderer | null = null;
let open = 0;
/** One being made ready: its canvas, till its programs are done or a map takes it as it is. */
let coming: HTMLCanvasElement | null = null;
let preparing = false;
/** Whether this page has the galaxy map. */
let galaxy = false;

function take(): MapRenderer | null {
  const r = free;
  free = null;
  if (r?.usable) return r;
  r?.dispose();
  const canvas = coming ?? document.createElement('canvas');
  coming = null;
  return MapRenderer.create(canvas);
}

/** A renderer for a map, ready or as near as there is; null without WebGL2. */
export function takeMapRenderer(): MapRenderer | null {
  const r = take();
  if (r) open++;
  return r;
}

/** Given back by a map that closes: the next one's. */
export function giveMapRenderer(r: MapRenderer) {
  open--;
  r.canvas.remove();
  if (!r.usable || free) return r.dispose();
  // (Its last picture gone: the next map may be another system's.)
  r.canvas.width = r.canvas.height = 1;
  free = r;
  if (ahead) free.warmGround(ahead);
}

/** The ground the next map opened will show first (the gate's world's one is on), sent to the renderer waiting for it before it is opened. */
let ahead: Ground | null = null;
const groundAhead = (g: Ground) => {
  ahead = g;
  free?.warmGround(g);
};

/**
 * All the next map opened needs, made ready in the background (Play in 3D, once its land has loaded: the owner's request, 2026-12-13): a renderer, its
 * programs and the galaxy's compiled one by one, and the gate's world's ground (`seed`; none for Earth, which has its own) baked from its map (`given`:
 * the page's) and sent to it.
 */
export function prepareMapFor(seed: number | null, given: Given | null = null): void {
  prepareMap(true);
  if (seed === null) return;
  const g = groundOf(seed, given);
  if (g) return groundAhead(g);
  const stop = onGround(() => {
    const made = groundIf(seed);
    if (!made) return;
    stop();
    groundAhead(made);
  });
}

let still: MapRenderer | null | undefined;
/** The one that draws every still picture of the page (features/StarMapStill.tsx), kept; another made ready for the maps if it took theirs. */
export function stillRenderer(): MapRenderer | null {
  if (still === undefined) {
    still = take();
    prepareMap();
  }
  return still;
}

/** How long after it is asked for, and between two programs, ms (Play in 3D asks once its land has loaded: no need to wait longer). */
const FIRST = 300;
const BETWEEN = 350;

/** A renderer made ready in the background for the next map opened, unless one is, or a map is open (it gives its own back); `withGalaxy`: the galaxy map's too. */
export function prepareMap(withGalaxy = false): void {
  galaxy ||= withGalaxy;
  if (preparing) return;
  preparing = true;
  const end = () => {
    preparing = false;
  };
  const step = (next: number) => {
    if (free || open > 0) return end();
    // (Taken since by the still picture, as it was: another, from the start.)
    if (!coming) next = 0;
    const canvas = (coming ??= document.createElement('canvas'));
    const gl = MapRenderer.context(canvas);
    if (!gl) {
      coming = null;
      return end();
    }
    // The scene's own first; then each of the map's, once the one before is done.
    if (compiling(gl)) return void setTimeout(step, 100, next);
    const programs = galaxy ? [...MAP_PROGRAMS, ...GALAXY_PROGRAMS] : MAP_PROGRAMS;
    if (next === programs.length) {
      coming = null;
      const made = (free = MapRenderer.create(canvas));
      if (ahead) made?.warmGround(ahead);
      // (Its stars and its glow, a tenth of a second later.)
      if (galaxy) setTimeout(() => made?.warmGalaxy(), 100);
      return end();
    }
    const ref = requestProgram(gl, ...programs[next]!);
    const done = () => {
      if (coming !== canvas || gl.isContextLost()) {
        if (coming === canvas) coming = null;
        step(0);
      } else if (ref.get() || ref.failed) setTimeout(step, BETWEEN, next + 1);
      else setTimeout(done, 50);
    };
    setTimeout(done, 50);
  };
  setTimeout(step, FIRST, 0);
}
