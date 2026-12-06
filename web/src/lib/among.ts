// What hangs and passes among the ranges (weather plan, phase 4; the owner's OK, 2026-12-06): each thing at its
// distance, drawn after the range it lies in front of and before the nearer one, in the land's own perspective
// (lib/terrain.ts: a kilometre at its distance), so a low cloud passes in front of the far mountains and behind the
// near hills. Low cloud lying along the mountains' slopes, a summit standing above it; smooth caps on the summits; an
// overcast's base swallowing their tops; fog in the valleys, thickest at dawn, burnt off by the morning sun; showers of
// rain or snow passing far off, as curtains; the clouds' shadows crossing the land on a sunny broken day.
// How much of each comes from the weather and the air's own humidity: its water against what it can hold at the warmth
// of the moment (shared limits.ts `saturation`), which sets how high rising air must go before it clouds (its lifting
// level): damp air over mountains clouds low on their slopes, a desert's not at all; a still damp night fogs the
// valleys. lib/glGround.ts draws them (its `among` pass), drifting with the low wind. Pure.
import { normalizedGases, saturation, seededRandom, surfaceTemperature, type Environment, type Rgb, type Weather } from '@stargate/shared';
import { rangeVeil } from './plumes.ts';
import type { Decks } from './skyDecks.ts';
import type { Range } from './terrain.ts';

const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
const smooth = (a: number, b: number, v: number) => {
  const t = clamp((v - a) / (b - a));
  return t * t * (3 - 2 * t);
};
const mix = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });
const unit = (c: Rgb): [number, number, number] => [clamp(c.r / 255), clamp(c.g / 255), clamp(c.b / 255)];

// ------------------------------------------------------------------------------------------ how much

/** How much of each there is now, 0 to 1 each. */
export type Among = {
  /** Low cloud lying along the mountains: how much of their length it hides. */
  bank: number;
  /** Smooth caps on the summits. */
  cap: number;
  /** The overcast's base over the mountains: how much of them it swallows, from the top down. */
  ceiling: number;
  /** Fog lying in the valleys. */
  valley: number;
  /** Showers passing far off: how many, how thick; how much of them is snow. */
  shower: number;
  snow: number;
  /** The clouds' shadows on the land while the sun shines: how dark, and the share of it they cover. */
  shadow: number;
  shaded: number;
};

export const NOTHING: Among = { bank: 0, cap: 0, ceiling: 0, valley: 0, shower: 0, snow: 0, shadow: 0, shaded: 0 };

/**
 * The air's relative humidity at `temperature` (°C), 0 to 1: its water (a Titan's methane) against what it can hold at
 * the planet's own mean warmth; through the year about the same (`season`: the season's mean temperature, the warmer
 * the more the ground and the sea give it), through the day more as it cools: a cold dawn's air is nearer full than the
 * same air at noon.
 */
export function humidityAt(env: Environment, temperature: number, season: number): number {
  const air = env.atmosphere;
  if (air.pressure < 0.003) return 0;
  const mean = surfaceTemperature(env);
  const gas = mean < -150 ? 'ch4' : 'h2o';
  const holds = (celsius: number) => saturation(gas, celsius + 273.15);
  return clamp(((air.pressure * normalizedGases(air)[gas]) / holds(mean)) * (holds(season) / holds(temperature)));
}

/** How high rising air clouds over the plain, km (Lawrence's fit to the lifting condensation level): none of it dry, all of it full. */
export function liftingLevel(humidity: number, temperature: number): number {
  return 0.1 * (20 + clamp(temperature, -40, 45) / 5) * (1 - clamp(humidity));
}

/**
 * The valleys' fog by the hour (0 to 24) and the sun's height (degrees): it gathers through the small hours, is
 * thickest at dawn and burns off as the sun climbs.
 */
export function dawnFog(hour: number, altitude: number): number {
  const h = hour > 14 ? hour - 24 : hour;
  return smooth(-1, 5, h) * (1 - smooth(8, 11.5, h)) * (1 - smooth(6, 26, altitude));
}

