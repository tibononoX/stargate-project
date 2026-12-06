import { ATMOSPHERE_PRESETS, BIOMES, deriveEnvironment, weatherAt, type Biome, type Environment, type Weather, type WeatherKind } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { CONVECTIVE, FAR_AIR, airOf, airThrough, deckPoint, deckSpeed, decksOf, fadeMs, pictureMs, risingShares, skyDirection } from '../src/lib/skyDecks.ts';
import { HEAP_FLOATS, heapSprites } from '../src/lib/heaps.ts';
import { IRIS, iridescence } from '../src/lib/glDecks.ts';
import { ACROSS as ACROSS_, UP as UP_ } from '../src/lib/skyProjection.ts';
import { skyPoint } from '../src/lib/skyProjection.ts';

const base: Environment = { ...deriveEnvironment(5, { front: 'green', mid: 'green', sky: 'blue' }), biome: 'forest', atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0.5 } };
const preview = (kind: WeatherKind, env = base) => decksOf(weatherAt(env, 1, 0, kind), env, 1);
const at = (patch: Partial<Weather>) => decksOf({ ...weatherAt(base, 1, 0, 'clear'), ...patch }, base, 1);

describe('the cloud decks', () => {
  it("rise with the air's scale height: high on a light world, low on a heavy one, within limits", () => {
    const w = { ...weatherAt(base, 1, 0, 'clear'), layers: { high: 0.6, mid: 0.5, low: 0.4, convective: 0 } };
    const earth = decksOf(w, base, 1, { scaleHeight: 8.5 });
    expect(earth.low.height).toBeCloseTo(decksOf(w, base, 1).low.height, 6);
    const light = decksOf(w, base, 1, { scaleHeight: 17 });
    expect(light.mid.height).toBeCloseTo(earth.mid.height * 2, 6);
    expect(light.mid.cell).toBeGreaterThan(earth.mid.cell);
    expect(light.mid.cell).toBeLessThan(earth.mid.cell * 2);
    expect(decksOf(w, base, 1, { scaleHeight: 1 }).high.height).toBeCloseTo(earth.high.height * 0.5, 6);
    expect(decksOf(w, base, 1, { scaleHeight: 80 }).high.height).toBeCloseTo(earth.high.height * 2.5, 6);
  });

  it('turns the layers into decks at their heights, the higher faster', () => {
    const d = at({ layers: { high: 0.6, mid: 0.5, low: 0.4, convective: 0 }, wind: 0.5 });
    expect(d.low.height).toBeLessThan(d.mid.height);
    expect(d.mid.height).toBeLessThan(d.high.height);
    expect(d.low.cover).toBeCloseTo(0.4, 5);
    expect(d.mid.cover).toBeCloseTo(0.5, 5);
    expect(d.high.cover).toBeCloseTo(0.6, 5);
    const speed = (x: { wind: [number, number] }) => Math.hypot(...x.wind);
    expect(speed(d.high)).toBeGreaterThan(speed(d.mid));
    expect(speed(d.mid)).toBeGreaterThan(speed(d.low));
  });

  it('closes the low deck under an overcast and in rain, its base dark and ragged in rain', () => {
    expect(preview('clear').low.cover).toBeLessThan(0.1);
    expect(preview('cloudy').low.cover).toBeGreaterThan(0.6);
    const rain = preview('rain');
    expect(rain.low.cover).toBeGreaterThan(0.95);
    expect(rain.low.ragged).toBeGreaterThan(0.5);
    expect(rain.low.dark).toBeGreaterThan(preview('cloudy').low.dark);
    // Whole, it smooths (a ceiling, not cells).
    expect(rain.low.lumps).toBeLessThan(preview('few').low.lumps);
  });

  it('is faint and soft while there is little of a layer (solid, it was torn scraps), whole once it closes', () => {
    const mid = (cover: number) => at({ layers: { high: 0, mid: cover, low: 0, convective: 0 } }).mid;
    expect(mid(0.06).opacity).toBe(0);
    expect(mid(0.2).opacity).toBeLessThan(0.4);
    expect(mid(0.2).soft).toBeGreaterThan(mid(0.5).soft);
    expect(mid(0.6).opacity).toBeGreaterThan(0.9);
    expect(preview('cloudy').low.opacity).toBe(1);
  });

  it('shows a halo only through a thin high veil', () => {
    expect(at({ layers: { high: 0.9, mid: 0, low: 0, convective: 0 } }).halo).toBeGreaterThan(0.5);
    expect(at({ layers: { high: 0.9, mid: 0, low: 0.9, convective: 0 }, cover: 0.95 }).halo).toBe(0);
    expect(at({ layers: { high: 0.2, mid: 0, low: 0, convective: 0 } }).halo).toBeLessThan(0.05);
  });

  it('has no decks without air, only a smog\'s haze bands under a smog, only a faint high one in a thin air', () => {
    const airless = { ...base, atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere };
    const titan = { ...base, atmosphere: ATMOSPHERE_PRESETS.titan.atmosphere };
    const mars = { ...base, atmosphere: ATMOSPHERE_PRESETS.mars.atmosphere };
    const full = (env: Environment) => decksOf({ ...weatherAt(env, 1, 0, 'cloudy'), layers: { high: 1, mid: 1, low: 1, convective: 0 } }, env, 1);
    const none = full(airless);
    expect(none.low.cover + none.mid.cover + none.high.cover).toBe(0);
    const smog = full(titan);
    expect(smog.low.cover + smog.mid.cover).toBe(0);
    expect(smog.amber).toBe(1);
    const thin = decksOf({ ...weatherAt(mars, 1, 0, 'cloudy'), layers: { high: 1, mid: 1, low: 1, convective: 0 } }, mars, 1);
    expect(thin.low.cover + thin.mid.cover).toBe(0);
    expect(thin.high.cover).toBeGreaterThan(0);
    expect(thin.high.cover).toBeLessThan(0.3);
  });

  it("reads the sky's projection back: a point drawn by skyPoint is seen in its own direction", () => {
    const vw = 1920;
    const horizon = 560;
    for (const [altitude, across] of [[10, 0], [35, 0.4], [70, -0.2], [2, -0.8]] as const) {
      const p = skyPoint({ altitude, across }, vw, horizon);
      const [right, up] = skyDirection(p.x, p.y, vw, horizon);
      expect(right).toBeCloseTo(across, 4);
      expect(up).toBeCloseTo(Math.sin((altitude * Math.PI) / 180), 4);
    }
  });

  it('meets a deck far off near the horizon, close overhead', () => {
    expect(deckPoint([0, 1, 0], 2)!.distance).toBeCloseTo(2, 5);
    expect(deckPoint([0, 0.05, 0.9987], 2)!.distance).toBeCloseTo(40, 5);
    expect(deckPoint([0, -0.1, 0.99], 2)).toBeNull();
  });

  it('is drawn as often as it has moved a pixel, each picture fading into the next a tenth of one at a time', () => {
    const calm = deckSpeed(at({ layers: { high: 0, mid: 0, low: 0.8, convective: 0 }, wind: 0 }), 250);
    const gale = deckSpeed(at({ layers: { high: 0.8, mid: 0, low: 0.8, convective: 0 }, wind: 1, power: 5 }), 250);
    expect(gale).toBeGreaterThan(3 * calm);
    for (const speed of [0, calm, gale, 200]) {
      expect(pictureMs(speed)).toBeGreaterThanOrEqual(33);
      expect(pictureMs(speed)).toBeLessThanOrEqual(1000);
      if (pictureMs(speed) > 33) expect((speed * pictureMs(speed)) / 1000).toBeLessThanOrEqual(1 + 1e-9);
      expect((speed * fadeMs(speed)) / 1000).toBeLessThanOrEqual(0.1 + 1e-9);
      expect(fadeMs(speed)).toBeLessThanOrEqual(80);
    }
  });

  it('keep their patterns where they are as the weather changes: only the wind moves them', () => {
    // (A cell or a stretch that followed the weather slid its whole deck along the sky.)
    const sizes = (kind: WeatherKind) => (['low', 'mid', 'high'] as const).map((k) => [preview(kind)[k].cell, preview(kind)[k].stretch, preview(kind)[k].height]);
    for (const kind of ['few', 'cloudy', 'rain', 'storm'] as const) expect(sizes(kind), kind).toEqual(sizes('clear'));
  });
});

