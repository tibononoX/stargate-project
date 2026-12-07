// The planets' life to the ear (lib/ambience/life.ts, creatures.ts; docs/SOUND_PLAN.md, phase 2): which creatures a
// planet has, what they sing, when, and their choruses as rendered.
import { ALIEN_BIOMES, ATMOSPHERE_PRESETS, BIOMES, deriveEnvironment, planetBody, windSpeed, type Biome, type Environment, type Weather } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { CHORUS_PEAK, CHORUS_RATE, DRONE_LOOPS, callLength, chorusSeconds, loudestTenths, renderChorus, renderDrone, warmedCall } from '../src/lib/ambience/creatures.ts';
import { NO_LIFE, activity, chorusPace, dayPart, lifeOf, songOf, type LifeMoment, type Singer, type SongKind } from '../src/lib/ambience/life.ts';
import { bedsOf, hitsBetween, lifeBeds, lifeHits, type Conditions } from '../src/lib/ambience/score.ts';
import { phraseOf, renderSong } from '../src/lib/ambience/vocal.ts';
import { soundWorld } from '../src/lib/ambience/world.ts';

const world = (biome: Biome, seed = 4242, variant?: string, earth = false) => {
  const env = { ...deriveEnvironment(seed), atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, biome, ...(variant ? { variant } : {}) } as Environment;
  return { env, world: soundWorld(env, seed, earth) };
};
const SEEDS = Array.from({ length: 12 }, (_, i) => i + 1);

const CALM: Weather = {
  kind: 'clear', cover: 0, rain: 0, snow: 0, fog: 0, dust: 0, ash: 0, wind: 0.1, dark: 0, lightning: 0, liquid: 'water', sleet: 0, hail: 0,
  temperature: 20, eclipse: 0, front: null, layers: { high: 0, mid: 0, low: 0, convective: 0 }, anvil: 0, power: 1,
};
/** Conditions by hand: the sun's height, its way, the season and the weather given. */
const when = (sun: number, rising: boolean | null = true, weather: Partial<Weather> = {}, rest: Partial<Conditions> = {}): Conditions => {
  const w = { ...CALM, ...weather };
  const speed = windSpeed(w.wind);
  return { weather: w, lightning: 0, snowCover: 0, wet: 0, puddles: 0, speed: 343, wind: { mean: speed, speed, gust: 1, direction: 0 }, windAhead: speed, windPast: speed, change: { now: 0, soon: 0, upwind: 0, downwind: 0 }, sun, rising, season: 'spring', aurora: 0, hush: 0, farStorm: 0, rainSwing: 1, ...rest };
};
const moment = (m: Partial<LifeMoment>): LifeMoment => ({ sun: 30, rising: true, season: 'spring', temperature: 20, rain: 0, snow: 0, fog: 0, wind: 1, wet: 0, ...m });

const EARTH_SONGS: SongKind[] = ['whistle', 'trill', 'warble', 'chirps', 'coo', 'caw', 'hoot', 'churr', 'cry', 'pipe', 'howl', 'roar', 'whoop', 'bugle', 'bellow'];

