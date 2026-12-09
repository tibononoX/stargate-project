// The special worlds to the ear (docs/SOUND_PLAN.md, phase 4): under the sea, underground, a gas giant's moon (its
// eclipse, its tides' tremors) and the aurora's sounds.
import { ATMOSPHERE_PRESETS, deriveEnvironment, tidalHeat, windSpeed, type Biome, type Environment, type Weather } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { auroraActivity } from '../src/lib/aurora.ts';
import { activity, dayPart } from '../src/lib/ambience/life.ts';
import { eventsPerMinute, textureOf, type Feature, type GroundMoment } from '../src/lib/ambience/ground.ts';
import { caveWater } from '../src/lib/ambience/caves.ts';
import { auroraAt, bedsOf, groundHits, hitsBetween, inWater, lifeBeds, lifeHits, lifeMoment, thunderOf, type Conditions } from '../src/lib/ambience/score.ts';
import { soundWorld } from '../src/lib/ambience/world.ts';

const world = (biome: Biome, variant?: string, seed = 4242, patch: Partial<Environment> = {}) => {
  const env = { ...deriveEnvironment(seed), atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, biome, ...(variant ? { variant } : {}), ...patch } as Environment;
  return { env, world: soundWorld(env, seed) };
};
const CALM: Weather = {
  kind: 'clear', cover: 0, rain: 0, snow: 0, fog: 0, dust: 0, ash: 0, wind: 0.1, dark: 0, lightning: 0, liquid: 'water', sleet: 0, hail: 0,
  temperature: 15, eclipse: 0, front: null, layers: { high: 0, mid: 0, low: 0, convective: 0 }, anvil: 0, power: 1,
};
const when = (sun: number, weather: Partial<Weather> = {}, rest: Partial<Conditions> = {}): Conditions => {
  const w = { ...CALM, ...weather };
  const speed = windSpeed(w.wind);
  return { weather: w, lightning: 0, snowCover: 0, wet: 0, puddles: 0, speed: 343, wind: { mean: speed, speed, gust: 1, direction: 0 }, windAhead: speed, windPast: speed, change: { now: 0, soon: 0, upwind: 0, downwind: 0 }, sun, rising: true, season: 'spring', aurora: 0, hush: 0, farStorm: 0, rainSwing: 1, ...rest };
};
const moment = (m: Partial<GroundMoment>): GroundMoment => ({ sun: 30, rising: true, temperature: 15, wind: 2, snowCover: 0, rain: 0, wet: 0, aurora: 0, ...m });
/** A cave of this look with this water (its gate somewhere warm enough for any). */
const cave = (variant: string, water: string) => {
  for (let seed = 1; seed < 400; seed++) {
    const made = world('cavern', variant, seed);
    if (caveWater(made.env, seed, made.world.variant) === water) return made.world;
  }
  throw new Error(`no ${water} ${variant} cave`);
};
const bed = (beds: ReturnType<typeof bedsOf>, id: string) => beds.find((b) => b.id === id);
const count = (hits: ReturnType<typeof groundHits>, prefix: string) => hits.filter((h) => h.id.startsWith(prefix)).length;

