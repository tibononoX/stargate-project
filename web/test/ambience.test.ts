// The planets' soundscapes (lib/ambience/, docs/SOUND_PLAN.md): what a planet is to the ear, what plays at each
// moment, and the raw material made by code. The mixer itself is tested in ambienceEngine.test.ts.
import { ATMOSPHERE_PRESETS, BIOMES, VARIANTS, deriveEnvironment, lightningAt, nextLightning, seasonNow, seededRandom, type Environment, type Weather } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { planetPlace } from '../src/lib/ambience/engine.ts';
import { AUDIBLE, THUNDER_RANGE, bedsOf, conditionsAt, gustAt, hitsBetween, mixOf, thunderEnvelope, thunderOf, windNow, type Conditions } from '../src/lib/ambience/score.ts';
import { drops, impulseResponse, noise, rms } from '../src/lib/ambience/textures.ts';
import { AIRLESS, airOf, soundWorld, speedOfSound } from '../src/lib/ambience/world.ts';

const SEED = 4242;
const world = (patch: Partial<Environment>, seed = SEED, earth = false) => {
  const env: Environment = { ...deriveEnvironment(seed), atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, ...patch };
  return { env, world: soundWorld(env, seed, earth) };
};
const FOREST = world({ biome: 'forest', variant: 'mixed' });

const CALM: Weather = {
  kind: 'clear', cover: 0, rain: 0, snow: 0, fog: 0, dust: 0, ash: 0, wind: 0.1, dark: 0, lightning: 0, liquid: 'water', sleet: 0, hail: 0,
  temperature: 15, eclipse: 0, front: null, layers: { high: 0, mid: 0, low: 0, convective: 0 },
};
const at = (weather: Partial<Weather>, rest: Partial<Conditions> = {}): Conditions => ({ weather: { ...CALM, ...weather }, lightning: 0, snowCover: 0, speed: 343, gust: 0.5, ...rest });
const bed = (beds: ReturnType<typeof bedsOf>, id: string) => beds.find((b) => b.id === id);

describe('the air', () => {
  it('carries nothing without air, less and duller in a thin one, a little more in a thick one', () => {
    expect(airOf(ATMOSPHERE_PRESETS.earth.atmosphere)).toEqual({ level: 1, cutoff: 20000 });
    expect(airOf(ATMOSPHERE_PRESETS.airless.atmosphere).level).toBe(0);
    expect(airOf({ ...ATMOSPHERE_PRESETS.earth.atmosphere, pressure: AIRLESS / 2 }).level).toBe(0);
    // A Mars: about 20 dB down (as measured there), its highs gone, more so in its carbon dioxide.
    const mars = airOf(ATMOSPHERE_PRESETS.mars.atmosphere);
    expect(20 * Math.log10(mars.level)).toBeGreaterThan(-26);
    expect(20 * Math.log10(mars.level)).toBeLessThan(-18);
    expect(mars.cutoff).toBeLessThan(1500);
    expect(mars.cutoff).toBeLessThan(airOf({ ...ATMOSPHERE_PRESETS.mars.atmosphere, gases: ATMOSPHERE_PRESETS.earth.atmosphere.gases }).cutoff);
    expect(airOf(ATMOSPHERE_PRESETS.venus.atmosphere).level).toBe(1.3);
  });

  it('gives the speed of sound from the air\'s warmth and gases', () => {
    expect(speedOfSound(ATMOSPHERE_PRESETS.earth.atmosphere, 20)).toBeCloseTo(343, -1);
    expect(speedOfSound(ATMOSPHERE_PRESETS.earth.atmosphere, -40)).toBeLessThan(310);
    const titan = speedOfSound(ATMOSPHERE_PRESETS.titan.atmosphere, -179);
    expect(titan).toBeGreaterThan(185);
    expect(titan).toBeLessThan(205);
    expect(speedOfSound(ATMOSPHERE_PRESETS.venus.atmosphere, 0)).toBeLessThan(270);
  });

  it('plays nothing at all on an airless world, whatever the weather', () => {
    const airless = world({ biome: 'rocky', atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere });
    expect(bedsOf(airless.world, at({ wind: 1, rain: 1 }))).toEqual([]);
    expect(hitsBetween(airless.env, airless.world, at({}, { lightning: 1 }), 0, 600_000)).toEqual([]);
  });
});

