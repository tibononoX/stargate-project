// The 3D planet viewer's season slider (src/tuner/system/season.ts, planet3d/SeasonBar.tsx; the owner's request, 2026-12-12): a planet's year drawn
// between its climate's four moments, its snow, its ice and its plants at one of them, over its ground baked once.
import { describe, expect, it } from 'vitest';
import { MOMENTS } from '../src/tuner/camera/climate.ts';
import { CHANNELS, mapAt } from '../src/tuner/camera/globeMap.ts';
import { momentOf, SEASONAL, sliderFrom, yearWords } from '../src/tuner/planet3d/SeasonBar.tsx';
import { madeOf, overLand, paintOf, readout } from '../src/tuner/system/made.ts';
import { CHANGING, inSeason, KEPT, LEAVES, SEASON_GLSL, SNOW, seasonName, seasonNow, TINTS, wavesOf, whiteThen, yearOfMade, type Place } from '../src/tuner/system/season.ts';
import { F, fieldsAt, paletteOf, surfaceOf, type C3 } from '../src/tuner/system/surface.ts';
import { GLOBE_GLSL } from '../src/tuner/camera/globeGlsl.ts';
import { COUNTRY_GOES } from '../src/tuner/camera/look.ts';
import { Baked, bakeFace, mipsOf, yearMips, yearTexels } from '../src/tuner/system/surfaceTexture.ts';

const SEED = 3000;
const made = madeOf(SEED, 32);
const year = yearOfMade(made);

describe('a planet’s year in its viewer', () => {
  it('goes through its climate’s four moments, its mean its year’s', () => {
    const waves = wavesOf(Float32Array.from([12, 5, -4, 7, 1, 1, 1, 1]));
    const at = (o: number, s: number) => {
      const a = 2 * Math.PI * s;
      return waves[o]! * Math.cos(a) + waves[o + 1]! * Math.sin(a) + waves[o + 2]! * Math.cos(2 * a);
    };
    [12, 5, -4, 7].forEach((v, k) => expect(at(0, k / 4)).toBeCloseTo(v - 5, 5));
    // (The most it comes to: a little past its warmest moment, between two.)
    expect(waves[3]).toBeGreaterThanOrEqual(7);
    expect(waves[3]).toBeLessThan(7.5);
    expect(Array.from(waves.subarray(4))).toEqual([0, 0, 0, 0]);
    // (As shares of its mean.)
    expect(wavesOf(Float32Array.from([2, 1, 0, 1]), true)[0]).toBeCloseTo(1, 6);

    const { climate } = made.steps;
    for (const k of [0, 1, 2, 3]) {
      const now = seasonNow(year, k / 4);
      for (let c = 0; c < made.ways.length; c += 311) {
        expect(climate.warmth[c]! + now.warmer(made.ways[c]!), `${c} ${k}`).toBeCloseTo(climate.seasons[c * MOMENTS + k]!, 2);
        expect(climate.rain[c]! * now.wetter(made.ways[c]!), `${c} ${k}`).toBeCloseTo(climate.rains[c * MOMENTS + k]!, 2);
        const then = now.place(made.ways[c]!);
        expect(then.warmer).toBeCloseTo(now.warmer(made.ways[c]!), 6);
        expect(then.most).toBeGreaterThanOrEqual(then.warmer - 0.01);
      }
    }
    expect(year.most).toBeGreaterThan(5);
  });

  it('shows on its maps: its warmth and its rain then, the pointer’s words, the land’s means by latitude', () => {
    const [summer, winter] = [seasonNow(year, 0), seasonNow(year, 0.5)];
    const px = new Uint8ClampedArray(4);
    // (A northern land's cell with the most season.)
    const c = made.ways.reduce((best, d, k) => (d[1] > 0.4 && made.map.cells[k * CHANNELS]! > 0 && year.warmth[k * 4]! > (best < 0 ? 0 : year.warmth[best * 4]!) ? k : best), -1);
    const d = made.ways[c]!;
    const colour = (now: Parameters<typeof paintOf>[4]) => (paintOf(made, 'warmth', null, null, now).colour(d, px, 0), Array.from(px.subarray(0, 3)));
    expect(colour(summer)).not.toEqual(colour(winter));
    expect(colour(null)).toEqual(colour(undefined));
    const words = (now: Parameters<typeof readout>[3]) => readout(made, d, null, now).find((r) => r.label === 'At that moment')?.value;
    expect(words(null)).toBeUndefined();
    expect(parseFloat(words(winter)!)).toBeLessThan(parseFloat(words(summer)!));
    const north = (now: Parameters<typeof overLand>[2]) => overLand(made, 'warmth', now).slice(-9).filter((v) => !Number.isNaN(v));
    north(summer).forEach((v, k) => expect(v).toBeGreaterThan(north(winter)[k]!));
  });

  it('whitens each half in its own winter', () => {
    const half = (at: number, north: boolean) => {
      const now = seasonNow(year, at);
      return whiteThen({ ...made, areas: made.areas.map((a, c) => (made.ways[c]![1] > 0 === north ? a : 0)) as Float32Array<ArrayBuffer> }, now);
    };
    expect(half(0.5, true)).toBeGreaterThan(half(0, true));
    expect(half(0, false)).toBeGreaterThan(half(0.5, false));
  });
});

