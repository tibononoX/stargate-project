// The planets' water and ground to the ear (lib/ambience/ground.ts, groundTextures.ts; docs/SOUND_PLAN.md, phase 3):
// what each biome's water and ground do, when, their textures as rendered, their events as struck.
import { ATMOSPHERE_PRESETS, deriveEnvironment, seededRandom, tidalHeat, windSpeed, type Biome, type Environment, type Weather } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { loudestTenths } from '../src/lib/ambience/creatures.ts';
import { STRIKE_TRIM, chimeStrike, eventsPerMinute, featuresOf, geyserStrike, iceStrike, textureLevel, textureOf, waveStrike, type Feature, type GroundMoment } from '../src/lib/ambience/ground.ts';
import { TEXTURE_PEAK, TEXTURE_RATE, renderTexture, textureSeconds } from '../src/lib/ambience/groundTextures.ts';
import { bedsOf, groundBeds, groundHits, shoreNear, type Conditions } from '../src/lib/ambience/score.ts';
import { soundWorld } from '../src/lib/ambience/world.ts';

const world = (biome: Biome, variant?: string, seed = 4242) => {
  const env = { ...deriveEnvironment(seed), atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, biome, ...(variant ? { variant } : {}) } as Environment;
  return { env, world: soundWorld(env, seed) };
};
const CALM: Weather = {
  kind: 'clear', cover: 0, rain: 0, snow: 0, fog: 0, dust: 0, ash: 0, wind: 0.1, dark: 0, lightning: 0, liquid: 'water', sleet: 0, hail: 0,
  temperature: 15, eclipse: 0, front: null, layers: { high: 0, mid: 0, low: 0, convective: 0 }, anvil: 0, power: 1,
};
const when = (sun: number, weather: Partial<Weather> = {}, rest: Partial<Conditions> = {}): Conditions => {
  const w = { ...CALM, ...weather };
  const speed = windSpeed(w.wind);
  return { weather: w, lightning: 0, snowCover: 0, wet: 0, puddles: 0, speed: 343, wind: { mean: speed, speed, gust: 1, direction: 0 }, windAhead: speed, windPast: speed, change: { now: 0, soon: 0, upwind: 0, downwind: 0 }, sun, rising: true, season: null, aurora: 0, hush: 0, farStorm: 0, rainSwing: 1, ...rest };
};
const moment = (m: Partial<GroundMoment>): GroundMoment => ({ sun: 30, rising: true, temperature: 15, wind: 2, snowCover: 0, rain: 0, wet: 0, aurora: 0, ...m });
/** A world's own features (its aurora and its tides' tremors aside: they come from its sky and its giant). */
const kinds = (fs: Feature[]) => fs.filter((f) => f.kind !== 'aurora' && f.kind !== 'tremors').map((f) => (f.kind === 'texture' ? f.texture.id : f.kind));