describe('under the sea', () => {
  it('carries its sound through the water: as loud, steeply muffled, the deeper the more, hardly losing more over distance', () => {
    expect(world('undersea', 'coral').world.air).toEqual({ level: 1, cutoff: 950, absorb: 0.02 });
    expect(world('undersea', 'kelp').world.air.cutoff).toBeLessThan(800);
    expect(world('undersea', 'abyss').world.air.cutoff).toBeLessThan(500);
  });

  it('travels at water\'s speed (the owner): a strike on the sea heard 4.3 times sooner, echoes back sooner, no telling from where', () => {
    const reef = world('undersea', 'coral').world;
    const strike = thunderOf(4242, 1, 3, 343);
    expect(strike.delay).toBeCloseTo(8.75, 1);
    expect(inWater(reef, strike)).toMatchObject({ water: true, distance: 3 });
    expect(inWater(reef, strike).delay).toBeCloseTo(3000 / 1480, 2);
    // From the surface a mile up, a second more; a flash in the cloud comes through the air; in the open, nothing changes.
    expect(inWater(world('undersea', 'abyss').world, thunderOf(4242, 1, 0.2, 343)).delay).toBeCloseTo(1.02, 1);
    const cloud = thunderOf(4242, 1, 3, 343, 0, 'cloud');
    expect(inWater(reef, cloud)).toBe(cloud);
    expect(inWater(world('beach', 'tropical').world, strike)).toBe(strike);
    expect(reef.space.predelay).toBeCloseTo(0.011, 3);
    const { env, world: w } = world('undersea', 'coral');
    for (const h of hitsBetween(env, w, when(30), 0, 600_000)) expect(Math.abs(h.pan)).toBeLessThan(0.3);
  });

  it("plays the water's drone and swell, the rain on the surface a hiss in the shallows, none of it in the deep", () => {
    const reef = bedsOf(world('undersea', 'coral').world, when(30, { rain: 0.8 }));
    expect(bed(reef, 'sea')!.params.rain).toBeCloseTo(0.8, 9);
    expect(bed(reef, 'seaBubbles')).toBeDefined();
    expect(bed(reef, 'snaps')).toBeDefined();
    expect(bed(bedsOf(world('undersea', 'kelp').world, when(30, { rain: 0.8 })), 'sea')!.params.rain).toBeCloseTo(0.4, 9);
    const deep = bedsOf(world('undersea', 'abyss').world, when(30, { rain: 0.8 }));
    expect(bed(deep, 'sea')!.params.rain).toBe(0);
    for (const id of ['snaps', 'seaBubbles']) expect(bed(deep, id)).toBeUndefined();
  });

  it("gives a reef its fish grunting and knocking, the deep something large's far moan, whatever the hour", () => {
    const reef = world('undersea', 'coral').world.life;
    expect(reef.singers.length).toBeGreaterThanOrEqual(2);
    for (const s of reef.singers) expect(['grunt', 'knock']).toContain(s.kind);
    const deep = world('undersea', 'abyss').world.life.singers;
    expect(deep.map((s) => s.kind)).toEqual(['moan']);
    expect(deep[0]!.individuals[0]!.distance).toBeGreaterThan(500);
    const fish = reef.singers[0]!;
    expect(activity(fish, lifeMoment(when(-40)))).toBe(activity(fish, lifeMoment(when(40))));
    expect(lifeHits(world('undersea', 'coral').world, when(-40), 0, 600_000).length).toBeGreaterThan(10);
  });

  it('creaks the kelp with the swell', () => {
    const hits = groundHits(world('undersea', 'kelp').world, when(30), 0, 3_600_000);
    const creaks = count(hits, 'creak:');
    expect(creaks).toBeGreaterThan(60);
    expect(creaks).toBeLessThan(120);
  });
});