describe('its ground in a season', () => {
  const snow: C3 = [0.9, 0.92, 0.95];
  // (Plain colours to tell its plants' seasons by: autumn red, winter nothing, spring green; the savanna dry red, green green.)
  const tints = new Float32Array(TINTS * 3);
  for (let i = 0; i < 3; i++) [tints[i * 9], tints[i * 9 + 3], tints[i * 9 + 7]] = [0.5, 0, 0.5];
  [tints[27], tints[31]] = [0.5, 0.5];
  const still: Place = { warmer: 0, most: 0, rising: 0, wetter: 1 };
  const paint = (kept: number[], then: Partial<Place>) => inSeason([0.2, 0.2, 0.2], kept, { ...still, ...then }, 0, { tints }, snow);
  const woods = [8, 1, 0, 0, 0];

  it('lies under snow where it is under freezing then, less of it seen through a wood', () => {
    expect(paint([5, 0, 0, 0, 0], { warmer: -2, most: 2 })).toEqual([0.2, 0.2, 0.2]);
    const open = paint([5, 0, 0, 0, 0], { warmer: -12, most: 12 });
    open.forEach((v, k) => expect(v).toBeCloseTo(snow[k]! * SNOW.white, 5));
    expect(paint([5, 1, 0, 0, 0], { warmer: -12, most: 12 })[0]).toBeLessThan(open[0] - 0.1);
  });

  it('has its leaves turn as it cools, fall in its cold, come back as it warms; none where its year hardly changes', () => {
    const [summer, autumn, winter, spring] = [
      paint(woods, { warmer: 10, most: 10, rising: 0 }),
      paint(woods, { warmer: 1, most: 10, rising: -1 }),
      paint(woods, { warmer: -7, most: 10, rising: 0 }),
      paint(woods, { warmer: 1, most: 10, rising: 1 }),
    ];
    expect(summer).toEqual([0.2, 0.2, 0.2]);
    expect(autumn[0]).toBeGreaterThan(0.5);
    expect(autumn[1]).toBeCloseTo(0.2, 1);
    expect(winter[0]).toBeCloseTo(0.2, 5);
    expect(spring[1]).toBeGreaterThan(0.5);
    expect(spring[0]).toBeCloseTo(0.2, 1);
    // (A low latitude's cool highlands: as warm as that all year.)
    expect(paint(woods, { warmer: -1, most: 1.5, rising: -1 })).toEqual([0.2, 0.2, 0.2]);
  });

  it('has its savanna green while its rains fall, whatever its warmth', () => {
    const savanna = [25, 0, 0, 0, 1];
    expect(paint(savanna, { wetter: 2 })[1]).toBeCloseTo(0.7, 5);
    expect(paint(savanna, { wetter: 0.1 })[0]).toBeCloseTo(0.7, 5);
  });

  it('is its ground of the whole year in its summer, whiter in its winter', () => {
    const px = new Uint8ClampedArray(4);
    const look = (now: Parameters<typeof surfaceOf>[3]) => {
      const paint = surfaceOf(made, null, null, now);
      paint.look(0.0005);
      return (c: number) => (paint.colour(made.ways[c]!, px, 0), (px[0]! + px[1]! + px[2]!) / 3);
    };
    const [none, summer, winter] = [look(null), look(seasonNow(year, 0)), look(seasonNow(year, 0.5))];
    let [same, whiter, n] = [0, 0, 0];
    for (let c = 0; c < made.ways.length; c += 3) {
      if (made.ways[c]![1] < 0.35 || made.ways[c]![1] > 0.9) continue;
      n++;
      if (Math.abs(none(c) - summer(c)) < 12) same++;
      if (winter(c) > summer(c) + 40) whiter++;
    }
    expect(same / n).toBeGreaterThan(0.9);
    expect(whiter / n).toBeGreaterThan(0.05);
  });

  it('is laid over its ground baked once, from what each texel keeps for it', () => {
    const side = 32;
    const p = paletteOf(made);
    const { map } = made;
    const read: Parameters<typeof bakeFace>[3] = (q, m, w) => void (mapAt(map.cells, map.size, q, m), mapAt(map.wet, map.size, q, w));
    const climate: Parameters<typeof bakeFace>[4] = (d, k) => void mapAt(map.climate, map.size, d, k);
    const baked = new Baked(side, 1);
    for (let f = 0; f < 6; f++) {
      const kept = yearTexels(side);
      const texels = bakeFace(f, side, p, read, climate, kept);
      // (Its colours the same whether its year is kept or not.)
      if (f === 2) expect(texels).toEqual(bakeFace(f, side, p, read, climate));
      [baked.faces[f], baked.years[f]] = [mipsOf(texels, side), yearMips(kept, side)];
    }
    expect(baked.years[0]!.map((y) => Math.sqrt(y.chill.length))).toEqual(baked.faces[0]!.map((t) => Math.sqrt(t.length / 4)));
    const [k, warm] = [new Float32Array(KEPT), new Float32Array(CHANNELS)];
    let [off, n] = [0, 0];
    for (let c = 0; c < made.ways.length; c += 37) {
      const spread = baked.yearAt(made.ways[c]!, 0, k);
      expect(spread).toBeGreaterThanOrEqual(0);
      for (let i = 1; i < KEPT; i++) expect(k[i]).toBeLessThanOrEqual(1.001);
      expect(k[1]! + k[2]! + k[3]! + k[4]!).toBeLessThanOrEqual(1.01);
      mapAt(map.cells, map.size, made.ways[c]!, warm);
      [off, n] = [off + Math.abs(k[0]! - warm[1]!), n + 1];
    }
    // (Its warmth as its snow has it: its map's, but for how high its ground stands over it.)
    expect(off / n).toBeLessThan(3);
    // Drawn with a season, from the texture and worked out at each pixel, nearly the same.
    const now = seasonNow(year, 0.5);
    const [a, b] = [surfaceOf(made, null, baked, now), surfaceOf(made, null, null, now)];
    const [pa, pb] = [new Uint8ClampedArray(4), new Uint8ClampedArray(4)];
    let [apart, all] = [0, 0];
    for (const paint of [a, b]) paint.look(2 / side);
    for (let c = 0; c < made.ways.length; c += 11) {
      a.colour(made.ways[c]!, pa, 0);
      b.colour(made.ways[c]!, pb, 0);
      [apart, all] = [apart + Math.abs(pa[1]! - pb[1]!), all + 1];
    }
    expect(apart / all).toBeLessThan(25);
  }, 60_000);

  it('is the graphics card’s by the same numbers', () => {
    for (const v of [SNOW.at, SNOW.sea, LEAVES.full, LEAVES.under, LEAVES.edge, LEAVES.turn, ...LEAVES.swing, ...LEAVES.rain, SNOW.soft, SNOW.white]) {
      const text = Number.isInteger(v) ? v.toFixed(1) : String(v);
      // (Its sea's is baked in what each texel keeps.)
      if (v !== SNOW.sea) expect(SEASON_GLSL).toContain(text);
    }
    expect(SEASON_GLSL).toContain(`u_tints[${TINTS}]`);
    expect(CHANGING).toHaveLength(4);
    // (And Play in 3D's planet from afar, in the season its near land has: globeGlsl.ts groundAt.)
    for (const v of [SNOW.at, SNOW.sea, SNOW.soft, SNOW.white, Number((1 - SNOW.canopy).toFixed(4))]) expect(GLOBE_GLSL).toContain(Number.isInteger(v) ? v.toFixed(1) : String(v));
    expect(GLOBE_GLSL).toContain(`uniform vec4 u_turned[${CHANGING.length * 2}];`);
  });

  it("has its deserts' two tones go to their mean before they are specks, as the 3D world's do", () => {
    const p = paletteOf(made);
    const out = new Float32Array(32);
    const country = (px: number, d: [number, number, number]) => (fieldsAt(d, [300, 20, 0.2, 0], [-30_000, 0, 0, 0], [5, 0, 0, 0], px, p, out), out[F.country]!);
    // (Gone at some three and a half pixels a patch of the smaller; on the graphics card by the same numbers.)
    for (const d of [[0.6, 0.64, 0.48], [-0.2, 0.3, 0.93]] as [number, number, number][]) {
      expect(country(COUNTRY_GOES[1] * 26_000, d)).toBe(0.5);
      expect(country(COUNTRY_GOES[0] * 7300, d)).not.toBe(0.5);
    }
    expect(GLOBE_GLSL).toContain(`smoothstep(${COUNTRY_GOES[0]}, ${COUNTRY_GOES[1]}, px / size)`);
  });
});

