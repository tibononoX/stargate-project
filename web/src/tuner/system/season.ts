// A planet at one moment of its year (the owner's request, 2026-12-12: "a slider to preview seasons in the planet viewer"): how warm each place is
// then and how much it rains, from its climate's four moments (camera/climate.ts), drawn between them as waves, one a year and one twice a year; and
// its ground from space then (surface.ts): snow lying where it is under freezing, its seas and its lakes freezing over, its plants in that season's
// colours, Play in 3D's (camera/cover.ts tonesNow). Each place goes by its own year, not by its half of the planet: its leaves turn as it cools, fall
// as it gets cold, come back as it warms, so that the colours run from its poles to its equator and back, as on Earth; its savannas are green while
// their rains fall. Its ground is baked once, in its summer's leaves, with what this needs of each texel (`KEPT`): the graphics card lays the season
// over it at once (globeGl.ts: `SEASON_GLSL`, a change to one is a change to the other), as fast as the slider goes. Pure.
import { COVERS, southLater, tonesNow, TONES_EACH, type Cover } from '../camera/cover.ts';
import { MOMENTS } from '../camera/climate.ts';
import { CHANNELS, mapAt, type V3 } from '../camera/globeMap.ts';
import type { Made } from './made.ts';
import type { C3 } from './surface.ts';

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const mix = (a: number, b: number, t: number) => a + (b - a) * t;

/** A moment's share of each wave of a year (0: the middle of its north's summer), and how fast each rises then. */
const waveAt = (at: number): V3 => [Math.cos(2 * Math.PI * at), Math.sin(2 * Math.PI * at), Math.cos(4 * Math.PI * at)];
const riseAt = (at: number): V3 => [-Math.sin(2 * Math.PI * at), Math.cos(2 * Math.PI * at), -2 * Math.sin(4 * Math.PI * at)];
/** So many moments of a year are looked at for the most it reaches. */
const LOOKED = Array.from({ length: 16 }, (_, k) => waveAt(k / 16));
/**
 * Each cell's year as waves over its mean, four numbers a cell (as mapAt reads them): its summer's and winter's (its north's), its autumn's and
 * spring's, the one twice a year; then the most they come to. From its four moments: the middle of its north's summer, autumn, winter and spring;
 * they go through all four. `times`: as shares of its mean.
 */
export function wavesOf(moments: Float32Array, times = false): Float32Array {
  const out = new Float32Array(moments.length);
  for (let o = 0; o < moments.length; o += MOMENTS) {
    const [summer, autumn, winter, spring] = [moments[o]!, moments[o + 1]!, moments[o + 2]!, moments[o + 3]!];
    const k = times ? 4 / Math.max(1e-6, summer + autumn + winter + spring) : 1;
    const [a, b, c] = [(k * (summer - winter)) / 2, (k * (autumn - spring)) / 2, (k * (summer + winter - autumn - spring)) / 4];
    let most = 0;
    for (const w of LOOKED) most = Math.max(most, a * w[0] + b * w[1] + c * w[2]);
    [out[o], out[o + 1], out[o + 2], out[o + 3]] = [a, b, c, most];
  }
  return out;
}

/** The covers whose plants change with the season (cover.ts): the first three by their warmth, the savanna by its rain. */
export const CHANGING = ['woods', 'taiga', 'tundra', 'savanna'] as const satisfies readonly Cover[];
/** Whether it is a wood's canopy that changes, or an open land's plants (cover.ts `TONES_EACH`). */
const CANOPY: readonly boolean[] = [true, true, false, false];
/** What the savanna is painted in from space (surface.ts `paint`), between its green and its dry; the others in their own summer's tones. */
export const SAVANNA: C3 = [0.6, 0.53, 0.3];

/**
 * A planet's year for its viewer: its warmth's waves (°C) and its rain's (shares of its year's), a cell; how far its warmth goes from its mean at the
 * most, °C; whether its halves have seasons of their own (cover.ts southLater); how much its changing plants' colours are from what they are painted
 * in, three numbers each (0 to 1 a colour): its woods', its taiga's and its tundra's in autumn, in winter and in spring, then its savanna's dry and
 * green (`TINTS`).
 */