describe('underground', () => {
  it('drips, mostly its echo, more in a wet spell', () => {
    // (How they sound: liquids.test.ts.)
    const wet = cave('dark', 'wet');
    const dry = bed(bedsOf(wet, when(30)), 'drips')!;
    expect(dry.params.wet).toBe(1);
    expect(bed(bedsOf(wet, when(30, { rain: 0.6 })), 'drips')!.level).toBeGreaterThan(dry.level);
  });

  it('gives each cave its own water: many never drip (the owner: "not all caves should have it")', () => {
    const waters = Array.from({ length: 300 }, (_, i) => {
      const { env, world: w } = world('cavern', 'dark', i + 1, { day: { ...deriveEnvironment(i + 1).day, latitude: 10 } });
      return caveWater(env, i + 1, w.variant);
    });
    const share = (water: string) => waters.filter((w) => w === water).length / waters.length;
    // (Frozen caves count as dry: how many freeze follows each world's axis's tilt, shared environment.ts `gateTemperature`.)
    for (const [water, about] of [['dry', 0.3], ['damp', 0.2], ['wet', 0.32], ['stream', 0.18]] as const) expect(Math.abs(share(water) - about), water).toBeLessThan(0.1);
    // Dry: no water at all, the air moving in its passages instead. Damp: a lone drop every few seconds or more.
    const dry = cave('dark', 'dry');
    expect(bedsOf(dry, when(30)).map((b) => b.id)).toEqual(['draught']);
    expect(count(groundHits(dry, when(30), 0, 3_600_000), 'drop:')).toBe(0);
    const damp = cave('dark', 'damp');
    expect(bed(bedsOf(damp, when(30)), 'drips')).toBeUndefined();
    const points = (damp.features.find((f) => f.kind === 'drops') as Extract<Feature, { kind: 'drops' }>).points;
    expect(count(groundHits(damp, when(30), 0, 3_600_000), 'drop:')).toBeCloseTo(points.reduce((n, p) => n + 3600 / p.period, 0), -1);
    for (const p of points) expect(p.period).toBeGreaterThanOrEqual(4);
    expect(bed(bedsOf(cave('dark', 'stream'), when(30)), 'stream')).toBeDefined();
    // Fungi always have some; a world without water none; a dry shaft only the rain that falls in.
    for (let seed = 1; seed < 60; seed++) expect(caveWater(world('cavern', 'fungi', seed).env, seed, 'fungi')).not.toBe('dry');
    for (let seed = 1; seed < 60; seed++) expect(caveWater(world('cavern', 'dark', seed, { atmosphere: ATMOSPHERE_PRESETS.mars.atmosphere }).env, seed, 'dark')).toBe('dry');
    const shaft = cave('shaft', 'dry');
    expect(bed(bedsOf(shaft, when(30)), 'drips')).toBeUndefined();
    expect(bed(bedsOf(shaft, when(30, { rain: 0.6 })), 'drips')).toBeDefined();
  });

  it("drops a pebble now and then, cracks a magma cave's hot rock, freezes an ice cave's water in the cold, its frost tinkling down", () => {
    const stones = count(groundHits(cave('dark', 'dry'), when(30), 0, 3_600_000), 'stone:');
    expect(stones).toBeGreaterThan(12);
    expect(stones).toBeLessThan(50);
    expect(count(groundHits(cave('magma', 'dry'), when(30), 0, 3_600_000), 'spall:')).toBeGreaterThan(40);
    expect(count(groundHits(cave('magma', 'dry'), when(30), 0, 3_600_000), 'sizzle:')).toBe(0);
    expect(count(groundHits(cave('magma', 'damp'), when(30), 0, 3_600_000), 'sizzle:')).toBeGreaterThan(70);
    const fed = new Set<boolean>();
    for (let seed = 1; seed < 30; seed++) {
      const moulin = world('icecave', 'moulin', seed).world;
      const { fed: own } = moulin.features.find((f) => f.kind === 'falls') as Extract<Feature, { kind: 'falls' }>;
      fed.add(own);
      expect(bed(bedsOf(moulin, when(30, { temperature: 1 })), 'falls')!.level).toBeGreaterThan(0.06);
      const cold = bedsOf(moulin, when(30, { temperature: -30 }));
      for (const id of ['falls', 'trickle']) expect((bed(cold, id)?.level ?? 0) > 0, id).toBe(own);
    }
    expect(fed.size).toBe(2);
    const blue = world('icecave', 'blue').world;
    expect(count(groundHits(blue, when(30, { temperature: -30 }), 0, 3_600_000), 'frost:')).toBeGreaterThan(35);
    expect(count(groundHits(blue, when(30, { temperature: 0 }), 0, 3_600_000), 'frost:')).toBe(0);
  });

  it("rings a crystal cave's crystals as its drips fall, about twice a minute", () => {
    const chimes = count(groundHits(cave('crystals', 'wet'), when(30), 0, 3_600_000), 'chime:');
    expect(chimes).toBeGreaterThan(90);
    expect(chimes).toBeLessThan(150);
  });

  it("breathes where it opens to the sky: moaning as the wind blows outside, the rain muffled through it; never when still and dry", () => {
    const shaft = world('cavern', 'shaft').world;
    expect(bed(bedsOf(shaft, when(30, { wind: 0 })), 'breath')).toBeUndefined();
    const windy = bed(bedsOf(shaft, when(30, { wind: 0.8 })), 'breath')!;
    expect(windy.params.wind).toBeGreaterThan(0.5);
    expect(bed(bedsOf(shaft, when(30, { wind: 0, rain: 0.8 })), 'breath')!.params.rain).toBeCloseTo(0.8, 9);
    expect(bed(bedsOf(world('cavern', 'dark').world, when(30, { wind: 0.8 })), 'breath')).toBeUndefined();
  });

  it("gives each look its own: a magma cave its lava and steam, a fungal one its crickets night and day, an ice cave its ice", () => {
    const magma = bedsOf(world('cavern', 'magma').world, when(30)).map((b) => b.id);
    expect(magma).toEqual(['lava', 'steam']);
    const fungi = world('cavern', 'fungi').world;
    const crickets = (sun: number) => lifeBeds(fungi, when(sun)).find((b) => b.id === 'caveCrickets')!.level;
    expect(crickets(-40)).toBeGreaterThan(0);
    expect(crickets(40)).toBe(crickets(-40));
    expect(bed(bedsOf(world('icecave', 'moulin').world, when(30)), 'falls')).toBeDefined();
    // An ice cave's ice quieter than a glacier's; its gloom quieter still.
    const ice = (w: { features: Feature[] }) => w.features.find((f) => f.kind === 'ice') as Extract<Feature, { kind: 'ice' }>;
    expect(ice(world('icecave', 'blue').world).rate).toBe(0.35);
    expect(ice(world('icecave', 'gloom').world).rate).toBe(0.15);
    expect(ice(world('ice', 'glacier').world).rate).toBeUndefined();
  });
});

