// The scene viewer's pure parts (web/viewer.html, a development page): the moment its sliders pick, and the
// gas giant it forces. Tested.
import {
  BIOMES, GIANT_KINDS, MOUNTS, RING_MATERIALS, ROCKS, STAR_LAYOUT_NAMES, STELLAR_KIND_NAMES, STILL, WEATHERS, EARTH_ENVIRONMENT, environmentSchema, giantChoiceSchema, planetGiant,
  type Environment, type GasGiant, type GiantKind, type RingMaterial,
} from '@stargate/shared';
import { TWEAKS, tweakFields, tweakPath, tweaksOfFields, type WeatherTweaks } from '../lib/weatherTweaks.ts';

/**
 * The server time at a planet hour (0-24) of a day `days` from today's (moons move from day to day): the
 * planet's own day length and offset, so the sky shows exactly that hour.
 */
export function timeAt(env: Environment, hour: number, days: number, now = Date.now()): number {
  const dayMs = env.day.minutes * 60_000;
  const today = Math.floor(now / dayMs + env.day.offset);
  return (today + days + hour / 24 - env.day.offset) * dayMs;
}

/** A giant's rings as the full planet editor chooses them: none, or of a material, a width and an openness (each absent: rolled). */
export type RingsChoice = 'none' | { material?: RingMaterial; width?: number; open?: number };

/**
 * What the viewer asks of the gas giant: the seed's (or the world's, set by hand in the full editor), none, or one of
 * a kind placed by hand, with the parts the full editor offers (its colour, its storm, its rings; each absent: rolled).
 */
export type GiantChoice =
  | { mode: 'seed' }
  | { mode: 'none' }
  | { mode: 'kind'; kind: GiantKind; size: number; altitude: number; across: number; tilt: number; color?: string; storm?: boolean; rings?: RingsChoice };

/** The giant's size limits in the full editor (environment.ts giantChoiceSchema), px on a full-size screen. */
export const GIANT_SIZE: [number, number] = [45, 620];

/**
 * The giant to draw for a choice: undefined lets the scene use the planet's. One of a kind is the one the full planet
 * editor would give this planet (planetGiant: its bands from the seed, the chosen parts over them), then placed by
 * hand, where it stays (the seed's giants move: giant.ts `motion`).
 */
/** A giant choice as the environment's (its parts; 'none'), or undefined for the planet's own. */
function chosenGiant(choice: GiantChoice): Environment['giant'] | undefined {
  if (choice.mode === 'seed') return undefined;
  if (choice.mode === 'none') return 'none';
  const size = Math.min(GIANT_SIZE[1], Math.max(GIANT_SIZE[0], choice.size));
  return { kind: choice.kind, size, tilt: choice.tilt, ...(choice.color ? { color: choice.color } : {}), ...(choice.storm === undefined ? {} : { storm: choice.storm }), ...(choice.rings === undefined ? {} : { rings: choice.rings }) };
}

/**
 * The planet's world with the giant chosen in the viewer in it, so its star system has it: the gate's world a moon of
 * that giant (or of none), on the map and in the facts as in the sky.
 */
export function withGiant(env: Environment, choice: GiantChoice): Environment {
  const parts = chosenGiant(choice);
  // (Earth has none: asked for none, it is still Earth.)
  if (parts === undefined || (parts === 'none' && env.world === 'earth')) return env;
  return { ...env, world: 'chosen', giant: parts };
}

/**
 * A world changed here from Earth's: still Earth, its sky the real one, while its Sun, its size, its Moon, its day and its
 * year are its own (its land, its air and its gate's latitude may be changed); otherwise one set by hand. Also what a link
 * gives back, its figures rounded: Earth's own again.
 */
export function earthOrNot(env: Environment): Environment {
  const { star, day, year, moons } = EARTH_ENVIRONMENT;
  const same = (a: number | undefined, b: number) => a !== undefined && Math.abs(a - b) < 1e-4 * Math.max(1, b);
  const its = !env.stars && !env.body && env.star.temperature === star.temperature && env.star.insolation === star.insolation && env.moons === moons && env.day.locked === undefined && env.day.minutes === day.minutes && same(env.day.offset, day.offset) && same(env.year?.hours, year!.hours) && same(env.year?.offset, year!.offset) && Math.abs(env.year!.tilt - year!.tilt) < 0.05;
  if (its) return { ...env, day: { ...day, latitude: env.day.latitude }, year: year!, giant: 'none', world: 'earth' };
  return { ...env, world: 'chosen' };
}