/** What the weather puts among the ranges, in an air of that `humidity` (`humidityAt`), at the planet's `hour`, the sun `altitude` degrees up. */
export function amongOf(w: Weather, env: Environment, decks: Pick<Decks, 'low' | 'mid' | 'convection'>, humidity: number, clock: { hour: number; altitude: number }): Among {
  // Too thin an air for cloud or rain (as the decks have it).
  if (env.atmosphere.pressure < 0.05) return NOTHING;
  const moist = smooth(0.25, 0.8, humidity);
  const wet = clamp((w.rain + w.snow) * 1.3);
  const low = decks.low.cover;
  const fair = 1 - smooth(0.6, 0.9, w.cover);
  const blown = clamp(w.dust + w.ash);
  // Damp air pushed up the slopes by the wind clouds on them, the more the cloudier the day; scud under rain.
  const upslope = moist * (0.12 + 0.5 * smooth(0.08, 0.5, w.cover)) * (0.5 + 0.5 * smooth(0.05, 0.3, w.wind));
  const dawn = dawnFog(clock.hour, clock.altitude);
  const bank = clamp(Math.max(upslope, 0.8 * smooth(0.15, 0.8, low), 0.6 * wet, 0.45 * moist * dawn) * (1 - 0.7 * blown));
  // Showers hang from a closed sky (a lone tower's rain is drawn with it: lib/glDecks.ts).
  const shower = smooth(0.02, 0.35, w.rain + w.snow) * smooth(0.45, 0.8, low);
  // Shadows need gaps in the cloud (and the sun: `amongLooks`), and air clear enough to see them in.
  const shaded = clamp(0.75 * decks.convection.share + 0.9 * low + 0.35 * decks.mid.cover);
  return {
    bank,
    cap: clamp(moist * smooth(0.04, 0.24, w.wind) * fair * (1 - wet) * (1 - blown)),
    ceiling: smooth(0.72, 1, low),
    valley: clamp(Math.max(0.9 * w.fog, 0.8 * smooth(0.6, 1, humidity) * (1 - smooth(0.25, 0.6, w.wind)) * dawn * (1 - 0.6 * smooth(0.5, 0.9, w.cover)), 0.35 * wet * moist)),
    shower,
    snow: shower > 0 ? clamp(w.snow / (w.rain + w.snow)) : 0,
    shadow: smooth(0.03, 0.16, shaded) * (1 - smooth(0.6, 0.92, shaded)) * (1 - clamp(1.6 * Math.max(w.fog, blown))),
    shaded,
  };
}

// ------------------------------------------------------------------------------------------ where

/** The space in front of a range, up to the next nearer one (worked out once a scene, `gapsOf`). Heights on the screen, px. */
export type Gap = {
  /** The range behind it (its index, far to near), how far that is and the next one (km), how high it stands (km). */
  range: number;
  distance: number;
  next: number;
  elevation: number;
  /** Its highest point, its skyline's mean, and the mean skyline of what stands in front of it. */
  top: number;
  mean: number;
  front: number;
  /** Where it ends at each side. */
  x0: number;
  x1: number;
  /** Its summits, the highest first: where, and how wide each is a third of the way down (half of it). */
  summits: { x: number; y: number; half: number }[];
  /** Whether cloud lies along it: mountains, not hills. */
  mountains: boolean;
};

type Skyline = Pick<Range, 'skyline' | 'distance' | 'elevation' | 'place'>;

const heightAt = (line: readonly (readonly [number, number])[], x: number): number => {
  if (line.length === 0) return Infinity;
  const step = line.length > 1 ? (line[line.length - 1]![0] - line[0]![0]) / (line.length - 1) : 1;
  const i = clamp(Math.round((x - line[0]![0]) / step), 0, line.length - 1);
  return line[i]![1];
};

/** A skyline's summits: its highest points, each the top of what stands at least a fifth of its relief round it, at most `count`. */
export function summitsOf(line: readonly (readonly [number, number])[], count = 4): Gap['summits'] {
  if (line.length < 5) return [];
  const ys = line.map((p) => p[1]);
  const top = Math.min(...ys);
  const relief = Math.max(...ys) - top;
  if (relief < 8) return [];
  const out: Gap['summits'] = [];
  const order = ys.map((_, i) => i).sort((a, b) => ys[a]! - ys[b]!);
  for (const i of order) {
    if (out.length >= count || ys[i]! > top + relief * 0.5) break;
    const [x, y] = line[i]!;
    // Down both ways to a third of the relief below it: its half width; a shoulder of one already taken is none.
    const down = (dir: 1 | -1) => {
      let j = i;
      while (line[j + dir] && line[j]![1] < y + relief * 0.33) j += dir;
      return Math.abs(line[j]![0] - x);
    };
    const half = (down(1) + down(-1)) / 2;
    if (out.some((s) => Math.abs(s.x - x) < (s.half + half) * 1.1)) continue;
    out.push({ x, y, half });
  }
  return out;
}

