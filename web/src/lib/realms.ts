// Under the sea and underground (the owner's request of 2026-12-05: an ocean world whose gate stands on its floor;
// caverns lit by what they hold): the sky's look (lib/atmosphere.ts SkyLook) turned into what the gate sees there.
// Under the sea, the water column: bright under its surface, deepening below, the daylight that reaches the floor
// filtered blue-green and dimmed with depth (a kelp forest's greener, the deep's almost nothing), the far floor lost in
// the blue. Underground, the cave's own light (its crystals' violet, its fungi's green, its magma's orange, a shaft's
// daylight, or almost none), its depths dark. Neither sees the sky's bodies, its clouds, its weather falling, nor the
// wet or the snow on the ground. Pure, tested (test/realms.test.ts).
import { seededRandom, variantOf, type Body, type Environment, type Rgb, type Variant } from '@stargate/shared';
import type { SkyLook } from './atmosphere.ts';
import type { WeatherLayers } from './weather.ts';

export type Realm = 'undersea' | 'cavern';

export const realmOf = (env: Pick<Environment, 'biome'>): Realm | null => (env.biome === 'undersea' ? 'undersea' : env.biome === 'cavern' || env.biome === 'icecave' ? 'cavern' : null);

/**
 * The sea by its look: the water's colour just under the surface and in the depths, what it lets through of each of
 * the light's channels (red goes first), how much of the daylight reaches the floor, how much the water veils the far
 * floor, how bright the surface shows overhead (white-lit shallows; the deep sees none of it) and how strongly the
 * daylight's rays fall through it.
 */
export const WATERS: Record<'coral' | 'kelp' | 'abyss', { color: Rgb; deep: Rgb; pass: [number, number, number]; through: number; aerial: number; surface: number; rays: number }> = {
  coral: { color: { r: 52, g: 178, b: 196 }, deep: { r: 22, g: 96, b: 146 }, pass: [0.72, 0.95, 1], through: 0.88, aerial: 0.55, surface: 0.4, rays: 1 },
  kelp: { color: { r: 44, g: 128, b: 116 }, deep: { r: 16, g: 58, b: 72 }, pass: [0.42, 0.85, 0.72], through: 0.5, aerial: 0.82, surface: 0.25, rays: 0.7 },
  abyss: { color: { r: 14, g: 40, b: 86 }, deep: { r: 3, g: 8, b: 24 }, pass: [0.14, 0.38, 0.85], through: 0.12, aerial: 0.92, surface: 0, rays: 0 },
};

const waterOf = (env: Environment, seed: number) => {
  const variant = variantOf(env, seed);
  return WATERS[(variant as keyof typeof WATERS) in WATERS ? (variant as keyof typeof WATERS) : 'coral'];
};

/** No light at all, as good as black: not quite 0, so that the gate's own light still finds each thing's colour (lib/glLand.ts). */
const PITCH: Rgb = { r: 1, g: 1, b: 1 };

/** A cave's own light by its look (0-255): what lights its walls when the sky can't (the owner's rule, 2026-12-08: nothing where nothing shines). */
export const CAVE_LIGHTS: Record<'crystals' | 'fungi' | 'magma' | 'dark', Rgb> = {
  crystals: { r: 66, g: 52, b: 92 },
  fungi: { r: 36, g: 70, b: 50 },
  magma: { r: 104, g: 50, b: 24 },
  dark: PITCH,
};

const css = (c: Rgb) => `rgb(${Math.round(Math.min(255, c.r))}, ${Math.round(Math.min(255, c.g))}, ${Math.round(Math.min(255, c.b))})`;
const scale = (c: Rgb, k: number): Rgb => ({ r: c.r * k, g: c.g * k, b: c.b * k });
const mix = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });
const lum = (c: Rgb) => (0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b) / 255;
const none = 'rgba(0, 0, 0, 0)';

/** How bright the day is above (0 to 1): the light the sky gives the land, as a share of an Earth noon's. */
export const daylight = (look: Pick<SkyLook, 'light'>) => Math.min(1, lum(look.light));

/** Nothing of the sky's own: no sun, no glows round it, no stars, no overcast. */
const skyless = (look: SkyLook): SkyLook => ({
  ...look,
  computedOpacity: 1,
  glow: { inner: none, outer: none },
  glow2: null,
  sun: { ...look.sun, opacity: 0, shows: 0 },
  stars: 0,
  wash: null,
  overcast: { color: look.overcast.color, opacity: 0 },
});