export function giantFor(choice: GiantChoice, seed = 1, env?: Environment): GasGiant | null | undefined {
  if (choice.mode === 'seed') return undefined;
  if (choice.mode === 'none') return null;
  const world = withGiant(env ?? ({} as Environment), choice);
  const g = planetGiant(seed, world)!;
  return { ...g, altitude: choice.altitude, across: choice.across, motion: STILL };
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
  if (c.mode !== 'kind' || !GIANT_KINDS.includes(c.kind) || !num(c.size, 10, 1000) || !num(c.altitude, -90, 90) || !num(c.across, -1, 1) || !num(c.tilt, -90, 90)) return false;
  // Its parts, checked as the server checks the full editor's.
  const parts = { ...(c.color === undefined ? {} : { color: c.color }), ...(c.storm === undefined ? {} : { storm: c.storm }), ...(c.rings === undefined ? {} : { rings: c.rings }) };
  const keys = Object.keys(c).filter((k) => !['mode', 'kind', 'size', 'altitude', 'across', 'tilt', 'color', 'storm', 'rings'].includes(k));
  return keys.length === 0 && giantChoiceSchema.safeParse(parts).success;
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
export type ShortView = Omit<SharedView, 'env'> & { env: Environment | null; water?: Water; tweaks?: WeatherTweaks };

/** Puddles set by hand (the viewer's puddle tool): how full, the flood, the rain on them (each 0 to 1). */
export type Water = { puddles: number; flood: number; rain: number };

const GAS_ORDER = ['n2', 'o2', 'ar', 'co2', 'ch4', 'h2o', 'so2'] as const;

/**
 * A placed giant's parts in a short link, when any is chosen: `p`, its colour (hex, `x` rolled), its storm (`1`, `0`,
 * `x`), its rings (`n` none, `x` rolled, else its material's number or `d` rolled), their width and openness (`x` rolled).
 */
function giantParts(g: Extract<GiantChoice, { mode: 'kind' }>): string[] {
  if (g.color === undefined && g.storm === undefined && g.rings === undefined) return [];
  const r = g.rings;
  const ring = r === undefined ? ['x', 'x', 'x'] : r === 'none' ? ['n', 'x', 'x'] : [r.material ? String(RING_MATERIALS.indexOf(r.material)) : 'd', r.width === undefined ? 'x' : short(r.width, 2), r.open === undefined ? 'x' : short(r.open, 2)];
  return ['p', g.color ? g.color.slice(1).toLowerCase() : 'x', g.storm === undefined ? 'x' : g.storm ? '1' : '0', ...ring];
}
const b36 = (n: number) => Math.round(n).toString(36);
/** A number in few characters: `digits` significant ones, no trailing zeros ("0.25", "1.8e-6", "-12.5"). */
const short = (n: number, digits = 3) => String(+n.toPrecision(digits));

/**
 * A star system set by hand in a link's field: its layout, then each star (its kind, and a main-sequence star's
 * temperature base 36 or a black hole's disc, d, e (edge on), f (face on) or q (quiet)), then its separation in thousandths of an AU base 36; `.` between them, `-` within
 * a star ("0.0-4gk" is one Sun-like star, "2.0-2e4.9-d.s2kw" a red dwarf with a black hole and its disc 100 AU away).
 */
function starsField(stars: NonNullable<Environment['stars']>): string {
  const each = stars.stars.map((c) => {
    const kind = STELLAR_KIND_NAMES.indexOf(c.kind);
    return c.kind === 'main' && c.temperature !== undefined ? `${kind}-${b36(c.temperature)}` : c.kind === 'black hole' && c.disc !== undefined ? `${kind}-${!c.disc ? 'q' : c.view === 'face' ? 'f' : c.view === 'edge' ? 'e' : 'd'}` : String(kind);
  });
  return [String(STAR_LAYOUT_NAMES.indexOf(stars.layout)), ...each, ...(stars.separation !== undefined ? [`s${b36(stars.separation * 1000)}`] : [])].join('.');
}

/** A link's star system back (checked by the environment's schema with the rest), or null if it isn't one. */
function starsOf(field: string): Environment['stars'] | null {
  const [layoutIndex, ...rest] = field.split('.');
  const layout = STAR_LAYOUT_NAMES[Number(layoutIndex)];
  if (!layout) return null;
  let separation: number | undefined;
  const stars: NonNullable<Environment['stars']>['stars'] = [];
  for (const part of rest) {
    if (part.startsWith('s')) {
      if (!/^s[0-9a-z]+$/.test(part)) return null;
      separation = parseInt(part.slice(1), 36) / 1000;
      continue;
    }
    const [k, extra] = part.split('-');
    const kind = STELLAR_KIND_NAMES[Number(k)];
    if (!kind) return null;
    if (extra === undefined) stars.push({ kind });
    else if (kind === 'main' && /^[0-9a-z]+$/.test(extra)) stars.push({ kind, temperature: parseInt(extra, 36) });
    else if (kind === 'black hole' && ['d', 'q', 'e', 'f'].includes(extra)) stars.push({ kind, disc: extra !== 'q', ...(extra === 'e' ? { view: 'edge' as const } : extra === 'f' ? { view: 'face' as const } : {}) });
    else return null;
  }
  return { layout, stars, ...(separation !== undefined ? { separation } : {}) };
}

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
    ...(g.mode === 'seed' ? ['s'] : g.mode === 'none' ? ['n'] : [String(GIANT_KINDS.indexOf(g.kind)), b36(g.size), short(g.altitude), short(g.across, 2), short(g.tilt), ...giantParts(g)]),
    // Puddles set by hand, when they are (older links have none: the weather's own).
    ...(view.water ? ['w', short(view.water.puddles, 2), short(view.water.flood, 2), short(view.water.rain, 2)] : []),
    // The weather set by hand, when any of it is (lib/weatherTweaks.ts; older links have none).
    ...tweakFields(view.tweaks),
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
      // A tidally locked world's place rides with its latitude (older links have none).
      e.day.locked !== undefined ? `${short(e.day.latitude)}l${short(e.day.locked)}` : short(e.day.latitude),
      String(e.moons),
      // The biome's look (absent: by seed), then the year set by hand (absent: the planet's own), then the planet's
      // radius set by hand (absent: its seed's), then its stars set by hand (absent: the seed's). Older links end
      // before them.
      e.variant ?? 'x',
      ...(e.year ? [short(e.year.hours, 4), short(e.year.tilt), short(e.year.offset, 4)] : ['x', 'x', 'x']),
      ...(e.body || e.stars ? [e.body ? short(e.body.radius, 3) : 'x'] : []),
      ...(e.stars ? [starsField(e.stars)] : []),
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
    const placed: Extract<GiantChoice, { mode: 'kind' }> = { mode: 'kind', kind, size: int36(f[i + 1]), altitude: real(f[i + 2]), across: real(f[i + 3]), tilt: real(f[i + 4]) };
    i += 4;
    if (f[i + 1] === 'p') {
      const [color, storm, ring, width, open] = f.slice(i + 2, i + 7);
      if (storm === undefined || !['x', '0', '1'].includes(storm)) return null;
      if (color !== 'x') placed.color = `#${color}`;
      if (storm !== 'x') placed.storm = storm === '1';
      if (ring === 'n') placed.rings = 'none';
      else if (ring !== 'x') {
        const material = ring === 'd' ? undefined : RING_MATERIALS[Number(ring)];
        if (ring !== 'd' && !material) return null;
        placed.rings = { ...(material ? { material } : {}), ...(width !== 'x' ? { width: real(width) } : {}), ...(open !== 'x' ? { open: real(open) } : {}) };
      }
      i += 6;
    }
    giant = placed;
  }
  i++;
  let water: Water | undefined;
  if (f[i] === 'w') {
    const [puddles, flood, rain] = [real(f[i + 1]), real(f[i + 2]), real(f[i + 3])];
    if (![puddles, flood, rain].every((v) => v >= 0 && v <= 1)) return null;
    water = { puddles, flood, rain };
    i += 4;
  }
  let tweaks: WeatherTweaks | undefined;
  if (f[i] === 't') {
    let end = i + 1;
    while (f[end] !== undefined && f[end] !== 'e') end++;
    const read = tweaksOfFields(f.slice(i + 1, end));
    if (!read) return null;
    tweaks = read;
    i = end;
  }
  let env: Environment | null = null;
  if (f[i] === 'e') {
    const v = f.slice(i + 1);
    if (![22, 23, 26, 27, 28].includes(v.length)) return null;
    const stars = v[27] === undefined ? undefined : starsOf(v[27]);
    if (stars === null) return null;
    const gases = Object.fromEntries(GAS_ORDER.map((gas, k) => [gas, real(v[6 + k])]));
    const parsed = environmentSchema.safeParse({
      biome: BIOMES[Number(v[0])],
      ...(v[1] === 'x' ? {} : { rock: ROCKS[Number(v[1])] }),
      mount: MOUNTS[Number(v[2])],
      detail: real(v[3]),
      sky: v[4] === '1' ? 'painted' : 'atmosphere',
      atmosphere: { pressure: real(v[5]), gases, dust: real(v[13]), haze: real(v[14]), clouds: real(v[15]) },
      star: { temperature: int36(v[16]), insolation: real(v[17]) },
      day: { minutes: int36(v[18]), offset: real(v[19]), latitude: real(v[20]?.split('l')[0]), ...(v[20]?.includes('l') ? { locked: real(v[20].split('l')[1]) } : {}) },
      moons: Number(v[21] ?? NaN),
      ...(v[22] && v[22] !== 'x' ? { variant: v[22] } : {}),
      ...(v[23] && v[23] !== 'x' ? { year: { hours: real(v[23]), tilt: real(v[24]), offset: real(v[25]) } } : {}),
      ...(v[26] && v[26] !== 'x' ? { body: { radius: real(v[26]) } } : {}),
      ...(stars ? { stars } : {}),
    });
    if (!parsed.success) return null;
    const world = earthOrNot(parsed.data);
    env = world.world === 'earth' ? world : parsed.data;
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
  return { planetId: planetId || null, seed, env, at, weather, giant, open, chevrons, frame, ...(water ? { water } : {}), ...(tweaks ? { tweaks } : {}) };
}

