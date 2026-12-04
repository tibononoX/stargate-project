// The scene viewer's pure parts (web/viewer.html, a development page): the moment its sliders pick, and the
// gas giant it forces. Tested.
import { BIOMES, GIANT_KINDS, MOUNTS, ROCKS, STILL, WEATHERS, environmentSchema, gasGiant, type Environment, type GasGiant, type GiantKind } from '@stargate/shared';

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
  // Placed by hand: it stays exactly there (the seed's giants move: giant.ts `motion`).
  return { ...base, orbit, size: choice.size, altitude: choice.altitude, across: choice.across, tilt: choice.tilt, motion: STILL };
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

// ------------------------------------------------------------------------------------------ short links

/**
 * A shared view in a short link: `env` null when the planet's own conditions were not edited (the friend's
 * page rebuilds them from the planet or the seed, exactly as here).
 */
export type ShortView = Omit<SharedView, 'env'> & { env: Environment | null; water?: Water };

/** Puddles set by hand (the viewer's puddle tool): how full, the flood, the rain on them (each 0 to 1). */
export type Water = { puddles: number; flood: number; rain: number };

const GAS_ORDER = ['n2', 'o2', 'ar', 'co2', 'ch4', 'h2o', 'so2'] as const;
const b36 = (n: number) => Math.round(n).toString(36);
/** A number in few characters: `digits` significant ones, no trailing zeros ("0.25", "1.8e-6", "-12.5"). */
const short = (n: number, digits = 3) => String(+n.toPrecision(digits));

/**
 * A view as the part of a short link after `#`: version, planet, seed, moment (ms: exact), weather, gate,
 * screen, giant, then the conditions only if edited; numbers base 36 or rounded, joined by `_` (all safe in a
 * link as they are). `frames`: the viewer's screen sizes, by index.
 */
export function encodeShort(view: ShortView, frames: readonly string[]): string {
  const g = view.giant;
  const fields = [
    '1',
    b36(view.planetId ?? 0),
    b36(view.seed),
    b36(view.at),
    String(view.weather ? WEATHERS.indexOf(view.weather as never) + 1 : 0),
    view.open ? 'o' : String(view.chevrons),
    String(Math.max(0, frames.indexOf(view.frame))),
    ...(g.mode === 'seed' ? ['s'] : g.mode === 'none' ? ['n'] : [String(GIANT_KINDS.indexOf(g.kind)), b36(g.size), short(g.altitude), short(g.across, 2), short(g.tilt)]),
    // Puddles set by hand, when they are (older links have none: the weather's own).
    ...(view.water ? ['w', short(view.water.puddles, 2), short(view.water.flood, 2), short(view.water.rain, 2)] : []),
  ];
  const e = view.env;
  if (e) {
    const a = e.atmosphere;
    fields.push(
      'e',
      String(BIOMES.indexOf(e.biome)),
      e.rock ? String(ROCKS.indexOf(e.rock)) : 'x',
      String(MOUNTS.indexOf(e.mount)),
      short(e.detail, 2),
      e.sky === 'painted' ? '1' : '0',
      short(a.pressure),
      ...GAS_ORDER.map((gas) => short(a.gases[gas])),
      short(a.dust, 2),
      short(a.haze, 2),
      short(a.clouds, 2),
      b36(e.star.temperature),
      short(e.star.insolation),
      b36(e.day.minutes),
      short(e.day.offset, 4),
      short(e.day.latitude),
      String(e.moons),
    );
  }
  return fields.join('_');
}

/** A short link's view back, checked as `decodeView`'s, or null if it isn't one. */
export function decodeShort(text: string, frames: readonly string[]): ShortView | null {
  const f = text.split('_');
  if (f[0] !== '1' || f.length < 8) return null;
  const int36 = (v: string | undefined) => (v !== undefined && /^[0-9a-z]+$/.test(v) ? parseInt(v, 36) : NaN);
  const real = (v: string | undefined) => (v !== undefined && /^-?[0-9.]+(e-?[0-9]+)?$/.test(v) ? Number(v) : NaN);
  let i = 7;
  let giant: GiantChoice;
  if (f[i] === 's') giant = { mode: 'seed' };
  else if (f[i] === 'n') giant = { mode: 'none' };
  else {
    const kind = GIANT_KINDS[Number(f[i])];
    if (!kind) return null;
    giant = { mode: 'kind', kind, size: int36(f[i + 1]), altitude: real(f[i + 2]), across: real(f[i + 3]), tilt: real(f[i + 4]) };
    i += 4;
  }
  i++;
  let water: Water | undefined;
  if (f[i] === 'w') {
    const [puddles, flood, rain] = [real(f[i + 1]), real(f[i + 2]), real(f[i + 3])];
    if (![puddles, flood, rain].every((v) => v >= 0 && v <= 1)) return null;
    water = { puddles, flood, rain };
    i += 4;
  }
  let env: Environment | null = null;
  if (f[i] === 'e') {
    const v = f.slice(i + 1);
    if (v.length !== 22) return null;
    const gases = Object.fromEntries(GAS_ORDER.map((gas, k) => [gas, real(v[6 + k])]));
    const parsed = environmentSchema.safeParse({
      biome: BIOMES[Number(v[0])],
      ...(v[1] === 'x' ? {} : { rock: ROCKS[Number(v[1])] }),
      mount: MOUNTS[Number(v[2])],
      detail: real(v[3]),
      sky: v[4] === '1' ? 'painted' : 'atmosphere',
      atmosphere: { pressure: real(v[5]), gases, dust: real(v[13]), haze: real(v[14]), clouds: real(v[15]) },
      star: { temperature: int36(v[16]), insolation: real(v[17]) },
      day: { minutes: int36(v[18]), offset: real(v[19]), latitude: real(v[20]) },
      moons: Number(v[21] ?? NaN),
    });
    if (!parsed.success) return null;
    env = parsed.data;
  } else if (f[i] !== undefined) return null;
  const planetId = int36(f[1]);
  const seed = int36(f[2]);
  const at = int36(f[3]);
  const weatherIndex = Number(f[4]);
  const weather = weatherIndex === 0 ? '' : WEATHERS[weatherIndex - 1];
  const frame = frames[Number(f[6])];
  const open = f[5] === 'o';
  const chevrons = open ? 7 : Number(f[5]);
  if (!(planetId >= 0) || !(seed >= 1) || !(at >= 0) || weather === undefined || !frame || !(chevrons >= 0 && chevrons <= 7) || !validGiant(giant)) return null;
  return { planetId: planetId || null, seed, env, at, weather, giant, open, chevrons, frame, ...(water ? { water } : {}) };
}