/** What the gate sees of the sky's look where it stands: under the sea, in a cavern, or the open sky as it is. */
export function realmLook(look: SkyLook, env: Environment, seed: number): SkyLook {
  const realm = realmOf(env);
  if (!realm) return look;
  const variant = variantOf(env, seed);
  if (realm === 'undersea') {
    const water = waterOf(env, seed);
    // The daylight under the surface, the light that reaches the floor (filtered, dimmed), the column between; the
    // far floor fading into the water's colour where the column meets it.
    const day = daylight(look);
    const k = day;
    const floor: Rgb = { r: look.light.r * water.pass[0] * water.through, g: look.light.g * water.pass[1] * water.through, b: look.light.b * water.pass[2] * water.through };
    const surface = scale(mix(water.color, { r: 235, g: 250, b: 255 }, water.surface), k);
    const far = scale(water.deep, k);
    return {
      ...skyless(look),
      stops: [
        { color: css(surface), at: 0 },
        { color: css(scale(water.color, k * (0.6 + 0.4 * water.through))), at: 30 },
        { color: css(scale(mix(water.color, water.deep, 0.6), k * (0.4 + 0.6 * water.through))), at: 70 },
        { color: css(far), at: 100 },
      ],
      light: floor,
      horizon: scale(mix(water.color, water.deep, 0.55), k * 1.1),
      aerial: water.aerial,
      veil: far,
      // The deep's glowing life shines as at night (it is always night there).
      night: water.surface === 0 ? 1 : look.night,
    };
  }
  // A cavern: lit by its own (a shaft: the daylight that falls in, half of it about the hall), its depths dark. An ice
  // cave by the daylight coming through its ice, blue (dark blue at night), its darkness bluer.
  const ice = env.biome === 'icecave';
  const own =
    variant === 'shaft' || variant === 'moulin'
      ? ice
        ? { r: look.light.r * 0.3, g: look.light.g * 0.4, b: look.light.b * 0.48 }
        : scale(look.light, 0.45)
      : variant === 'blue'
        ? { r: look.light.r * 0.14, g: look.light.g * 0.36, b: look.light.b * 0.62 }
        : variant === 'gloom'
          ? PITCH
          : variant === 'fumarole'
            ? CAVE_LIGHTS.magma
            : CAVE_LIGHTS[(variant as keyof typeof CAVE_LIGHTS) in CAVE_LIGHTS ? (variant as keyof typeof CAVE_LIGHTS) : 'dark'];
  return {
    ...skyless(look),
    stops: [
      { color: css(scale(own, 0.18)), at: 0 },
      { color: css(scale(own, 0.32)), at: 100 },
    ],
    light: own,
    horizon: scale(own, 0.22),
    aerial: 0.55,
    // Its glowing things shine as they do at night (a shaft's by day: its daylight's).
    night: variant === 'shaft' || variant === 'moulin' || variant === 'blue' ? look.night : 1,
  };
}

/** Nothing falls and no fog lies where the gate stands under the sea or underground: the sea's own haze instead. */
export function realmWeather(layers: WeatherLayers, look: SkyLook, env: Environment): WeatherLayers {
  const realm = realmOf(env);
  if (!realm) return layers;
  return { fog: { color: look.veil ?? look.horizon, far: 0, mid: 0, near: realm === 'undersea' ? 0.12 : 0, blown: 0 }, far: [], near: [] };
}

/** How strongly the daylight's rays fall through the water where the gate stands (0: none; the deep has none). */
export const waterRays = (look: Pick<SkyLook, 'light'>, env: Environment, seed: number) => daylight(look) * waterOf(env, seed).rays;

/**
 * How close a cavern's rock comes round its gate (the owner's request, 2026-12-05: some caves tight), by seed: 0 a wide
 * hall, its depths open beyond; else a chamber, from 0.3 (roomy) to 1 (the walls at the ring's sides, the vault low,
 * a near back wall with a passage on). About half the caverns are chambers. 0 for anything but a cavern.
 */
export const TIGHT_ODDS = 0.45;
export function caveCloseness(env: Pick<Environment, 'biome'>, seed: number): number {
  if (env.biome !== 'cavern' && env.biome !== 'icecave') return 0;
  const roll = seededRandom(seed, 163)();
  return roll < TIGHT_ODDS ? 0.3 + 0.7 * (1 - roll / TIGHT_ODDS) : 0;
}

/**
 * A cave's shaft of daylight (the owner's request, 2026-12-05: to follow the sun), from its opening in the vault down
 * to the floor: slanting away from the sun as far as its height and its place across the sky say (straight down with
 * the sun overhead), nearer the viewer when the sun is ahead of the view, fading away as the sun gets too low to
 * shine down the shaft (its depth by seed), always as wide as the hole. Its top (the opening's width), its foot (the
 * patch it lights on the floor), its rays (each a straight streak across it: where, how wide, how bright), how strong
 * it is (0 to 1: none once the sun is too low to shine down the shaft), the opening and its glare. Null at night.
 */