describe('the world to the ear', () => {
  it('knows what the rain falls on and the wind blows through, in every biome and look', () => {
    for (const biome of BIOMES) {
      for (const variant of VARIANTS[biome]) {
        const w = world({ biome, variant }).world;
        const { leaves, hard, water, soft } = w.ground;
        expect(leaves + hard + water + soft, `${biome} ${variant}`).toBeCloseTo(1, 5);
        const { leaves: l, needles, grass, open } = w.cover;
        expect(l + needles + grass + open, `${biome} ${variant}`).toBeCloseTo(1, 5);
        expect(w.space.decay).toBeGreaterThan(0);
      }
    }
    // Conifers sough, a winter wood is bare, a desert is open sand, a jungle all leaves.
    expect(world({ biome: 'taiga', variant: 'spruce' }).world.cover.needles).toBeGreaterThan(0.5);
    expect(world({ biome: 'forest', variant: 'winter' }).world.cover.leaves).toBeLessThan(0.1);
    expect(world({ biome: 'desert', variant: 'erg' }).world.cover.open).toBe(1);
    expect(world({ biome: 'desert', variant: 'erg' }).world.grains).toBe('sand');
    expect(world({ biome: 'ice', variant: 'glacier' }).world.grains).toBe('snow');
    expect(world({ biome: 'jungle', variant: 'lowland' }).world.ground.leaves).toBeGreaterThan(0.8);
    // Each planet's rocks whistle at a pitch of its own.
    expect(new Set([1, 2, 3, 4, 5].map((s) => world({ biome: 'rocky' }, s).world.cover.whistle)).size).toBeGreaterThan(3);
  });

  it('puts the gate under the sea, in a cave, in the open, or in the SGC\'s gate room', () => {
    expect(world({ biome: 'undersea', variant: 'coral' }).world.kind).toBe('undersea');
    expect(world({ biome: 'cavern', variant: 'dark' }).world.kind).toBe('cavern');
    expect(world({ biome: 'icecave', variant: 'blue' }).world.kind).toBe('cavern');
    expect(FOREST.world.kind).toBe('open');
    const earth = world({ biome: 'plains' }, 1, true).world;
    expect(earth.kind).toBe('gateRoom');
    // A concrete room has an echo of a second or more.
    expect(earth.space.decay).toBeGreaterThanOrEqual(1);
  });
});