describe("the clouds that rise (instead of the first weather's puff sprites)", () => {
  const plains: Environment = { ...base, biome: 'plains' };
  const rising = (kind: WeatherKind, env = plains) => decksOf(weatherAt(env, 1, 0, kind), env, 1).convection;

  it('heap with the weather: none in a clear sky, a few on a fair day, many when scattered, fewer in rain', () => {
    expect(rising('clear').share).toBe(0);
    expect(rising('few').share).toBeGreaterThan(0.05);
    expect(rising('scattered').share).toBeGreaterThan(rising('few').share * 1.5);
    expect(rising('rain').share).toBeLessThan(rising('scattered').share);
    expect(risingShares(weatherAt(plains, 1, 0, 'clear')).cumulus).toBe(0);
  });

  it('build into towers and storms: taller, wider, darker, an anvil against the tropopause', () => {
    const fair = rising('scattered');
    const storm = rising('storm', { ...base, biome: 'jungle' });
    expect(storm.top).toBeGreaterThan(fair.top * 3);
    expect(storm.cell).toBeGreaterThan(fair.cell * 2);
    expect(storm.dark).toBeGreaterThan(fair.dark);
    expect(storm.anvil).toBeGreaterThan(0.5);
    expect(fair.anvil).toBe(0);
    // Their bases at the low deck's height, their tops below the tropopause's (they flatten there).
    expect(fair.base).toBeCloseTo(decksOf(weatherAt(plains, 1, 0, 'scattered'), plains, 1).low.height, 6);
    expect(storm.cap).toBeGreaterThan(storm.base);
  });

  it('leave an anvil overhead as a storm moves off: a smooth sheet hanging in pouches (mammatus), only where storms tower', () => {
    const behind = (biome: Biome, anvil: number) => decksOf({ ...weatherAt({ ...base, biome }, 1, 0, 'few'), anvil }, { ...base, biome }, 1).mid;
    const [without, under] = [behind('jungle', 0), behind('jungle', 1)];
    expect(without.pouches).toBe(0);
    expect(under.pouches).toBeGreaterThan(0.5);
    expect(under.cover).toBeGreaterThan(without.cover + 0.4);
    expect(under.lumps).toBeLessThan(0.5 * without.lumps);
    for (const biome of BIOMES) expect(behind(biome, 1).pouches, biome).toBeCloseTo(CONVECTIVE[biome].cumulonimbus, 6);
  });

  it("follow each biome's sky: a beach heaps, a desert barely, a jungle storms, an ice field stands lenses", () => {
    const at = (biome: Biome, kind: WeatherKind) => decksOf(weatherAt({ ...base, biome }, 1, 0, kind), { ...base, biome }, 1);
    expect(at('desert', 'scattered').convection.share).toBeLessThan(at('beach', 'scattered').convection.share / 2);
    expect(at('jungle', 'storm').convection.anvil).toBeGreaterThan(at('desert', 'storm').convection.anvil);
    expect(at('ice', 'few').lenses.share).toBeGreaterThan(0);
    expect(at('plains', 'few').lenses.share).toBe(0);
    expect(at('tundra', 'scattered').convection.share).toBe(0);
    expect(at('crystal', 'few').lenses.iris).toBe(true);
    // Every biome has its leaning, each between 0 and 1.
    for (const biome of BIOMES)
      for (const v of Object.values(CONVECTIVE[biome])) {
        expect(v).toBeGreaterThanOrEqual(0);
        expect(v).toBeLessThanOrEqual(1);
      }
  });

  it("none without air or in a thin one; a Titan's amber haze in bands", () => {
    for (const preset of ['airless', 'mars'] as const) {
      const env = { ...plains, atmosphere: ATMOSPHERE_PRESETS[preset].atmosphere };
      const d = decksOf(weatherAt(env, 1, 0, 'scattered'), env, 1);
      expect(d.convection.share + d.lenses.share).toBe(0);
    }
    const titan = { ...plains, atmosphere: ATMOSPHERE_PRESETS.titan.atmosphere };
    const d = decksOf(weatherAt(titan, 1, 0, 'cloudy'), titan, 1);
    expect(d.amber).toBe(1);
    expect(d.high.cover).toBeGreaterThan(0.5);
  });

  it('hide most of their heaps above a closing overcast', () => {
    const w = weatherAt(plains, 1, 0, 'scattered');
    const open = decksOf({ ...w, layers: { ...w.layers, low: 0.2 } }, plains, 1).convection.share;
    const shut = decksOf({ ...w, layers: { ...w.layers, low: 1 } }, plains, 1).convection.share;
    expect(shut).toBeLessThan(open * 0.5);
  });

  it("start where each planet's own field does, and drift with the low wind", () => {
    const w = weatherAt(plains, 1, 0, 'scattered');
    expect(decksOf(w, plains, 1).convection.origin).not.toEqual(decksOf(w, plains, 2).convection.origin);
    const d = decksOf({ ...w, wind: 0.6 }, plains, 1);
    expect(d.convection.wind).toEqual(d.low.wind);
  });
});