describe('who lives there', () => {
  it('gives life only where it is complex (a fungal cavern the only cave), and none in the gate room', () => {
    for (const biome of BIOMES) {
      for (const seed of [1, 2, 3]) {
        const { env, world: w } = world(biome, seed);
        const complex = planetBody(env, seed).life === 'complex';
        const heard = w.life.singers.length + w.life.choruses.length + w.life.drones.length > 0;
        if (!complex) expect(w.life, `${biome} ${seed}`).toEqual(NO_LIFE);
        else expect(heard, `${biome} ${seed}`).toBe(true);
      }
    }
    expect(world('forest', 1, undefined, true).world.life).toEqual(NO_LIFE);
    for (const biome of ['rocky', 'volcanic', 'crystal', 'desert'] as const) expect(world(biome).world.life).toEqual(NO_LIFE);
  });

  it("never gives an alien world Earth's kinds, nor an Earth-like one alien kinds", () => {
    for (const biome of BIOMES) {
      for (const seed of SEEDS) {
        const { life } = world(biome, seed).world;
        const alien = ALIEN_BIOMES.includes(biome);
        for (const s of life.singers) expect(alien ? s.class === 'alien' : s.class !== 'alien', `${biome} ${s.kind}`).toBe(true);
        for (const c of life.choruses) expect(alien ? c.class === 'alien' : c.class !== 'alien', `${biome} ${c.kind}`).toBe(true);
        if (alien) for (const s of life.singers) expect(EARTH_SONGS).not.toContain(s.kind);
      }
    }
  });

  it('gives each planet its own species, the same every time, richer in a jungle than on the tundra', () => {
    expect(world('forest', 7).world.life).toEqual(world('forest', 7).world.life);
    const pitches = new Set(SEEDS.map((s) => world('forest', s).world.life.singers[0]?.pitch));
    expect(pitches.size).toBeGreaterThan(8);
    const count = (biome: Biome) => SEEDS.reduce((n, s) => { const l = world(biome, s).world.life; return n + l.singers.length + l.choruses.length; }, 0) / SEEDS.length;
    expect(count('jungle')).toBeGreaterThan(count('tundra') + 3);
    for (const seed of SEEDS) {
      const birds = world('forest', seed).world.life.singers.filter((s) => s.class === 'bird' && s.active === 'dawn');
      expect(birds.length).toBeGreaterThanOrEqual(1);
      expect(birds.length).toBeLessThanOrEqual(6);
    }
    // The same species whatever the season's look.
    const forest = (variant: string) => world('forest', 7, variant).world.life.singers.map((s) => [s.kind, s.pitch]);
    expect(forest('winter')).toEqual(forest('mixed'));
  });

  it("puts frogs where there is water to call from, bees where there are flowers, and each alien world's own", () => {
    const frogs = (biome: Biome, variant?: string) => SEEDS.filter((s) => world(biome, s, variant).world.life.choruses.some((c) => c.kind === 'frogs')).length;
    expect(frogs('swamp')).toBe(SEEDS.length);
    expect(frogs('heath', 'bog')).toBeGreaterThan(frogs('heath', 'moor'));
    expect(frogs('beach')).toBe(0);
    const bees = (variant: string) => SEEDS.filter((s) => world('plains', s, variant).world.life.drones.some((d) => d.kind === 'bees')).length;
    expect(bees('flowers')).toBeGreaterThan(bees('grass'));
    expect(world('spires').world.life.drones.map((d) => d.kind)).toContain('pipes');
    expect(world('floaters', 4242, 'tethered').world.life.singers.map((s) => s.kind)).toContain('creak');
    expect(world('floaters', 4242, 'drifting').world.life.singers.map((s) => s.kind)).not.toContain('creak');
    expect(world('fungal', 4242, 'lichen').world.life.singers.map((s) => s.kind)).toContain('rattle');
    expect(world('lantern').world.life.choruses.map((c) => c.kind)).toContain('glass');
  });
});

describe('their songs', () => {
  const singer = (kind: SongKind, pitch = 3000): Pick<Singer, 'kind' | 'seed' | 'pitch'> => ({ kind, seed: 99, pitch });
  const steady = () => 0.5;

  it("sings each version the same way, a shade different each time, and each version its own", () => {
    const a = songOf(singer('whistle'), 0, steady);
    expect(songOf(singer('whistle'), 0, steady)).toEqual(a);
    const b = songOf(singer('whistle'), 0, () => 0.9);
    expect(b.spec.take).not.toBe(a.spec.take);
    expect(b.pace).not.toBe(a.pace);
    expect(Math.abs(Math.log2(b.pace))).toBeLessThan(0.05);
    expect(renderSong(a.spec).samples).toEqual(renderSong(a.spec).samples);
    expect(renderSong(b.spec).samples).not.toEqual(renderSong(a.spec).samples);
    expect(renderSong(songOf(singer('whistle'), 1, steady).spec).samples).not.toEqual(renderSong(a.spec).samples);
    // (How each kind sounds: vocal.test.ts.)
    expect(a.length).toBeCloseTo(phraseOf(a.spec).length / a.pace, 9);
  });
});