export type ShaftBeam = {
  top: { x: number; y: number; half: number; ry: number };
  /** The opening itself (its hole's radii) and how blown out the sky through it is (0 night to 1 day). */
  hole: { rx: number; ry: number; glare: number; outline: [number, number][] };
  foot: { x: number; y: number; half: number };
  rays: { at: number; width: number; strength: number }[];
  strength: number;
};
/** The share of a shaft's light left when no sun shows through the clouds overhead: the sky's own, through the hole. */
export const SHAFT_DIFFUSE = 0.3;

/**
 * A cave's shaft of daylight where the sun puts it. `sunShows`: how much of the sun shows through the open sky's clouds
 * (skyLook's `sun.opacity`): its direct light makes the bright beam, its streaks and the patch on the floor; under an
 * overcast or a storm only the sky's diffuse light falls through the hole, a dim column (it read as clear before).
 */
export function shaftBeam(opening: { x: number; y: number; rx: number; ry: number; floor: number; depth: number; outline?: [number, number][] }, sun: Body, seed: number, sunShows = 1): ShaftBeam | null {
  // The sky through the opening, blown out by day, from twilight on; nothing to draw at night.
  const glare = Math.min(1, Math.max(0, (sun.altitude + 6) / 12));
  if (glare <= 0) return null;
  const random = seededRandom(seed, 165);
  const up = Math.max(1e-3, Math.sin((sun.altitude * Math.PI) / 180));
  // The shaft is a hole through rock (its depth by seed, from 0.4 to 1.1 times its width's half): the lower the sun,
  // the farther its light is shifted between the shaft's two ends, and the less of it gets through; none once the
  // shift is the whole hole (the sun 11 to 29 degrees up, by the shaft). The beam fills the whole hole (the owner's
  // request): it keeps swinging as the sun goes down and fades away gradually, never stopping.
  const deep = 0.4 + 0.7 * seededRandom(seed, 166)();
  const shift = (deep * Math.cos((sun.altitude * Math.PI) / 180)) / up;
  const open = sun.altitude > 0 ? Math.max(0, 1 - shift / 2) : 0;
  const fade = Math.min(1, open / 0.5);
  const strength = fade * fade * (3 - 2 * fade);
  const lean = Math.max(-3.5, Math.min(3.5, -sun.across / up));
  const toward = Math.max(-1, Math.min(3, sun.ahead / up));
  // (`floor`: the nearest it can land and still be seen; farther off when the sun is behind the view.)
  const y = Math.min(opening.floor, Math.max(opening.floor - opening.depth * 0.3, opening.floor + (toward - 1) * opening.depth * 0.12));
  const direct = Math.min(1, Math.max(0, sunShows));
  const rays = Array.from({ length: 5 + Math.floor(random() * 3) }, () => ({ at: (random() - 0.5) * 1.6, width: 0.04 + random() * 0.1, strength: (0.15 + random() * 0.3) * direct }));
  return {
    top: { x: opening.x, y: opening.y, half: opening.rx * 0.95, ry: opening.ry * 0.95 },
    hole: { rx: opening.rx, ry: opening.ry, glare, outline: opening.outline ?? [] },
    foot: { x: opening.x + lean * (y - opening.y), y, half: opening.rx * (1.15 + 0.25 * Math.abs(lean)) },
    rays,
    strength: strength * (SHAFT_DIFFUSE + (1 - SHAFT_DIFFUSE) * direct),
  };
}

/**
 * The beam's outline: the opening's ellipse swept down to the patch it lights (the hull of the two), so it leaves the
 * opening by its own round rim and meets the floor round, never by a ruled line. A path.
 */
export function beamOutline(beam: ShaftBeam): string {
  const pts: [number, number][] = [];
  for (let i = 0; i < 32; i++) {
    const a = (i / 32) * 2 * Math.PI;
    pts.push([beam.top.x + Math.cos(a) * beam.top.half, beam.top.y + Math.sin(a) * beam.top.ry]);
    pts.push([beam.foot.x + Math.cos(a) * beam.foot.half, beam.foot.y + Math.sin(a) * beam.foot.half * 0.3]);
  }
  // Monotone chain: the convex hull, lower then upper.
  pts.sort((p, q) => p[0] - q[0] || p[1] - q[1]);
  const cross = (o: [number, number], a: [number, number], b: [number, number]) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
  const half = (list: [number, number][]) => {
    const out: [number, number][] = [];
    for (const p of list) {
      while (out.length >= 2 && cross(out[out.length - 2]!, out[out.length - 1]!, p) <= 0) out.pop();
      out.push(p);
    }
    out.pop();
    return out;
  };
  const hull = [...half(pts), ...half([...pts].reverse())];
  return `M${hull.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join('L')}Z`;
}

/** A cavern's look (its light), or a sea's, for what is drawn there: its variant. */
export const realmVariant = (env: Environment, seed: number): Variant => variantOf(env, seed);