export type Year = { size: number; warmth: Float32Array; rain: Float32Array; most: number; halves: boolean; tints: Float32Array };
/** How many colours that is: three seasons of three plants, the savanna's two. */
export const TINTS = 3 * 3 + 2;
export function yearOfMade({ env, seed, map, steps }: Pick<Made, 'env' | 'seed' | 'map' | 'steps'>): Year {
  const warmth = wavesOf(steps.climate.seasons);
  let most = 0;
  for (let o = 0; o < warmth.length; o += CHANNELS) most = Math.max(most, warmth[o + 3]!);
  const [summer, autumn, winter, spring] = [0, 0.25, 0.5, 0.75].map((at) => tonesNow(env, seed, at)) as [Float32Array, Float32Array, Float32Array, Float32Array];
  const tints = new Float32Array(TINTS * 3);
  CHANGING.forEach((cover, i) => {
    const tone = (COVERS.indexOf(cover) * TONES_EACH + (CANOPY[i] ? 1 : 0)) * 3;
    const seasons = cover === 'savanna' ? [winter, summer] : [autumn, winter, spring];
    seasons.forEach((season, k) => {
      for (let c = 0; c < 3; c++) tints[(i * 3 + k) * 3 + c] = season[tone + c]! - (cover === 'savanna' ? SAVANNA[c]! : summer[tone + c]!);
    });
  });
  return { size: map.size, warmth, rain: wavesOf(steps.climate.rains, true), most, halves: southLater(env, seed) > 0, tints };
}

/** A place at a moment of its year: how much warmer than over its year it is (°C) and the most it gets, how fast it warms (that most's share: under 0
 * it cools), how many times its year's rain falls. */
export type Place = { warmer: number; most: number; rising: number; wetter: number };
/** One moment of a planet's year: 0 the middle of its north's summer, a quarter its autumn's, a half its winter's, three quarters its spring's. */
export type SeasonNow = {
  at: number;
  year: Year;
  /** What its waves are then, in their order, and how fast each rises. */
  wave: V3;
  rise: V3;
  /** The way d then; its warmth alone (how much warmer than over its year), its rain alone (how many times its year's). */
  place: (d: V3) => Place;
  warmer: (d: V3) => number;
  wetter: (d: V3) => number;
};
export function seasonNow(year: Year, at: number): SeasonNow {
  const [wave, rise] = [waveAt(at), riseAt(at)];
  const read = new Float32Array(CHANNELS);
  const of = (by: V3) => read[0]! * by[0] + read[1]! * by[1] + read[2]! * by[2];
  const warmer = (d: V3) => (mapAt(year.warmth, year.size, d, read), of(wave));
  const wetter = (d: V3) => (mapAt(year.rain, year.size, d, read), Math.max(0, 1 + of(wave)));
  const place = (d: V3): Place => {
    const now = warmer(d);
    const [most, rising] = [read[3]!, of(rise) / Math.max(0.1, read[3]!)];
    return { warmer: now, most, rising, wetter: wetter(d) };
  };
  return { at, year, wave, rise, place, warmer, wetter };
}

/** What a place's colour in a season is made from, beside its colour in its summer's leaves (surface.ts `paint`): how warm its year is there as its
 * snow has it (°C: its ground's warmth, more on steep ground, ragged; its sea's and its lakes', less in their shallows, the sea's frost at -1.8 °C
 * counted from its snow's line), then how much of it each of its changing plants covers (`CHANGING`), 0 to 1. */
export const KEPT = 1 + CHANGING.length;
/** Snow lies where it is colder than that (°C: glTrial.ts coversHere's); salt water freezes so much later; how crisp its edge is at least, °C; how
 * much of it shows through a wood's canopy; its white, a little under the ice's that never melts. */
export const SNOW = { at: -1, sea: 0.8, soft: 0.3, canopy: 0.55, white: 0.97 } as const;
/**
 * Plants go by their own warmth, °C: wholly green from `full` (or from `under` under their summer's, where that is cool), `edge` either side of it;
 * bare, or their winter's, some `turn` degrees colder: between the two their autumn's colours as it cools, their spring's as it warms. Woods lose
 * their leaves for a winter near freezing (their coldest season under `fall`), keep them where it is mild (over `keep`): evergreen. Nothing turns where
 * its year hardly changes (its summer less than `swing` over its year, °C: a low latitude's highlands). A savanna greens as its rain comes to `rain`
 * times its year's, either side of it.
 */
export const LEAVES = { full: 11, under: 2, edge: 1.5, turn: 6, fall: 2, keep: 8, swing: [2, 5], rain: [0.7, 1.3] } as const;

/** A place's colour in that season, into c: `kept` what it is (`KEPT`), `then` what its year is then, `spread` how much its warmth changes within a
 * pixel (°C), `snow` its snow's colour. */