// ------------------------------------------------------------------------------------------ presets

/** What a preset holds: the viewer's choices (its Settings), whatever their shape (checked where they are used). */
export type Preset<T> = { name: string; settings: T; saved: number };

/** A preset's name: trimmed, single-spaced, at most 40 characters (empty: not one). */
export const presetName = (name: string) => name.replace(/\s+/g, ' ').trim().slice(0, 40);

/**
 * The presets kept in this browser, from their stored text: a list of named settings, the broken or foreign entries
 * left out (anything can be in a browser's storage), each name once, by name.
 */
export function readPresets<T>(text: string | null, valid: (settings: unknown) => settings is T): Preset<T>[] {
  let raw: unknown;
  try {
    raw = JSON.parse(text ?? '[]');
  } catch {
    return [];
  }
  if (!Array.isArray(raw)) return [];
  const out = new Map<string, Preset<T>>();
  for (const p of raw as Record<string, unknown>[]) {
    if (!p || typeof p !== 'object' || typeof p.name !== 'string' || !presetName(p.name) || !valid(p.settings)) continue;
    out.set(presetName(p.name), { name: presetName(p.name), settings: p.settings, saved: typeof p.saved === 'number' ? p.saved : 0 });
  }
  return [...out.values()].sort((a, b) => a.name.localeCompare(b.name));
}