describe('what the water and the ground do', () => {
  it('gives each biome its own, in the open, under the sea and underground', () => {
    expect(kinds(world('beach').world.features)).toEqual(['surf']);
    expect(kinds(world('swamp', 'mangrove').world.features)).toEqual(['lapping', 'bubbles', 'shrimp', 'wood']);
    expect(kinds(world('swamp', 'cypress').world.features)).toEqual(['lapping', 'bubbles', 'wood']);
    expect(kinds(world('geothermal', 'geysers').world.features)).toEqual(['springs', 'geysers']);
    expect(kinds(world('volcanic', 'lava').world.features)).toEqual(['lava', 'eruptions']);
    expect(kinds(world('volcanic', 'ash').world.features)).toEqual(['eruptions']);
    expect(kinds(world('saltflat', 'crust').world.features)).toEqual(['crust']);
    expect(kinds(world('crystal', 'glass').world.features)).toEqual(['glass']);
    expect(kinds(world('rocky', 'pillars').world.features)).toEqual(['tones']);
    expect(kinds(world('rocky', 'barren').world.features)).toEqual([]);
    expect(world('ice', 'pack').world.features[0]).toMatchObject({ kind: 'ice', sea: true });
    expect(kinds(world('undersea', 'coral').world.features)).toEqual(['sea', 'seaBubbles', 'snaps']);
    expect(kinds(world('undersea', 'kelp').world.features)).toEqual(['sea', 'seaBubbles', 'snaps', 'kelp']);
    expect(kinds(world('undersea', 'abyss').world.features)).toEqual(['sea']);
    // (A rock cave's water: ambienceRealms.test.ts.)
    expect(kinds(world('cavern', 'magma').world.features)).toEqual(['lava', 'steam', 'cave']);
    expect(kinds(world('icecave', 'moulin').world.features)).toEqual(['trickle', 'ice', 'falls', 'breath', 'cave']);
    expect(kinds(world('icecave', 'fumarole').world.features)).toEqual(['trickle', 'ice', 'steam']);
    expect(kinds(world('icecave', 'gloom').world.features).filter((k) => k !== 'draught')).toEqual(['ice', 'cave']);
    // The same every time, and each planet its own.
    expect(world('beach', undefined, 7).world.features).toEqual(world('beach', undefined, 7).world.features);
    const periods = new Set([1, 2, 3, 4, 5, 6].map((s) => (world('beach', undefined, s).world.features[0] as { period: number }).period));
    expect(periods.size).toBeGreaterThan(4);
    for (const p of periods) {
      expect(p).toBeGreaterThanOrEqual(7);
      expect(p).toBeLessThanOrEqual(14);
    }
  });

  it("erupts oftener on a moon its giant's tides knead", () => {
    for (let seed = 1; seed < 400; seed++) {
      const { env, world: w } = world('volcanic', 'ash', seed);
      const often = 1 + 2 * tidalHeat(env, seed);
      const eruptions = w.features.find((f) => f.kind === 'eruptions') as Extract<Feature, { kind: 'eruptions' }>;
      expect(eruptions.interval).toBeLessThanOrEqual(Math.max(2, Math.round(10 / often)));
      expect(eruptions.interval).toBeGreaterThanOrEqual(Math.max(2, Math.round(3 / often)));
    }
  });
});

describe('its textures', () => {
  it('renders each as loud while it sounds as every voice, its peaks held, the same every time, each loop its own', () => {
    for (const id of ['lapping', 'bubbles', 'springs', 'lava', 'shrimp', 'crust'] as const) {
      const texture = textureOf(id, 11);
      const seconds = textureSeconds(texture, 0);
      const [l, r] = renderTexture(texture, TEXTURE_RATE, seconds, 0);
      expect(l.length).toBe(Math.round(TEXTURE_RATE * seconds));
      let peak = 0;
      for (let i = 0; i < l.length; i++) peak = Math.max(peak, Math.abs(l[i]!), Math.abs(r[i]!));
      expect(peak, id).toBeLessThanOrEqual(TEXTURE_PEAK + 1e-6);
      const tenths = loudestTenths(l, r, TEXTURE_RATE);
      expect(tenths, id).toBeLessThanOrEqual(0.2 + 1e-6);
      // Either as loud as every voice while it sounds, or held by its peaks (a sparse crackle).
      expect(Math.abs(tenths - 0.2) < 1e-3 || Math.abs(peak - TEXTURE_PEAK) < 1e-3, id).toBe(true);
      expect(renderTexture(texture, TEXTURE_RATE, seconds, 0)[0]).toEqual(l);
      // The second loop its own: its loudness tenth by tenth unlike the first's.
      const profile = (x: Float32Array) => Array.from({ length: 40 }, (_, k) => x.slice(k * 2400, (k + 1) * 2400).reduce((a, v) => a + v * v, 0));
      expect(profile(renderTexture(texture, TEXTURE_RATE, textureSeconds(texture, 1), 1)[0]), id).not.toEqual(profile(l));
    }
  });

  it("makes its two sides unlike, as a wide field heard through two ears", () => {
    const [l, r] = renderTexture(textureOf('springs', 3), TEXTURE_RATE, 7, 0);
    let lr = 0;
    let ll = 0;
    let rr = 0;
    for (let i = 0; i < l.length; i++) {
      lr += l[i]! * r[i]!;
      ll += l[i]! ** 2;
      rr += r[i]! ** 2;
    }
    expect(lr / Math.sqrt(ll * rr)).toBeLessThan(0.5);
  });

  it('laps more in the wind and not at all frozen, bubbles more in the warmth, crackles a salt crust as it heats and cools', () => {
    expect(textureLevel('lapping', moment({ wind: 10 }))).toBeGreaterThan(2 * textureLevel('lapping', moment({ wind: 0 })));
    expect(textureLevel('lapping', moment({ temperature: -10 }))).toBe(0);
    expect(textureLevel('bubbles', moment({ temperature: 25 }))).toBeGreaterThan(textureLevel('bubbles', moment({ temperature: 2 })));
    expect(textureLevel('crust', moment({ sun: 10, rising: true }))).toBeGreaterThan(3 * textureLevel('crust', moment({ sun: 60 })));
    expect(textureLevel('crust', moment({ sun: 3, rising: false }))).toBeGreaterThan(3 * textureLevel('crust', moment({ sun: 60 })));
    expect(textureLevel('lava', moment({}))).toBe(1);
  });
});