/** The spaces between the ranges (`ranges` far to near), the near ground's far edge at `ground` (px). */
export function gapsOf(ranges: readonly Skyline[], ground: number): Gap[] {
  return ranges.map((range, i) => {
    const line = range.skyline;
    const nearer = ranges.slice(i + 1);
    let sum = 0;
    let front = 0;
    for (const [x, y] of line) {
      sum += y;
      front += Math.min(ground, ...nearer.map((r) => heightAt(r.skyline, x)));
    }
    const n = Math.max(1, line.length);
    const top = line.reduce((m, [, y]) => Math.min(m, y), Infinity);
    return {
      range: i,
      distance: range.distance,
      next: nearer[0]?.distance ?? Math.min(0.2, range.distance * 0.5),
      elevation: range.elevation,
      top,
      mean: sum / n,
      front: front / n,
      x0: line[0]?.[0] ?? 0,
      x1: line[line.length - 1]?.[0] ?? 0,
      summits: range.place === 'far' || range.place === 'back' ? summitsOf(line) : [],
      mountains: (range.place === 'far' || range.place === 'back') && range.elevation >= 0.75,
    };
  });
}

// ------------------------------------------------------------------------------------------ what is drawn

export type AmongForm = 'bank' | 'fog' | 'ceiling' | 'curtain' | 'cap' | 'shade';

/** A thing among the ranges as drawn (lib/glGround.ts's `among` pass). */
export type AmongLook = {
  form: AmongForm;
  /** What it covers, px. */
  box: { x: number; y: number; w: number; h: number };
  /** A kilometre at its distance (px), counted across from `mid` (px) and up from `base` (px). */
  perKm: number;
  mid: number;
  base: number;
  /** How deep it is (km), how far apart its parts are (km), how much of its length they fill (0 to 1), how soft its edge (a share of its depth). */
  thick: number;
  cell: number;
  cover: number;
  soft: number;
  /** A cap's middle and half axes (px). */
  lens: [number, number, number, number];
  /** Its colours in the light of the hour, veiled by the air between (0 to 1): its sunlit side, its body, its shade. */
  lit: [number, number, number];
  body: [number, number, number];
  shade: [number, number, number];
  opacity: number;
  /** The sun's direction (right, up, ahead) and how much of it shows. */
  sun: [number, number, number, number];
  /** The wind that carries it (km/s: right, ahead), how far what falls from it is blown sideways (km across a km down), its own number. */
  wind: [number, number];
  slant: number;
  seed: number;
};

/** What they are made from besides the weather: the view, the light and the colours of the moment (0 to 255). */
export type AmongScene = {
  seed: number;
  width: number;
  horizon: number;
  /** Pixels a radian of the land's view (lib/terrain.ts LAND_FOCAL, and the narrow screens' scale). */
  focal: number;
  /** The clouds' base (km) and the low wind (km/s: right, ahead), the clouds' cells (km). */
  decks: Pick<Decks, 'low' | 'convection'>;
  sun: readonly [number, number, number];
  sunShows: number;
  cloud: { lit: Rgb; body: Rgb; shade: Rgb };
  /** The low sun's colour and how much of it the low clouds take (0 to 1). */
  sunset: Rgb;
  dusk: number;
  fog: Rgb;
  haze: Rgb;
  aerial: number;
  /** The air's humidity and warmth: how high its cloud forms. */
  humidity: number;
  temperature: number;
};