describe('when they sing', () => {
  it("sings the dawn chorus, less at dusk, little at midday, not at night; the night's birds then", () => {
    const dawn = dayPart('dawn', 2, true);
    expect(dawn).toBeCloseTo(1, 6);
    expect(dayPart('dawn', 2, false)).toBeLessThan(0.7 * dawn);
    expect(dayPart('dawn', 60, true)).toBeLessThan(0.3);
    expect(dayPart('dawn', -20, true)).toBe(0);
    expect(dayPart('night', -20, true)).toBe(1);
    expect(dayPart('night', 30, true)).toBe(0);
    expect(dayPart('dusk', -4, false)).toBeGreaterThan(dayPart('dusk', -4, true));
    // A locked world's sun stands still: no dawn there, only day or night.
    expect(dayPart('dawn', 2, null)).toBeLessThan(0.5);
  });

  it('keeps insects quiet in the cold, crickets faster in the warmth (Dolbear), cicadas to the heat of the day', () => {
    const crickets = { class: 'insect' as const, active: 'night' as const };
    expect(activity(crickets, moment({ sun: -20, temperature: 8 }))).toBe(0);
    expect(activity(crickets, moment({ sun: -20, temperature: 22 }))).toBeGreaterThan(0.4);
    expect(chorusPace('dolbear', 20)).toBeCloseTo(1, 6);
    expect(chorusPace('dolbear', 30)).toBeGreaterThan(1.5);
    expect(chorusPace('dolbear', 10)).toBeLessThan(0.4);
    expect(chorusPace('none', 35)).toBe(1);
    const cicadas = { class: 'insect' as const, active: 'heat' as const };
    expect(activity(cicadas, moment({ sun: 50, temperature: 30, season: 'summer' }))).toBeGreaterThan(0.9);
    expect(activity(cicadas, moment({ sun: 5, temperature: 30, season: 'summer' }))).toBe(0);
  });

  it('hushes birds and insects in rain, wind and winter, not frogs, who call more on wet ground', () => {
    const bird = { class: 'bird' as const, active: 'dawn' as const };
    const fine = activity(bird, moment({ sun: 2 }));
    expect(activity(bird, moment({ sun: 2, rain: 0.8 }))).toBeLessThan(0.25 * fine);
    expect(activity(bird, moment({ sun: 2, wind: 20 }))).toBeLessThan(0.3 * fine);
    expect(activity(bird, moment({ sun: 2, season: 'winter' }))).toBeLessThan(0.2 * fine);
    const frog = { class: 'frog' as const, active: 'night' as const };
    const dry = activity(frog, moment({ sun: -20 }));
    expect(activity(frog, moment({ sun: -20, wet: 1 }))).toBeGreaterThan(1.5 * dry);
    expect(activity(frog, moment({ sun: -20, rain: 0.5 }))).toBeGreaterThan(dry);
    expect(activity(frog, moment({ sun: -20, season: 'winter' }))).toBe(0);
    // A tether creaks as the wind blows, whatever the hour.
    expect(activity({ class: 'alien', active: 'wind' }, moment({ wind: 12, sun: -30 }))).toBe(1);
    expect(activity({ class: 'alien', active: 'wind' }, moment({ wind: 0 }))).toBe(0);
  });
});

