// The scene viewer's pure parts (web/viewer.html, a development page): the moment its sliders pick, and the
// gas giant it forces. Tested.
import { GIANT_KINDS, WEATHERS, environmentSchema, gasGiant, type Environment, type GasGiant, type GiantKind } from '@stargate/shared';

/**
 * The server time at a planet hour (0-24) of a day `days` from today's (moons move from day to day): the
 * planet's own day length and offset, so the sky shows exactly that hour.
 */
export function timeAt(env: Environment, hour: number, days: number, now = Date.now()): number {
  const dayMs = env.day.minutes * 60_000;
  const today = Math.floor(now / dayMs + env.day.offset);
  return (today + days + hour / 24 - env.day.offset) * dayMs;
}

/** What the viewer asks of the gas giant: the seed's, none, or one of a kind placed by hand. */
export type GiantChoice =
  | { mode: 'seed' }
  | { mode: 'none' }
  | { mode: 'kind'; kind: GiantKind; size: number; altitude: number; across: number; tilt: number };

/** A giant of a kind, its bands, storm and rings taken from the first seed that rolls one. */
export function giantOfKind(kind: GiantKind): GasGiant {
  for (let seed = 1; seed < 100_000; seed++) {
    const g = gasGiant(seed);
    if (g?.kind === kind) return g;
  }
  throw new Error(`no ${kind} giant`);
}

/** The giant to draw for a choice: undefined lets the scene use the seed's. */
export function giantFor(choice: GiantChoice): GasGiant | null | undefined {
  if (choice.mode === 'seed') return undefined;
  if (choice.mode === 'none') return null;
  const base = giantOfKind(choice.kind);
  const orbit = choice.size >= 280 ? 'very close' : choice.size >= 120 ? 'close' : 'far';
  return { ...base, orbit, size: choice.size, altitude: choice.altitude, across: choice.across, tilt: choice.tilt };
}

export { GIANT_KINDS };

/**
 * A view to share (the scene viewer's share link): the planet (and its seed, in case the friend's list lacks
 * it), the conditions as edited (the whole environment), the moment (absolute: the same hour, day, moons and
 * weather whenever the link is opened), the weather, the giant, the gate, the screen.
 */
export type SharedView = {
  planetId: number | null;
  seed: number;
  env: Environment;
  at: number;
  weather: string;
  giant: GiantChoice;
  open: boolean;
  chevrons: number;
  frame: string;
};

/** A view as the part of a link after `#v=` (JSON in base64url: nothing is stored on the server). */
export function encodeView(view: SharedView): string {
  const bytes = new TextEncoder().encode(JSON.stringify(view));
  let bin = '';
  for (const b of bytes) bin += String.fromCharCode(b);
  return btoa(bin).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

const num = (v: unknown, lo: number, hi: number) => typeof v === 'number' && Number.isFinite(v) && v >= lo && v <= hi;

/** Whether a giant choice is one the viewer can draw. */
function validGiant(g: unknown): g is GiantChoice {
  const c = g as GiantChoice | null;
  if (!c || typeof c !== 'object') return false;
  if (c.mode === 'seed' || c.mode === 'none') return true;
  return c.mode === 'kind' && GIANT_KINDS.includes(c.kind) && num(c.size, 10, 1000) && num(c.altitude, -90, 90) && num(c.across, -1, 1) && num(c.tilt, -90, 90);
}

/**
 * A shared view back from its link, or null if it isn't one (a broken or foreign link). Anyone can write a
 * link: every part is checked (the environment by the server's own schema), nothing is taken on trust.
 */
export function decodeView(text: string): SharedView | null {
  try {
    const bin = atob(text.replace(/-/g, '+').replace(/_/g, '/'));
    const raw = JSON.parse(new TextDecoder().decode(Uint8Array.from(bin, (c) => c.charCodeAt(0)))) as Record<string, unknown>;
    const env = environmentSchema.safeParse(raw.env);
    if (!env.success) return null;
    if (!num(raw.seed, 1, 2 ** 31) || !num(raw.at, 0, 8.64e15) || !num(raw.chevrons, 0, 7)) return null;
    if (raw.planetId !== null && !num(raw.planetId, 1, 2 ** 31)) return null;
    if (raw.weather !== '' && !WEATHERS.includes(raw.weather as never)) return null;
    if (!validGiant(raw.giant) || typeof raw.open !== 'boolean' || typeof raw.frame !== 'string') return null;
    return {
      planetId: raw.planetId as number | null,
      seed: raw.seed as number,
      env: env.data,
      at: raw.at as number,
      weather: raw.weather as string,
      giant: raw.giant,
      open: raw.open,
      chevrons: raw.chevrons as number,
      frame: raw.frame,
    };
  } catch {
    return null;
  }
}

/** The viewer's hour and day (from today) that show a moment: the inverse of `timeAt`. */
export function hourAndDay(env: Environment, at: number, now = Date.now()): { hour: number; days: number } {
  const dayMs = env.day.minutes * 60_000;
  const days = at / dayMs + env.day.offset;
  const today = Math.floor(now / dayMs + env.day.offset);
  // Rounded past float noise (22:00 must not come back as 21:59).
  return { hour: Math.round((days - Math.floor(days)) * 24 * 1e6) / 1e6, days: Math.floor(days) - today };
}