/** What is laid after each range (its index: the array's), in front of it and behind the next: first its clouds' shadows. */
export function amongLooks(among: Among, gaps: readonly Gap[], scene: AmongScene): AmongLook[][] {
  const { focal, horizon, decks } = scene;
  const wind = decks.low.wind;
  const speed = Math.hypot(wind[0], wind[1]);
  const mid = scene.width / 2;
  // Under a dark overcast they are as dark as it is.
  const gloom = decks.low.dark * smooth(0.5, 1, decks.low.cover);
  const grey = { r: scene.cloud.shade.r * (1 - 0.25 * gloom), g: scene.cloud.shade.g * (1 - 0.25 * gloom), b: scene.cloud.shade.b * (1 - 0.25 * gloom) };
  const lit = mix(mix(scene.cloud.lit, scene.cloud.body, gloom), scene.sunset, 0.7 * scene.dusk);
  const body = mix(mix(scene.cloud.body, grey, 0.75 * gloom), scene.sunset, 0.35 * scene.dusk);
  const sun: AmongLook['sun'] = [scene.sun[0], scene.sun[1], scene.sun[2], scene.sunShows];
  const colors = (distance: number, k: { lit: Rgb; body: Rgb; shade: Rgb } = { lit, body, shade: grey }) => {
    const veil = rangeVeil(scene.aerial, 1 - Math.exp(-distance / 25));
    const veiled = (c: Rgb) => unit(mix(c, scene.haze, veil));
    return { lit: veiled(k.lit), body: veiled(k.body), shade: veiled(k.shade) };
  };
  const look = (form: AmongForm, distance: number, part: Partial<AmongLook> & Pick<AmongLook, 'box' | 'base' | 'thick' | 'cell' | 'cover' | 'opacity'>, salt: number): AmongLook => ({
    form,
    perKm: focal / distance,
    mid,
    soft: 0.2,
    lens: [0, 0, 1, 1],
    ...colors(distance),
    sun,
    wind: [wind[0], wind[1]],
    slant: 0,
    seed: (scene.seed * 31 + salt * 977) % 9973,
    ...part,
  });
  // How high the air clouds over the plain now, km: its lifting level, never above the low deck's own height by much.
  const level = clamp(liftingLevel(scene.humidity, scene.temperature), 0.4, Math.max(0.6, decks.low.height * 2));
  return gaps.map((gap, i) => {
    const out: AmongLook[] = [];
    const span = { x: Math.max(0, gap.x0), w: Math.min(scene.width, gap.x1) - Math.max(0, gap.x0) };
    const shown = gap.front - gap.top;
    const veil = rangeVeil(scene.aerial, 1 - Math.exp(-gap.distance / 25));
    // The clouds' shadows on it, as wide as its distance makes them (a low sun's lost in the light of the sky).
    const shadow = among.shadow * scene.sunShows * smooth(0.07, 0.37, scene.sun[1]);
    if (shadow > 0.02) {
      // (Of one size whatever the weather, as are the banks' distances below: stretched by it they slid over the land.)
      const cell = clamp(decks.low.cell * 2, 2.6, 8);
      out.push(
        look('shade', gap.distance, { box: { x: span.x, y: gap.top - 12, w: span.w, h: horizon * 1.35 - gap.top + 12 }, base: horizon, thick: 1, cell, cover: among.shaded, soft: 0.22, opacity: 0.45 * shadow * (1 - 0.75 * veil) }, 1),
      );
    }
    if (gap.mountains && shown > 14) {
      const at = (share: number) => gap.front + (gap.top - gap.front) * share;
      // The overcast's base: its tops gone into it, the more of them the lower and wetter it is.
      if (among.ceiling > 0.02) {
        const base = at(0.95 - 0.6 * among.ceiling);
        const distance = gap.distance * 0.9;
        const depth = (0.35 * shown) / (focal / distance);
        out.push(look('ceiling', distance, { box: { x: span.x, y: 0, w: span.w, h: gap.front + 4 }, base, thick: depth, cell: Math.max(2, decks.low.cell * 2), cover: 1, opacity: among.ceiling }, 2));
      }
      // Smooth caps on the summits that rise above where the air clouds.
      if (among.cap > 0.03) {
        const random = seededRandom(scene.seed, 190 + i);
        for (const [n, s] of gap.summits.entries()) {
          const own = random();
          const high = ((horizon - s.y) / focal) * gap.distance;
          const shows = smooth(own * 0.75, own * 0.75 + 0.25, among.cap) * smooth(level * 0.8, level * 1.5, high);
          if (shows < 0.03) continue;
          const half = clamp(s.half * 1.25, 16, 120);
          const lean = speed > 0 ? (wind[0] / speed) * half * 0.18 : 0;
          // (Forming or going, it is thin and small before it is faint.)
          const deep = clamp(half * 0.2, 5, 18) * (0.5 + 0.5 * shows);
          out.push(
            look('cap', gap.distance, { box: { x: s.x + lean - half * 1.7, y: s.y - deep * 3, w: half * 3.4, h: deep * 6 }, base: s.y, thick: 0.4, cell: 1, cover: 1, lens: [s.x + lean, s.y + deep * 0.1, half * (0.6 + 0.4 * shows), deep], opacity: 0.95 * smooth(0, 0.6, shows) }, 10 + n),
          );
        }
      }
      // Cloud along the slopes: a far thin one near the mountains, then a nearer, bigger one lower down.
      if (among.bank > 0.03) {
        for (const [n, share, depth, part] of [[0, 0.6, 0.2, 0.8], [1, 0.3, 0.3, 1]] as const) {
          const base = at(share);
          // As far as a cloud that high would look there, between the range and the next one.
          const distance = clamp(((1.5 + 0.4 * (1 - n)) * focal) / Math.max(1, horizon - base), Math.max(gap.next * 1.4, gap.distance * 0.25), gap.distance * 0.95);
          const perKm = focal / distance;
          const thick = clamp((depth * shown) / perKm, 0.12, 0.6);
          out.push(
            look('bank', distance, { box: { x: span.x, y: base - thick * 2.1 * perKm, w: span.w, h: thick * 2.6 * perKm }, base, thick, cell: clamp(thick * 4.5, 1.2, 3), cover: clamp(among.bank * part), soft: 0.22, opacity: 0.94 }, 20 + n),
          );
        }
      }
    }
    // Showers passing beyond the nearer ranges.
    if (among.shower > 0.03 && i === 0) {
      const distance = clamp(Math.sqrt(gap.distance * Math.max(1.5, gap.next)), 4, 14);
      out.push(curtain(among, scene, distance, gap.front, look));
    }
    // Fog lying at its foot, its top swelling and sinking along it.
    if (among.valley > 0.03) {
      const deep = clamp((gap.front - gap.mean) * 0.75, 10, 70);
      const distance = Math.max(0.3, Math.sqrt(gap.distance * gap.next));
      const thickness = among.valley * (gap.range === gaps.length - 1 ? 0.6 : 1);
      const top = gap.front - deep * (0.35 + 0.65 * among.valley);
      out.push(
        look('fog', distance, {
          box: { x: span.x, y: top - deep * 0.6, w: span.w, h: gap.front - top + deep * 0.6 + 60 },
          base: top, thick: deep / (focal / distance), cell: clamp(distance * 0.35, 0.15, 4), cover: 1, opacity: clamp(1.15 * thickness, 0, 0.96),
          ...colors(distance, { lit: mix(scene.fog, scene.sunset, 0.45 * scene.dusk), body: scene.fog, shade: scene.fog }),
        }, 30),
      );
    }
    return out;
  });
}