describe('its events', () => {
  const random = () => seededRandom(9, 1);

  it("strikes each as it happens: a wave, a geyser, the ice's ping gliding down, a shard's modes", () => {
    // Water's are made whole (liquids.test.ts).
    const wave = waveStrike(0.8, false, random());
    expect(wave.made).toMatchObject({ of: 'wave', cliffs: false });
    const geyser = geyserStrike(random());
    expect(geyser.made!.of).toBe('geyser');
    expect(geyser.length).toBeGreaterThan(20);
    const ping = iceStrike('ping', random());
    for (const p of ping.partials) expect(p.to).toBeLessThan(p.from / 4);
    const chime = chimeStrike(random());
    expect(chime.partials[1]!.from / chime.partials[0]!.from).toBeCloseTo(2.76, 6);
    // Each kind its trim.
    expect(wave.trim).toBe(STRIKE_TRIM.wave);
    expect(geyser.trim).toBe(STRIKE_TRIM.geyser);
  });

  it('sings the ice on cold still nights, rings the shards in a strong wind, ticks the glass at dusk and dawn, drops snow where it lies', () => {
    expect(eventsPerMinute('ping', moment({ sun: -20, temperature: -20, wind: 0.5 }))).toBeGreaterThan(15);
    expect(eventsPerMinute('ping', moment({ sun: 30, temperature: -20, wind: 0.5 }))).toBe(0);
    expect(eventsPerMinute('ping', moment({ sun: -20, temperature: -20, wind: 10 }))).toBe(0);
    // Wood from a fresh wind up; dry leaves in any breeze, unless the rain or the snow holds them down.
    for (const kind of ['timber', 'branch', 'deadFrond'] as const) {
      expect(eventsPerMinute(kind, moment({ wind: 3 })), kind).toBe(0);
      expect(eventsPerMinute(kind, moment({ wind: 20 })), kind).toBeGreaterThan(7);
    }
    expect(eventsPerMinute('litter', moment({ wind: 8 }))).toBeGreaterThan(5);
    expect(eventsPerMinute('litter', moment({ wind: 8, wet: 0.6 }))).toBe(0);
    expect(eventsPerMinute('litter', moment({ wind: 8, snowCover: 0.6 }))).toBe(0);
    expect(eventsPerMinute('chime', moment({ wind: 5 }))).toBe(0);
    expect(eventsPerMinute('chime', moment({ wind: 18 }))).toBeGreaterThan(15);
    expect(eventsPerMinute('tick', moment({ sun: 0 }))).toBeGreaterThan(20);
    expect(eventsPerMinute('tick', moment({ sun: 50 }))).toBe(0);
    expect(eventsPerMinute('snow', moment({ snowCover: 0 }))).toBe(0);
    expect(eventsPerMinute('snow', moment({ snowCover: 1, wind: 10 }))).toBeGreaterThan(2);
    expect(eventsPerMinute('crack', moment({ temperature: -2, sun: 40 }))).toBeGreaterThan(2 * eventsPerMinute('crack', moment({ temperature: -30, sun: -20 })));
  });

  it('plays the same events for every player, windows joining with no gap or double', () => {
    const { world: w } = world('ice', 'pack');
    const c = when(-20, { temperature: -20, wind: 0.05 });
    const whole = groundHits(w, c, 1_000_000, 1_300_000);
    expect(whole.length).toBeGreaterThan(30);
    expect(groundHits(w, c, 1_000_000, 1_300_000)).toEqual(whole);
    const parts = [...groundHits(w, c, 1_000_000, 1_123_456), ...groundHits(w, c, 1_123_456, 1_300_000)];
    expect(parts.map((h) => h.id).sort()).toEqual(whole.map((h) => h.id).sort());
    expect(new Set(whole.map((h) => h.id)).size).toBe(whole.length);
  });

  it("breaks a wave each swell's period, bigger in the wind; erupts each geyser once in its interval", () => {
    const { world: beach } = world('beach', undefined, 5);
    const period = (beach.features[0] as { period: number }).period;
    const waves = groundHits(beach, when(30), 0, period * 1000 * 20);
    expect(waves.length).toBe(20);
    const level = (c: Conditions) => groundHits(beach, c, 0, period * 1000 * 20).reduce((a, h) => a + (h.voice === 'strike' ? h.level : 0), 0);
    expect(level(when(30, { wind: 0.8 }))).toBeGreaterThan(level(when(30, { wind: 0 })));
    // Frozen over, the sea is silent: no wave, no far wash.
    expect(groundHits(beach, when(30, { temperature: -20 }), 0, period * 1000 * 20)).toEqual([]);
    expect(groundBeds(beach, when(30, { temperature: -20 }))).toEqual([]);
    const { world: basin } = world('geothermal', 'geysers', 6);
    const geysers = (basin.features.find((f) => f.kind === 'geysers') as Extract<Feature, { kind: 'geysers' }>).geysers;
    const span = Math.max(...geysers.map((g) => g.interval)) * 60_000 * 6;
    const hits = groundHits(basin, when(30), 0, span).filter((h) => h.id.startsWith('geyser:'));
    geysers.forEach((g, i) => {
      const own = hits.filter((h) => h.id.startsWith(`geyser:${i}:`));
      // (Its last interval may run past the span, its eruption with it.)
      expect(own.length).toBeLessThanOrEqual(Math.ceil(span / (g.interval * 60_000)));
      expect(own.length).toBeGreaterThanOrEqual(Math.floor(span / (g.interval * 60_000)));
    });
  });

  it('breaks, in a 3D world, as far off as its shore is and from its side: fainter as a line of breakers is, never louder than the beach', () => {
    const { world: beach } = world('beach', undefined, 5);
    const surf = beach.features[0] as Extract<Feature, { kind: 'surf' }>;
    const at = (far?: number, side?: number) => ({ ...beach, features: [{ ...surf, ...(far === undefined ? {} : { far }), ...(side === undefined ? {} : { side }) }] });
    expect(shoreNear(undefined)).toBe(1);
    expect(shoreNear(10)).toBe(1);
    expect(shoreNear(160)).toBeCloseTo(0.5, 9);
    const span = surf.period * 1000 * 20;
    const loud = (w: typeof beach) => groundHits(w, when(30, { wind: 0.5 }), 0, span).reduce((a, h) => a + (h.voice === 'strike' ? h.level : 0), 0);
    expect(loud(at(40))).toBeCloseTo(loud(beach), 9);
    expect(loud(at(400)) / loud(beach)).toBeCloseTo(Math.sqrt(40 / 400), 6);
    expect(groundBeds(at(400), when(30, { wind: 0.5 }))[0]!.level / groundBeds(beach, when(30, { wind: 0.5 }))[0]!.level).toBeCloseTo(Math.sqrt(40 / 400), 6);
    // From its side: to the right, every wave to the right.
    for (const h of groundHits(at(100, 0.9), when(30, { wind: 0.5 }), 0, span)) expect(h.pan).toBeGreaterThan(0.6);
  });

  it('carries its beds in the open air: the textures, the surf\'s wash, the pillars only in the wind', () => {
    expect(bedsOf(world('swamp', 'mangrove').world, when(30)).filter((b) => b.voice === 'texture').map((b) => b.id)).toEqual(['lapping', 'bubbles', 'shrimp']);
    expect(groundBeds(world('beach').world, when(30)).map((b) => b.voice)).toEqual(['wash']);
    const pillars = world('rocky', 'pillars').world;
    expect(groundBeds(pillars, when(30, { wind: 0 }))).toEqual([]);
    expect(groundBeds(pillars, when(30, { wind: 0.9 }))[0]).toMatchObject({ voice: 'tones' });
    // The rain on a lava lake: its hiss.
    expect(groundBeds(world('volcanic', 'lava').world, when(30, { rain: 0.6 }))[0]!.params.rain).toBe(0.6);
    // A cloud forest drips always; a lowland one not in dry weather.
    expect(bedsOf(world('jungle', 'cloud').world, when(30)).some((b) => b.id === 'drip')).toBe(true);
    expect(bedsOf(world('jungle', 'lowland').world, when(30)).some((b) => b.id === 'drip')).toBe(false);
  });
});