/** The presets with one saved under its name (a name already used: replaced). */
export function savePreset<T>(presets: Preset<T>[], name: string, settings: T, now = Date.now()): Preset<T>[] {
  const n = presetName(name);
  if (!n) return presets;
  return [...presets.filter((p) => p.name !== n), { name: n, settings, saved: now }].sort((a, b) => a.name.localeCompare(b.name));
}

/** The parts of a view the viewer's controls show, one value per control (what is compared to find what changed). */
export type ViewParts = {
  planetId: number | null;
  seed: number;
  live: boolean;
  weather: string;
  giant: GiantChoice;
  open: boolean;
  chevrons: number;
  frame: string;
  water: Water & { on: boolean };
  gl: boolean | null;
  aurora?: string;
  /** Kept physically possible (shared limits.ts; absent: yes). */
  possible?: boolean;
  /** The weather set by hand (lib/weatherTweaks.ts). */
  tweaks?: WeatherTweaks;
};

const round = (v: number, digits: number) => String(Math.round(v * 10 ** digits) / 10 ** digits);

/**
 * Each control's value for a view: `env` the conditions it shows (the planet's own when not edited), `picked` its
 * hour and day. Keys are the controls' (SceneViewer marks a control changed when its value differs from the saved one).
 */
export function controlValues(v: ViewParts, env: Environment, picked: { hour: number; days: number }): Record<string, string> {
  const a = env.atmosphere;
  const g = v.giant.mode === 'kind' ? v.giant : null;
  const rings = g?.rings;
  const out: Record<string, string> = {
    planet: String(v.planetId ?? ''),
    seed: v.planetId === null ? String(v.seed) : '',
    biome: env.biome,
    variant: env.variant ?? '',
    rock: env.rock ?? '',
    mount: env.mount,
    detail: round(env.detail, 3),
    live: String(v.live),
    hour: v.live ? '' : round(picked.hour, 2),
    days: v.live ? '' : String(picked.days),
    dayLength: round(env.day.minutes, 1),
    latitude: round(env.day.latitude, 1),
    locked: env.day.locked === undefined ? '' : round(env.day.locked, 1),
    moons: String(env.moons),
    radius: env.body ? round(env.body.radius, 2) : '',
    possible: String(v.possible ?? true),
    // The year as set (the planet's own when absent: the seed's, or its giant's).
    yearHours: env.year ? round(env.year.hours, 2) : '',
    yearTilt: env.year ? round(env.year.tilt, 1) : '',
    yearPhase: env.year ? round(env.year.offset, 4) : '',
    weather: v.weather,
    waterOn: String(v.water.on),
    puddles: v.water.on ? round(v.water.puddles, 2) : '',
    flood: v.water.on ? round(v.water.flood, 2) : '',
    rain: v.water.on ? round(v.water.rain, 2) : '',
    sky: env.sky,
    pressure: round(a.pressure, 4),
    dust: round(a.dust, 3),
    haze: round(a.haze, 3),
    clouds: round(a.clouds, 3),
    starTemperature: round(env.star.temperature, 0),
    stars: env.stars ? JSON.stringify(env.stars) : '',
    insolation: round(env.star.insolation, 3),
    giant: v.giant.mode === 'kind' ? v.giant.kind : v.giant.mode,
    giantSize: g ? String(g.size) : '',
    giantAltitude: g ? String(g.altitude) : '',
    giantAcross: g ? String(g.across) : '',
    giantTilt: g ? String(g.tilt) : '',
    giantColor: g?.color ?? '',
    giantStorm: g?.storm === undefined ? '' : String(g.storm),
    rings: rings === undefined ? '' : rings === 'none' ? 'none' : (rings.material ?? 'rolled'),
    ringWidth: rings && rings !== 'none' && rings.width !== undefined ? String(rings.width) : '',
    ringOpen: rings && rings !== 'none' && rings.open !== undefined ? String(rings.open) : '',
    open: String(v.open),
    chevrons: v.open ? '' : String(v.chevrons),
    frame: v.frame,
    gl: String(v.gl),
    aurora: v.aurora ?? '',
  };
  for (const gas of GAS_ORDER) out[`gas:${gas}`] = round(a.gases[gas], 4);
  // Each number of the weather editor: its value set by hand, or none (the weather's own).
  for (const d of TWEAKS) {
    const t = v.tweaks?.[tweakPath(d)];
    out[`tw:${tweakPath(d)}`] = t === undefined ? '' : round(t, 4);
  }
  return out;
}

/** The controls whose values differ between two views (`controlValues` of each). */
export function changedControls(now: Record<string, string>, saved: Record<string, string>): Set<string> {
  return new Set(Object.keys(now).filter((k) => now[k] !== saved[k]));
}