describe('the beds', () => {
  it('always has a little wind in the open air, more as it blows, with gusts', () => {
    const calm = bed(bedsOf(FOREST.world, at({ wind: 0 })), 'wind')!;
    const gale = bed(bedsOf(FOREST.world, at({ wind: 1 })), 'wind')!;
    expect(calm.level).toBeGreaterThan(AUDIBLE * 5);
    expect(gale.level).toBeGreaterThan(calm.level * 8);
    expect(windNow(at({ wind: 0.5 }, { gust: 1 }))).toBeGreaterThan(windNow(at({ wind: 0.5 }, { gust: 0 })));
    expect(gale.params.leaves).toBeGreaterThan(0.5);
  });

  it('rains only when it rains, on what the ground is, louder as it pours; methane rain falls softer', () => {
    expect(bed(bedsOf(FOREST.world, at({})), 'rain')).toBeUndefined();
    const light = bed(bedsOf(FOREST.world, at({ rain: 0.2 })), 'rain')!;
    const heavy = bed(bedsOf(FOREST.world, at({ rain: 1 })), 'rain')!;
    expect(heavy.level).toBeGreaterThan(light.level);
    expect(heavy.params.leaves).toBe(FOREST.world.ground.leaves);
    const methane = bed(bedsOf(FOREST.world, at({ rain: 1, liquid: 'methane' })), 'rain')!;
    expect(methane.params.methane).toBe(1);
    expect(methane.level).toBeLessThan(heavy.level);
    // Sleet: the share of what falls that ticks; snow on the ground takes the drops.
    expect(bed(bedsOf(FOREST.world, at({ rain: 0.4, sleet: 0.2 })), 'rain')!.params.sleet).toBeCloseTo(0.5);
    expect(bed(bedsOf(FOREST.world, at({ rain: 0.4 }, { snowCover: 0.8 })), 'rain')!.params.snow).toBe(0.8);
    expect(bed(bedsOf(FOREST.world, at({ hail: 0.6 })), 'hail')!.level).toBeGreaterThan(0.2);
  });

  it('lifts sand in a strong wind, snow in a stronger one, and lets ash fall', () => {
    const desert = world({ biome: 'desert', variant: 'erg' }).world;
    expect(bed(bedsOf(desert, at({ dust: 0.8, wind: 0.1 })), 'drift')).toBeUndefined();
    const sand = bed(bedsOf(desert, at({ dust: 0.8, wind: 0.9 })), 'drift')!;
    expect(sand.params.snow).toBe(0);
    const ice = world({ biome: 'ice', variant: 'glacier' }).world;
    expect(bed(bedsOf(ice, at({ wind: 0.3 })), 'drift')).toBeUndefined();
    expect(bed(bedsOf(ice, at({ snow: 1, wind: 1 })), 'drift')!.params.snow).toBe(1);
    expect(bed(bedsOf(FOREST.world, at({ ash: 0.7 })), 'ash')!.level).toBeGreaterThan(AUDIBLE);
  });

  it('follows the planet\'s own weather (shared weatherAt), and a forced one', () => {
    const storm = conditionsAt(FOREST.world, FOREST.env, 0, 0, { weather: 'storm' });
    expect(storm.lightning).toBeGreaterThan(0);
    expect(bed(bedsOf(FOREST.world, storm), 'rain')!.level).toBeGreaterThan(0.3);
    const clear = conditionsAt(FOREST.world, FOREST.env, 0, 0, { weather: 'clear' });
    expect(clear.lightning).toBe(0);
    expect(bedsOf(FOREST.world, clear).map((b) => b.id)).toEqual(['wind']);
    // The gusts move with the real time, even when the moment (a frozen viewer's) does not.
    expect(conditionsAt(FOREST.world, FOREST.env, 0, 5000).gust).toBe(gustAt(SEED, 0));
  });

  it('hushes under snow: duller and quieter', () => {
    const clear = mixOf(FOREST.world, at({}));
    expect(clear).toEqual({ level: 1, cutoff: 20000, hush: 0 });
    const snowy = mixOf(FOREST.world, at({ snow: 0.5 }, { snowCover: 1 }));
    expect(snowy.hush).toBe(1);
    expect(snowy.cutoff).toBeLessThan(clear.cutoff / 2);
    expect(snowy.level).toBeLessThan(clear.level);
  });

  it('plays the gate room on Earth, and nothing of a planet\'s air there', () => {
    const earth = world({ biome: 'plains' }, 1, true);
    const storm = conditionsAt(earth.world, earth.env, 0, 0, { weather: 'storm' });
    expect(storm.lightning).toBe(0);
    expect(bedsOf(earth.world, storm).map((b) => b.id)).toEqual(['roomTone', 'hum']);
    expect(bed(bedsOf(earth.world, storm), 'hum')!.params.mains).toBe(60);
    const hits = hitsBetween(earth.env, earth.world, storm, 0, 3_600_000);
    // Rare and far: about one every two minutes.
    expect(hits.length).toBeGreaterThan(15);
    expect(hits.length).toBeLessThan(60);
    expect(new Set(hits.map((h) => h.voice))).toEqual(new Set(['door', 'clank']));
  });

  it('keeps under the sea and in the caves silent until their own phase', () => {
    for (const [biome, variant] of [['undersea', 'kelp'], ['cavern', 'shaft'], ['icecave', 'moulin']] as const) {
      const w = world({ biome, variant });
      const c = conditionsAt(w.world, w.env, 0, 0, { weather: 'storm' });
      expect(bedsOf(w.world, c)).toEqual([]);
      expect(hitsBetween(w.env, w.world, c, 0, 600_000)).toEqual([]);
    }
  });
});