describe('its slider', () => {
  it('runs from the middle of its north’s winter to the next, its summer in its middle', () => {
    expect(momentOf(0.5)).toBe(0);
    expect(momentOf(0)).toBe(0.5);
    expect(momentOf(1)).toBe(0.5);
    expect(momentOf(0.25)).toBe(0.75);
    expect(seasonName({ halves: true }, momentOf(0.5))).toBe('summer');
    expect(seasonName({ halves: true }, momentOf(0.25))).toBe('spring');
    expect(seasonName({ halves: true }, momentOf(0.5), true)).toBe('winter');
    expect(seasonName({ halves: false }, 0)).toBeNull();
  });

  it('keeps its place in the address, none for the whole year', () => {
    expect(sliderFrom(null)).toBeNull();
    expect(sliderFrom('')).toBeNull();
    expect(sliderFrom('spring')).toBeNull();
    expect(sliderFrom('0')).toBe(0);
    expect(sliderFrom('0.305')).toBe(0.305);
    expect(sliderFrom('7')).toBe(1);
  });

  it('says where its year is', () => {
    expect(yearWords(year, 0.5, 412)).toBe('Summer in the north, winter in the south: day 207 of 412');
    expect(yearWords(year, 1, 412)).toBe('Winter in the north, summer in the south: day 412 of 412');
    expect(yearWords({ ...year, halves: false }, 0, 0.3)).toBe('Day 1 of 1');
    expect([...SEASONAL]).toEqual(['warmth', 'rain', 'space']);
  });
});

describe('a world whose sun never moves', () => {
  it('has no season: the same at any moment, its plants and all', () => {
    const locked = madeOf(66, 24);
    expect(locked.map.sunward).not.toBeNull();
    const its = yearOfMade(locked);
    expect(its.halves).toBe(false);
    const [a, b] = [0, 0.5].map((at) => surfaceOf(locked, null, null, seasonNow(its, at))) as [ReturnType<typeof surfaceOf>, ReturnType<typeof surfaceOf>];
    const [pa, pb] = [new Uint8ClampedArray(4), new Uint8ClampedArray(4)];
    // (But for how near its sun its orbit takes it, when it is not round.)
    const near = its.most < 1 ? 3 : 60;
    for (let c = 0; c < locked.ways.length; c += 23) {
      a.colour(locked.ways[c]!, pa, 0);
      b.colour(locked.ways[c]!, pb, 0);
      for (let i = 0; i < 3; i++) expect(Math.abs(pa[i]! - pb[i]!)).toBeLessThanOrEqual(near);
    }
  });
});