describe('the score of life', () => {
  const forest = world('forest', 7);
  const birds = (hits: ReturnType<typeof lifeHits>) => hits.filter((h) => h.id.startsWith('life:bird'));

  it('sings the same phrases for every player, windows joining with no gap or double', () => {
    const c = when(2, true);
    const whole = lifeHits(forest.world, c, 1_000_000, 1_120_000);
    expect(lifeHits(forest.world, c, 1_000_000, 1_120_000)).toEqual(whole);
    const parts = [...lifeHits(forest.world, c, 1_000_000, 1_047_300), ...lifeHits(forest.world, c, 1_047_300, 1_120_000)];
    expect(parts.map((h) => h.id).sort()).toEqual(whole.map((h) => h.id).sort());
    expect(new Set(whole.map((h) => h.id)).size).toBe(whole.length);
    // Each individual a phrase at most in each slot of 5 s, within it.
    for (const h of whole) {
      const slot = Number(h.id.split(':').at(-1));
      expect(h.at).toBeGreaterThanOrEqual(slot * 5000);
      expect(h.voice === 'song' && h.at + h.song.length * 1000).toBeLessThanOrEqual((slot + 1) * 5000 + 1e-6);
    }
  });

  it('sings most at dawn, less at midday, not at night; the near louder and brighter than the far', () => {
    const count = (c: Conditions) => birds(lifeHits(forest.world, c, 0, 1_800_000)).length;
    const dawn = count(when(2, true));
    expect(dawn).toBeGreaterThan(30);
    expect(count(when(60, true))).toBeLessThan(0.5 * dawn);
    expect(count(when(-30, true))).toBe(0);
    for (const h of lifeHits(forest.world, when(2, true), 0, 600_000)) {
      if (h.voice !== 'song') continue;
      const singer = forest.world.life.singers.find((s) => h.id.startsWith(`life:${s.id}:`))!;
      const who = singer.individuals[Number(h.id.split(':')[2])]!;
      expect(h.level).toBeCloseTo(singer.level * Math.min(1, 15 / who.distance), 9);
      expect(h.cutoff).toBeLessThanOrEqual(16000);
      expect(h.echo).toBeGreaterThan(0.1);
    }
  });

  it('plays the choruses as their species are about: crickets on a warm night, not a cold one, at the pace of the warmth', () => {
    const jungle = world('jungle', 3).world;
    const night = (temperature: number) => lifeBeds(jungle, when(-20, false, { temperature }, { season: 'summer' }));
    const crickets = night(26).find((b) => b.chorus?.kind === 'crickets');
    expect(crickets).toBeDefined();
    expect(crickets!.params.pace).toBeCloseTo(chorusPace('dolbear', 26), 9);
    expect(night(6).filter((b) => b.chorus?.class === 'insect')).toEqual([]);
    // The beds of the open air carry them.
    expect(bedsOf(jungle, when(-20, false, { temperature: 26 }, { season: 'summer' })).some((b) => b.voice === 'chorus')).toBe(true);
    // The wind through the spires' holes only as it blows.
    const spires = world('spires').world;
    expect(lifeBeds(spires, when(30, true, { wind: 0 })).find((b) => b.voice === 'pipes')).toBeUndefined();
    expect(lifeBeds(spires, when(30, true, { wind: 0.8 })).find((b) => b.voice === 'pipes')!.level).toBeGreaterThan(0.01);
  });

  it('is in the hits of the open air, and nowhere without air', () => {
    const c = when(2, true);
    expect(hitsBetween(forest.env, forest.world, c, 0, 120_000).some((h) => h.voice === 'song')).toBe(true);
    const airless = world('forest', 7);
    const none = soundWorld({ ...airless.env, atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere }, 7);
    expect(hitsBetween(airless.env, none, c, 0, 120_000)).toEqual([]);
  });
});