export function inSeason(c: C3, kept: ArrayLike<number>, then: Place, spread: number, { tints }: Pick<Year, 'tints'>, snow: C3): C3 {
  const now = kept[0]! + then.warmer;
  const full = Math.min(LEAVES.full, kept[0]! + then.most - LEAVES.under);
  const turned = (1 - smooth(full - LEAVES.edge, full + LEAVES.edge, now)) * smooth(LEAVES.swing[0], LEAVES.swing[1], then.most);
  const leafy = smooth(full - LEAVES.turn, full - LEAVES.turn / 2, now);
  const spring = smooth(-0.25, 0.25, then.rising);
  const wet = smooth(LEAVES.rain[0], LEAVES.rain[1], then.wetter);
  const white = smooth(-1, 1, (SNOW.at - now) / (SNOW.soft + spread)) * (1 - (1 - SNOW.canopy) * Math.min(1, kept[1]! + kept[2]!));
  for (let k = 0; k < 3; k++) {
    const tint = (n: number) => tints[n * 3 + k]!;
    let v = c[k]!;
    for (let i = 0; i < 3; i++) v += kept[1 + i]! * turned * mix(tint(i * 3 + 1), mix(tint(i * 3), tint(i * 3 + 2), spring), leafy);
    v += kept[4]! * mix(tint(9), tint(10), wet);
    v = Math.min(1, Math.max(0, v));
    c[k] = v + (snow[k]! * SNOW.white - v) * white;
  }
  return c;
}

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
/** GLSL: the same over its baked ground (globeGl.ts): its colour c the way d. */
export const SEASON_GLSL = `
uniform samplerCube u_chill;
uniform samplerCube u_plants;
uniform samplerCube u_warmths;
uniform samplerCube u_rains;
uniform vec3 u_wave;
uniform vec3 u_rise;
uniform vec3 u_tints[${TINTS}];
uniform vec3 u_snow;
vec3 inSeason(vec3 c, vec3 d) {
  float chill = texture(u_chill, d).r;
  vec4 plants = texture(u_plants, d);
  vec4 warmth = texture(u_warmths, d);
  float now = chill + dot(warmth.xyz, u_wave);
  float full = min(${f(LEAVES.full)}, chill + warmth.w - ${f(LEAVES.under)});
  float turned = (1.0 - smoothstep(full - ${f(LEAVES.edge)}, full + ${f(LEAVES.edge)}, now)) * smoothstep(${f(LEAVES.swing[0])}, ${f(LEAVES.swing[1])}, warmth.w);
  float leafy = smoothstep(full - ${f(LEAVES.turn)}, full - ${f(LEAVES.turn / 2)}, now);
  float spring = smoothstep(-0.25, 0.25, dot(warmth.xyz, u_rise) / max(0.1, warmth.w));
  float wet = smoothstep(${f(LEAVES.rain[0])}, ${f(LEAVES.rain[1])}, max(0.0, 1.0 + dot(texture(u_rains, d).xyz, u_wave)));
  float white = smoothstep(-1.0, 1.0, (${f(SNOW.at)} - now) / (${f(SNOW.soft)} + fwidth(chill))) * (1.0 - ${f(1 - SNOW.canopy)} * min(1.0, plants.x + plants.y));
  for (int i = 0; i < 3; i++) c += plants[i] * turned * mix(u_tints[i * 3 + 1], mix(u_tints[i * 3], u_tints[i * 3 + 2], spring), leafy);
  c += plants.w * mix(u_tints[9], u_tints[10], wet);
  return mix(clamp(c, 0.0, 1.0), u_snow * ${f(SNOW.white)}, white);
}`;

/** The season it is in a half of the planet then, in a word; none where its halves have none (its axis hardly leaning, or its sun never moving). */
const NAMES = ['summer', 'autumn', 'winter', 'spring'] as const;
export const seasonName = (year: Pick<Year, 'halves'>, at: number, south = false) => (year.halves ? NAMES[Math.round(((((at + (south ? 0.5 : 0)) % 1) + 1) % 1) * 4) % 4]! : null);
/** How much of its planet lies under snow or ice then, 0 to 1: its first level's cells, its land's under -1 °C, its sea's under its salt water's frost. */
export function whiteThen(made: Pick<Made, 'map' | 'steps' | 'areas'>, now: SeasonNow): number {
  const { cells } = made.map;
  const { warmth } = now.year;
  let [white, all] = [0, 0];
  for (let c = 0; c < made.areas.length; c++) {
    const o = c * CHANNELS;
    const then = cells[o + 1]! + warmth[o]! * now.wave[0] + warmth[o + 1]! * now.wave[1] + warmth[o + 2]! * now.wave[2];
    all += made.areas[c]!;
    if (then < SNOW.at - (made.steps.water.ocean[c] ? SNOW.sea : 0)) white += made.areas[c]!;
  }
  return white / all;
}