describe('the air between the eye and the clouds', () => {
  const clear = weatherAt(base, 1, 0, 'clear');
  const air = airOf(clear, base, 8.5);

  it('lets less of a cloud through the farther it is, more the higher (thinner air on the way)', () => {
    expect(airThrough(air, 0, 1)).toBeCloseTo(1, 6);
    expect(airThrough(air, 80, 1.2)).toBeLessThan(airThrough(air, 20, 1.2));
    expect(airThrough(air, 80, 9)).toBeGreaterThan(airThrough(air, 80, 1.2));
    // On a clear day a cumulus some tens of kilometres off still shows, faintly by a hundred.
    expect(airThrough(air, 30, 1.2)).toBeGreaterThan(0.3);
    expect(airThrough(air, 100, 1.2)).toBeLessThan(0.3);
  });

  it('is thicker with fog, blown dust, falling ash, rain; and in a thicker, dustier air', () => {
    const through = (patch: Partial<Weather>) => airThrough(airOf({ ...clear, ...patch }, base, 8.5), 40, 1.2);
    const plain = through({});
    for (const patch of [{ fog: 0.5 }, { dust: 0.5 }, { ash: 0.5 }, { rain: 0.8 }]) expect(through(patch), JSON.stringify(patch)).toBeLessThan(plain);
    // Fog lies low: it hides a low cloud more than a high one.
    const foggy = airOf({ ...clear, fog: 0.6 }, base, 8.5);
    expect(airThrough(foggy, 40, 9) / airThrough(air, 40, 9)).toBeGreaterThan(airThrough(foggy, 40, 1.2) / airThrough(air, 40, 1.2));
    const thick = { ...base, atmosphere: { ...base.atmosphere, pressure: 3, dust: 0.4 } };
    expect(airThrough(airOf(clear, thick, 8.5), 40, 1.2)).toBeLessThan(plain);
  });

  it('is none without air, and rides with the decks', () => {
    const bare = { ...base, atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere };
    expect(airThrough(airOf(clear, bare, 0), 100, 1)).toBe(1);
    expect(decksOf(clear, base, 1).air).toEqual(air);
    expect(FAR_AIR).toBeGreaterThan(0);
    expect(FAR_AIR).toBeLessThanOrEqual(1);
  });

  it('hides the far clouds that rise whole: fewer sprites in a thick haze', () => {
    const w = weatherAt(base, 1, 0, 'scattered');
    const decks = decksOf(w, base, 1);
    const view = { vw: 1920, horizon: 560, width: 1920, across: ACROSS_, up: UP_ };
    const all = heapSprites(decks.convection, [1234, 567], view).length / HEAP_FLOATS;
    const hazy = heapSprites(decks.convection, [1234, 567], view, airOf({ ...w, dust: 1, fog: 0.5 }, base, 8.5)).length / HEAP_FLOATS;
    expect(all).toBeGreaterThan(0);
    expect(hazy).toBeLessThan(all * 0.6);
    // Each sprite carries its width in km (the shader's height on it).
    const raw = heapSprites(decks.convection, [1234, 567], view);
    for (let i = 0; i < raw.length; i += HEAP_FLOATS) expect(raw[i + 12]!).toBeGreaterThan(0);
  });
});