describe('the choruses as sound', () => {
  const chorusOf = (biome: Biome, kind: string, seed = 3) => {
    for (let s = seed; s < seed + 40; s++) {
      const c = world(biome, s).world.life.choruses.find((x) => x.kind === kind);
      if (c) return c;
    }
    throw new Error(`no ${kind}`);
  };

  it('renders a loop as loud while it calls as every voice, its peaks held, the same every time, each layer its own', () => {
    const crickets = chorusOf('jungle', 'crickets');
    const seconds = chorusSeconds(crickets.call, 0);
    const [l, r] = renderChorus(crickets, CHORUS_RATE, seconds, 0);
    expect(l.length).toBe(Math.round(CHORUS_RATE * seconds));
    let e = 0;
    let peak = 0;
    for (let i = 0; i < l.length; i++) {
      e += l[i]! ** 2 + r[i]! ** 2;
      peak = Math.max(peak, Math.abs(l[i]!), Math.abs(r[i]!));
    }
    const rms = Math.sqrt(e / (2 * l.length));
    expect(peak).toBeLessThanOrEqual(CHORUS_PEAK + 1e-6);
    // As loud while it calls as every voice (its loudest tenths of a second about -14 dB), quieter overall.
    expect(loudestTenths(l, r, CHORUS_RATE)).toBeCloseTo(0.2, 3);
    expect(rms).toBeLessThan(0.2);
    expect(rms).toBeGreaterThan(0.03);
    expect(renderChorus(crickets, CHORUS_RATE, seconds, 0)[0]).toEqual(l);
    expect(renderChorus(crickets, CHORUS_RATE, chorusSeconds(crickets.call, 1), 1)[0].slice(0, 1000)).not.toEqual(l.slice(0, 1000));
    // Its two loops never line up, and each holds its whole calls.
    expect(chorusSeconds(crickets.call, 1) / seconds).toBeCloseTo(1.21, 6);
    expect(seconds).toBeGreaterThanOrEqual(callLength(crickets.call));
  });

  it('calls quicker in the warmth, hardly higher: never a tape sped up', () => {
    const { call } = chorusOf('jungle', 'crickets');
    const [hot, cold] = [warmedCall(call, 1.6), warmedCall(call, 0.4)];
    expect(call.period / hot.period).toBeCloseTo(1.6, 6);
    expect(hot.pulseRate / call.pulseRate).toBeGreaterThan(1.3);
    expect(hot.pulse.f / call.pulse.f).toBeLessThan(1.1);
    expect(cold.pulse.f / call.pulse.f).toBeGreaterThan(0.85);
    expect(callLength(cold)).toBeLessThan(cold.period);
  });

  it('loops the bees and the bladders without a seam, as loud as every voice', () => {
    for (const drone of [{ id: 'bees', kind: 'bees', class: 'insect', pitch: 220 }, { id: 'bladders', kind: 'bladders', class: 'alien', pitches: [58, 83, 121] }] as const) {
      const [l, r] = renderDrone({ ...drone, ...(drone.kind === 'bladders' ? { pitches: [...drone.pitches] } : {}) } as Parameters<typeof renderDrone>[0]);
      const { rate, seconds } = DRONE_LOOPS[drone.kind];
      expect(l.length).toBe(rate * seconds);
      expect(loudestTenths(l, r, rate)).toBeCloseTo(0.2, 2);
      // No jump where it joins, against its own steps elsewhere.
      let step = 0;
      for (let i = 1; i < l.length; i++) step = Math.max(step, Math.abs(l[i]! - l[i - 1]!));
      expect(Math.abs(l[0]! - l[l.length - 1]!), drone.kind).toBeLessThanOrEqual(step);
    }
  });

  it("sings at its species' pitch: a cricket chorus's tone at its carrier", () => {
    const crickets = chorusOf('jungle', 'crickets');
    const [l] = renderChorus(crickets, CHORUS_RATE, chorusSeconds(crickets.call, 0), 0);
    // Zero crossings where it sounds: twice its carrier a second.
    let crossings = 0;
    let loud = 0;
    for (let i = 1; i < l.length; i++) {
      if (Math.abs(l[i]!) > 0.01 || Math.abs(l[i - 1]!) > 0.01) {
        loud++;
        if ((l[i]! > 0) !== (l[i - 1]! > 0)) crossings++;
      }
    }
    const f = (crossings / loud) * (CHORUS_RATE / 2);
    expect(f / crickets.call.pulse.f).toBeGreaterThan(0.85);
    expect(f / crickets.call.pulse.f).toBeLessThan(1.15);
  });
});