describe("a gas giant's moon", () => {
  it('goes quiet as at dusk in its eclipse by day, the night\'s insects starting, all of it back with the light', () => {
    const bird = { class: 'bird' as const, active: 'dawn' as const };
    const crickets = { class: 'insect' as const, active: 'night' as const };
    const day = when(35, { temperature: 22 }, { season: 'summer' });
    const dark = when(35, { temperature: 22, eclipse: 1 }, { season: 'summer' });
    expect(lifeMoment(dark).sun).toBe(-10);
    expect(lifeMoment(dark).rising).toBe(false);
    expect(activity(bird, lifeMoment(day))).toBeGreaterThan(0.2);
    expect(activity(bird, lifeMoment(dark))).toBe(0);
    expect(dayPart('night', lifeMoment(dark).sun, false)).toBe(1);
    expect(activity(crickets, lifeMoment(day))).toBe(0);
    expect(activity(crickets, lifeMoment(dark))).toBeGreaterThan(0.5);
  });

  it("shudders now and then where its giant's tides knead it, a few to a dozen times an hour", () => {
    let found = 0;
    for (let seed = 1; seed < 600 && found < 3; seed++) {
      const { env, world: w } = world('rocky', 'barren', seed);
      const heat = tidalHeat(env, seed);
      const tremors = w.features.find((f) => f.kind === 'tremors') as Extract<Feature, { kind: 'tremors' }> | undefined;
      if (heat < 0.3) {
        expect(tremors).toBeUndefined();
        continue;
      }
      found++;
      expect(tremors!.perHour).toBe(Math.round(2 + 10 * heat));
      const hits = count(groundHits(w, when(30), 0, 10 * 3_600_000), 'tremor:');
      expect(hits / 10).toBeGreaterThan(tremors!.perHour * 0.5);
      expect(hits / 10).toBeLessThan(tremors!.perHour * 1.6);
    }
    expect(found).toBeGreaterThan(0);
  });
});

describe('the aurora', () => {
  it('crackles and claps only under a strong aurora, rarely and faintly', () => {
    expect(eventsPerMinute('crackle', moment({ aurora: 0.2 }))).toBe(0);
    expect(eventsPerMinute('crackle', moment({ aurora: 0.95 }))).toBeGreaterThan(1);
    expect(eventsPerMinute('crackle', moment({ aurora: 0.95 }))).toBeLessThanOrEqual(1.2);
    expect(eventsPerMinute('clap', moment({ aurora: 0.4 }))).toBe(0);
    for (let seed = 1; seed < 200; seed++) {
      const { world: w } = world('tundra', 'polar', seed);
      if (!w.features.some((f) => f.kind === 'aurora')) continue;
      const strong = groundHits(w, when(-30, {}, { aurora: 0.95 }), 0, 3_600_000);
      expect(count(strong, 'crackle:')).toBeGreaterThan(20);
      expect(groundHits(w, when(-30, {}, { aurora: 0 }), 0, 3_600_000).some((h) => h.id.startsWith('crackle:'))).toBe(false);
      return;
    }
    throw new Error('no world with an aurora');
  });

  it("hears it as the scene shows it: at night, under a clear sky, where it hangs near; never under the sea or underground", () => {
    expect(world('undersea', 'coral').world.auroraOf).toBeNull();
    expect(world('cavern', 'dark').world.auroraOf).toBeNull();
    for (let seed = 1; seed < 300; seed++) {
      const { env, world: w } = world('tundra', 'polar', seed, {});
      if (!w.auroraOf) continue;
      const polar = { ...env, day: { ...env.day, latitude: 68 } };
      // A moment of a strong display (its star's storms come and go: scanned over a few weeks).
      let at = -1;
      for (let t = 0; t < 40 * 24 * 3_600_000 && at < 0; t += 1_800_000) if (auroraActivity(w.auroraOf.system, seed, t) > 0.6) at = t;
      if (at < 0) continue;
      const night = auroraAt(w, polar, at, -30, 0);
      expect(night).toBeGreaterThan(0);
      expect(auroraAt(w, polar, at, 20, 0)).toBe(0);
      expect(auroraAt(w, polar, at, -30, 1)).toBe(0);
      return;
    }
    throw new Error('no world with a strong aurora');
  });
});