describe("a crystal world's iridescent lenses", () => {
  it('colour only their thin edges, near the sun but out of its glare, while it lights them', () => {
    expect(iridescence(15, 0.05, 1).amount).toBeGreaterThan(0.3);
    expect(iridescence(IRIS.far + 1, 0.05, 1).amount).toBe(0);
    expect(iridescence(60, 0.05, 1).amount).toBe(0);
    expect(iridescence(IRIS.glare - 0.5, 0.05, 1).amount).toBe(0);
    expect(iridescence(15, 1, 1).amount).toBe(0);
    expect(iridescence(15, 0.05, 0).amount).toBe(0);
    expect(iridescence(15, 0.05, 1).amount).toBeLessThanOrEqual(IRIS.amount);
  });

  it('band by the angle from the sun, never across one lens: no rings or speckles over it (no marbling)', () => {
    // Over a whole lens, edge to middle, less than a fifth of a band.
    expect(Math.abs(iridescence(15, 1, 1).phase - iridescence(15, 0, 1).phase)).toBeLessThan(0.2);
    // Round the sun, a band every several degrees, its colours changing smoothly with the angle.
    for (let deg = 4; deg < IRIS.far; deg += 0.5) {
      const step = iridescence(deg + 0.5, 0.1, 1);
      const here = iridescence(deg, 0.1, 1);
      expect(Math.abs(step.phase - here.phase)).toBeLessThan(0.1);
      expect(Math.abs(step.amount - here.amount)).toBeLessThan(0.1);
    }
  });
});