/** A curtain of rain or snow under the clouds, `distance` km off, down to `foot` (px). */
function curtain(among: Among, scene: AmongScene, distance: number, foot: number, look: (form: AmongForm, distance: number, part: Partial<AmongLook> & Pick<AmongLook, 'box' | 'base' | 'thick' | 'cell' | 'cover' | 'opacity'>, salt: number) => AmongLook): AmongLook {
  const perKm = scene.focal / distance;
  const height = scene.decks.low.height;
  const top = Math.max(0, scene.horizon - height * 1.15 * perKm);
  const speed = scene.decks.low.wind[0];
  // Rain takes the light, snow gives it back: a grey veil, a paler one.
  const dark = { r: scene.cloud.shade.r * 0.86, g: scene.cloud.shade.g * 0.87, b: scene.cloud.shade.b * 0.9 };
  const body = mix(mix(dark, scene.haze, 0.2), scene.cloud.body, 0.6 * among.snow);
  return look('curtain', distance, {
    box: { x: 0, y: top, w: scene.width, h: foot + 12 - top },
    // (One or two across the view, however far they are.)
    base: scene.horizon, thick: height, cell: clamp(1150 / perKm, 2.5, 14), cover: clamp(0.25 + 0.6 * among.shower), soft: among.snow,
    lit: unit(mix(body, scene.sunset, 0.3 * scene.dusk)), body: unit(body), shade: unit(body),
    opacity: clamp(0.3 + 0.5 * among.shower),
    // Blown sideways as it falls: rain at some 8 m/s, snow at 1.5.
    // (The shear alone slants it: the wind carries its cloud along too.)
    slant: 0.3 * clamp(speed / (0.008 - 0.0055 * among.snow), -2, 2),
  }, 40);
}

/** The showers over a land with no range behind them (the open sea): out near the horizon. */
export function openCurtain(among: Among, scene: AmongScene): AmongLook | null {
  if (among.shower <= 0.03) return null;
  const made = amongLooks({ ...NOTHING, shower: among.shower, snow: among.snow }, [{ range: 0, distance: 14, next: 10, elevation: 0, top: scene.horizon, mean: scene.horizon, front: scene.horizon, x0: 0, x1: scene.width, summits: [], mountains: false }], scene);
  return made[0]?.[0] ?? null;
}

/** How fast what hangs there moves on the screen, px/s (a still air's only changes slowly): how often it needs drawing. */
export function amongSpeed(looks: readonly Pick<AmongLook, 'wind' | 'perKm' | 'opacity'>[]): number {
  let fastest = 0;
  for (const a of looks) if (a.opacity > 0.01) fastest = Math.max(fastest, (Math.abs(a.wind[0]) + 0.3 * Math.abs(a.wind[1])) * a.perKm);
  return fastest;
}