describe('the thunder', () => {
  const storm = conditionsAt(FOREST.world, FOREST.env, 0, 0, { weather: 'storm' });

  it('follows each flash the scene shows, by its distance over the speed of sound', () => {
    const from = 1_000_000;
    const to = from + 600_000;
    const hits = hitsBetween(FOREST.env, FOREST.world, storm, from, to);
    expect(hits.length).toBeGreaterThan(20);
    // Every flash (shared nextLightning, at the scene's strength), found again behind its thunder.
    const flashes: number[] = [];
    for (let t = from - 70_000; ; ) {
      const next = nextLightning(FOREST.env, SEED, t, storm.lightning);
      if (next === null) {
        t += 29_000;
        if (t > to) break;
        continue;
      }
      if (next >= to) break;
      flashes.push(next);
      t = next;
    }
    for (const hit of hits) {
      if (hit.voice !== 'thunder') throw new Error('only thunder in a storm');
      const th = hit.thunder;
      expect(th.delay).toBeCloseTo((th.distance * 1000) / storm.speed, 6);
      const flash = flashes.find((f) => Math.abs(f + th.delay * 1000 - hit.at) < 1e-6);
      expect(flash, hit.id).toBeDefined();
      expect(hit.id).toBe(`thunder:${lightningAt(FOREST.env, SEED, flash! + 1, storm.lightning).id}`);
      expect(Math.abs(hit.pan)).toBeLessThanOrEqual(0.85);
    }
  });

  it('is the same for every player, and windows join with no gap and no double', () => {
    const whole = hitsBetween(FOREST.env, FOREST.world, storm, 0, 300_000);
    expect(hitsBetween(FOREST.env, FOREST.world, storm, 0, 300_000)).toEqual(whole);
    const pieces: typeof whole = [];
    for (let t = 0; t < 300_000; t += 2500) pieces.push(...hitsBetween(FOREST.env, FOREST.world, storm, t, t + 2500));
    expect(pieces.map((h) => h.id)).toEqual(whole.map((h) => h.id));
    for (const h of whole) expect(h.at).toBeGreaterThanOrEqual(0);
  });

  it('is mostly far: a crack only within a mile or so, the rumble longer and duller the farther', () => {
    const all = Array.from({ length: 400 }, (_, i) => thunderOf(SEED, i, 343));
    const median = all.map((t) => t.distance).sort((a, b) => a - b)[200]!;
    expect(median).toBeGreaterThan(5);
    for (const t of all) {
      expect(t.distance).toBeLessThanOrEqual(THUNDER_RANGE);
      expect(t.crack > 0).toBe(t.distance < 1.6);
    }
    const near = thunderOf(SEED, 1, 343);
    const far = all.reduce((a, b) => (b.distance > a.distance ? b : a));
    const close = all.reduce((a, b) => (b.distance < a.distance ? b : a));
    expect(far.cutoff).toBeLessThan(close.cutoff);
    expect(far.level).toBeLessThan(close.level);
    expect(far.duration).toBeGreaterThan(close.duration - 2);
    expect(near.rolls.length).toBeGreaterThanOrEqual(2);
    // Later on a Titan: the slower air.
    expect(thunderOf(SEED, 1, 194).delay).toBeGreaterThan(thunderOf(SEED, 1, 343).delay * 1.7);
  });

  it('rolls through its envelope, from silence to its peak and back', () => {
    const th = thunderOf(SEED, 7, 343);
    const curve = thunderEnvelope(th, 100);
    expect(curve.length).toBe(Math.ceil(th.duration * 100));
    expect(Math.max(...curve)).toBeCloseTo(1, 5);
    expect(curve[curve.length - 1]).toBe(0);
    for (const v of curve) expect(v).toBeGreaterThanOrEqual(0);
  });
});

describe('the place', () => {
  it('hears a seasonal biome in its season\'s look, as the scene shows it', () => {
    const env: Environment = { ...FOREST.env, variant: 'mixed', year: { hours: 100, tilt: 30, offset: 0 } };
    let winter: number | null = null;
    for (let t = 0; t < 100 * 3_600_000 && winter === null; t += 3_600_000) if (seasonNow(env, SEED, t) === 'winter') winter = t;
    expect(winter).not.toBeNull();
    const place = planetPlace({ key: 'p', now: () => winter!, env, seed: SEED });
    const { world: w } = place.at(winter!);
    expect(w.variant).toBe('winter');
    expect(w.cover.leaves).toBeLessThan(0.1);
  });

  it('takes the viewer\'s frozen moment and forced weather, the gusts on the real clock', () => {
    const place = planetPlace({ key: 'v', now: () => 0, env: FOREST.env, seed: SEED, weather: 'rain', time: 123_456 });
    const a = place.at(10_000);
    const b = place.at(20_000);
    expect(a.conditions.weather).toEqual(b.conditions.weather);
    expect(a.conditions.weather.rain).toBeGreaterThan(0);
    expect(a.conditions.gust).not.toBe(b.conditions.gust);
  });
});

describe('the raw material', () => {
  const random = () => seededRandom(9, 1);

  it('makes noise of three colours, the brown deepest', () => {
    const roughness = (s: Float32Array) => {
      const diff = new Float32Array(s.length - 1);
      for (let i = 1; i < s.length; i++) diff[i - 1] = s[i]! - s[i - 1]!;
      return rms(diff) / rms(s);
    };
    const white = noise('white', 48000, random());
    const pink = noise('pink', 48000, random());
    const brown = noise('brown', 48000, random());
    for (const s of [white, pink, brown]) expect(Math.max(...s.map(Math.abs))).toBeCloseTo(0.9, 5);
    expect(roughness(pink)).toBeLessThan(roughness(white));
    expect(roughness(brown)).toBeLessThan(roughness(pink));
  });

  it('makes textures of drops, seamless, most small and a few loud', () => {
    for (const kind of ['patter', 'plink', 'hail', 'ash'] as const) {
      const s = drops(kind, 8000, 2, 50, random());
      expect(s.length).toBe(16000);
      expect(Math.max(...s.map(Math.abs))).toBeCloseTo(0.9, 5);
      // Sparse: far quieter on the whole than at its peaks.
      expect(rms(s)).toBeLessThan(0.3);
    }
  });

  it('makes a place\'s echo that dies away', () => {
    const [l, r] = impulseResponse(8000, 1.5, 0.5, random());
    expect(l.length).toBe(12000);
    expect(r).not.toEqual(l);
    expect(rms(l.subarray(10800))).toBeLessThan(rms(l.subarray(100, 1300)) / 20);
  });
});
