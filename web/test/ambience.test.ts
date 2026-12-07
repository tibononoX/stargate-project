// The planets' soundscapes (lib/ambience/, docs/SOUND_PLAN.md): what a planet is to the ear, what plays at each
// moment, and the raw material made by code. The mixer itself is tested in ambienceEngine.test.ts.
import {
  ATMOSPHERE_PRESETS, BIOMES, VARIANTS, deriveEnvironment, lightningAt, nextLightning, seasonNow, seededRandom, starSystem, systemMs, weatherAt, windAt, windSpeed,
  type Biome, type Environment, type Weather,
} from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { farStormAt, planetPlace } from '../src/lib/ambience/engine.ts';
import { AUDIBLE, GALE, bedsOf, conditionsAt, downpour, gameLevel, hitsBetween, inOutbreak, landInWind, landRoll, mixOf, plantLevel, rainSwingAt, stormBase, thunderAir, thunderOf, thunderSpl, thunderThrough, WATER_SPEED, windLevel, windUnderRain, type Conditions } from '../src/lib/ambience/score.ts';
import { drops, echoDecayAt, hailstones, impulseResponse, noise, outdoorImpulse, rms } from '../src/lib/ambience/textures.ts';
import { AIRLESS, CAVE_SPACES, SEA_DEPTH, absorbOf, airOf, landOf, soundWorld, speedOfSound } from '../src/lib/ambience/world.ts';
import { caveCloseness } from '../src/lib/realms.ts';
import { narrow } from '../src/lib/ambience/render.ts';

const SEED = 4242;
const world = (patch: Partial<Environment>, seed = SEED, earth = false) => {
  const env: Environment = { ...deriveEnvironment(seed), atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, ...patch };
  return { env, world: soundWorld(env, seed, earth) };
};
const FOREST = world({ biome: 'forest', variant: 'mixed' });

const CALM: Weather = {
  kind: 'clear', cover: 0, rain: 0, snow: 0, fog: 0, dust: 0, ash: 0, wind: 0.1, dark: 0, lightning: 0, liquid: 'water', sleet: 0, hail: 0,
  temperature: 15, eclipse: 0, front: null, layers: { high: 0, mid: 0, low: 0, convective: 0 }, anvil: 0, power: 1,
};
/** Conditions by hand: the weather given, its wind as the weather engine's mean (no gust), dry ground, no swing. */
const at = (weather: Partial<Weather>, rest: Partial<Conditions> = {}): Conditions => {
  const w = { ...CALM, ...weather };
  const speed = windSpeed(w.wind);
  return { weather: w, lightning: 0, snowCover: 0, wet: 0, puddles: 0, speed: 343, wind: { mean: speed, speed, gust: 1, direction: 0 }, windAhead: speed, windPast: speed, change: { now: 0, soon: 0, upwind: 0, downwind: 0 }, sun: 30, rising: true, season: null, aurora: 0, hush: 0, farStorm: 0, rainSwing: 1, ...rest };
};
const bed = (beds: ReturnType<typeof bedsOf>, id: string) => beds.find((b) => b.id === id);

describe('the air', () => {
  it('carries nothing without air, less and duller in a thin one, a little more in a thick one', () => {
    expect(airOf(ATMOSPHERE_PRESETS.earth.atmosphere)).toEqual({ level: 1, cutoff: 20000, absorb: expect.closeTo(1, 6) });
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

  it("gives the speed of sound from the air's warmth and gases", () => {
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
    expect(hitsBetween(airless.env, airless.world, at({}, { lightning: 1, farStorm: 1 }), 0, 600_000)).toEqual([]);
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
    // Each planet's edges and twigs are their own thickness (its whistles their own pitch), a few mm.
    const edges = [1, 2, 3, 4, 5].map((s) => world({ biome: 'rocky' }, s).world.cover.edges);
    expect(new Set(edges.map((e) => e[0])).size).toBeGreaterThan(3);
    for (const [thin, thick] of edges) {
      expect(thin).toBeGreaterThanOrEqual(4);
      expect(thick).toBeLessThanOrEqual(25);
    }
  });

  it("puts the gate under the sea, in a cave, in the open, or in the SGC's gate room", () => {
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

describe('the land', () => {
  const lands = (biome: Environment['biome']) => [1, 2, 3, 4, 5, 6, 7, 8].map((seed) => world({ biome, variant: undefined }, seed).world.land);
  const mean = (values: number[]) => values.reduce((a, b) => a + b, 0) / values.length;

  it('answers a thunder from the ranges the scene draws: more as the land closes round the gate', () => {
    const rocky = lands('rocky').map((l) => l.enclosure);
    const plains = lands('plains').map((l) => l.enclosure);
    const swamp = lands('swamp').map((l) => l.enclosure);
    // Cliffs and bare ranges close a gate in; a plain, a swamp hardly; an open shore sometimes not at all.
    expect(mean(rocky)).toBeGreaterThan(0.7);
    expect(mean(plains)).toBeLessThan(0.4);
    expect(mean(swamp)).toBeLessThan(0.3);
    expect(Math.min(...lands('beach').map((l) => l.enclosure))).toBeLessThan(0.05);
    for (const biome of BIOMES) {
      for (const land of lands(biome)) {
        expect(land.enclosure).toBeGreaterThanOrEqual(0);
        expect(land.enclosure).toBeLessThanOrEqual(1);
        // Ranges within about 9 km (an echo after 50 s at most), each answering weaker than the thunder itself.
        for (const echo of land.echoes) {
          expect(echo.distance).toBeGreaterThan(0);
          expect(echo.distance).toBeLessThanOrEqual(9);
          expect(echo.strength).toBeGreaterThan(0);
          expect(echo.strength).toBeLessThan(1);
        }
      }
    }
    // Seeded: the same land each time.
    expect(landOf(FOREST.env, SEED)).toEqual(FOREST.world.land);
  });

  it('has none under the sea, in a cave or in the gate room', () => {
    for (const w of [world({ biome: 'undersea', variant: 'coral' }), world({ biome: 'cavern', variant: 'dark' }), world({ biome: 'icecave', variant: 'blue' }), world({ biome: 'rocky' }, 1, true)]) {
      expect(w.world.land).toEqual({ echoes: [], enclosure: 0 });
    }
  });

  it('rolls a thunder on louder and longer as the land closes in', () => {
    expect(landRoll(0).level).toBeLessThan(landRoll(0.5).level);
    expect(landRoll(0.5).level).toBeLessThan(landRoll(1).level);
    expect(landRoll(0).length).toBeLessThan(landRoll(1).length);
    // An open plain about 8 to 12 dB under a valley among cliffs.
    const db = 20 * Math.log10(landRoll(1).level / landRoll(0).level);
    expect(db).toBeGreaterThan(8);
    expect(db).toBeLessThan(12);
  });

  it("lets the wind weaken, dull and flutter the land's echoes, more as it blows", () => {
    const calm = landInWind(0);
    expect(calm).toEqual({ level: 1, roll: 1, dull: 1, flutter: 0 });
    let last = calm;
    for (const speed of [3, 8, 15, GALE]) {
      const now = landInWind(speed);
      expect(now.level).toBeLessThan(last.level);
      expect(now.roll).toBeLessThan(last.roll);
      expect(now.dull).toBeLessThan(last.dull);
      expect(now.flutter).toBeGreaterThan(last.flutter);
      last = now;
    }
    // A gale scatters them by 8 dB or more, takes the highs down an octave; never more than that.
    expect(20 * Math.log10(landInWind(GALE).level)).toBeLessThan(-7.9);
    expect(landInWind(GALE).dull).toBeCloseTo(0.5, 6);
    expect(landInWind(2 * GALE)).toEqual(landInWind(GALE));
  });

  it("takes an echo's highs through the planet's own air, as it does a thunder's", () => {
    for (const preset of Object.values(ATMOSPHERE_PRESETS)) {
      expect(airOf(preset.atmosphere).absorb).toBe(absorbOf(preset.atmosphere));
      expect(thunderAir(preset.atmosphere, 343).absorb).toBe(absorbOf(preset.atmosphere));
    }
    expect(absorbOf(ATMOSPHERE_PRESETS.earth.atmosphere)).toBeCloseTo(1, 6);
  });
});

describe('under cover', () => {
  const strike = (distance: number, kind: 'ground' | 'cloud' = 'ground', speed = 343) => thunderOf(SEED, 7, distance, speed, 0, kind, undefined, 1.2);
  const db = (v: number) => 20 * Math.log10(v);

  it('leaves a thunder as it is in the open air, and lets none under the mountain', () => {
    expect(FOREST.world.shelter).toEqual({ by: 'sky' });
    expect(thunderThrough(FOREST.world, strike(0.3))).toBeNull();
    const earth = world({ biome: 'plains' }, 1, true).world;
    expect(earth.shelter).toEqual({ by: 'mountain' });
    expect(thunderThrough(earth, strike(0.3))!.level).toBe(0);
  });

  it("lets a thunder into the sea whole only from overhead (Snell's window), a dull rumble from elsewhere, less the deeper", () => {
    const reef = world({ biome: 'undersea', variant: 'coral' }).world;
    const kelp = world({ biome: 'undersea', variant: 'kelp' }).world;
    const abyss = world({ biome: 'undersea', variant: 'abyss' }).world;
    expect(reef.shelter).toEqual({ by: 'water', depth: SEA_DEPTH.coral });
    expect(abyss.shelter).toEqual({ by: 'water', depth: SEA_DEPTH.abyss });
    const over = thunderThrough(reef, strike(0.02))!;
    const off = thunderThrough(reef, strike(3))!;
    // A strike just by the gate comes in more than 10 dB louder than one 3 km off, which is a rumble 20 dB down.
    expect(db(over.level / off.level)).toBeGreaterThan(10);
    expect(db(off.level)).toBeCloseTo(-20, 0);
    // A flash in the cloud right overhead comes in too; one 3 km off doesn't.
    expect(thunderThrough(reef, strike(0.05, 'cloud'))!.level).toBeGreaterThan(3 * thunderThrough(reef, strike(3, 'cloud'))!.level);
    // Never its crack: half a kilohertz at most, from nowhere in particular, the water's echo with it.
    for (const d of [0.02, 0.3, 3, 15]) {
      const through = thunderThrough(reef, strike(d))!;
      expect(through.cutoff).toBeLessThanOrEqual(500);
      expect(through.width).toBeLessThan(0.3);
      expect(through.echo).toBeGreaterThan(0);
    }
    // Deeper, less: a kelp forest's 20 m, the abyss about 23 dB under the reef.
    expect(thunderThrough(kelp, strike(0.3))!.level).toBeLessThan(thunderThrough(reef, strike(0.3))!.level);
    expect(db(thunderThrough(abyss, strike(0.3))!.level / thunderThrough(reef, strike(0.3))!.level)).toBeCloseTo(-22.7, 0);
    // The window is the air's speed of sound over the water's: a faster air's is wider, so more comes in.
    expect(thunderThrough(reef, strike(0.15, 'ground', 600))!.level).toBeGreaterThan(thunderThrough(reef, strike(0.15))!.level);
    expect(WATER_SPEED).toBe(1480);
  });

  it('lets a thunder into a cave through its opening, or only its rumble through the rock, less in a chamber', () => {
    const shaft = world({ biome: 'cavern', variant: 'shaft' }).world;
    const dark = world({ biome: 'cavern', variant: 'dark' }).world;
    const moulin = world({ biome: 'icecave', variant: 'moulin' }).world;
    expect(shaft.shelter).toMatchObject({ by: 'rock', opening: true });
    expect(moulin.shelter).toMatchObject({ by: 'rock', opening: true });
    expect(dark.shelter).toMatchObject({ by: 'rock', opening: false });
    const open = thunderThrough(shaft, strike(2))!;
    const shut = thunderThrough(dark, strike(2))!;
    const scale = (w: typeof shaft) => 1 - 0.35 * (w.shelter.by === 'rock' ? w.shelter.closeness : 0);
    // Through the opening about 13 dB down, its highs to 1.5 kHz; through the rock about 26 dB down, the rumble alone.
    expect(db(open.level / scale(shaft))).toBeCloseTo(-13.2, 0);
    expect(db(shut.level / scale(dark))).toBeCloseTo(-26, 0);
    expect(open.cutoff).toBeGreaterThan(1000);
    expect(shut.cutoff).toBeLessThanOrEqual(200);
    // A strike near enough to shake the ground comes through the rock louder; a flash in the cloud doesn't.
    expect(thunderThrough(dark, strike(0.2))!.level).toBeGreaterThan(3 * shut.level);
    expect(thunderThrough(dark, strike(0.2, 'cloud'))!.level).toBeCloseTo(shut.level, 6);
    // Most of what is heard in a cave is its own echo.
    expect(open.echo).toBeGreaterThan(0.5);
    // A chamber, deeper in, less than a hall.
    const seeds = Array.from({ length: 60 }, (_, i) => i + 1);
    const hall = seeds.find((s) => caveCloseness({ biome: 'cavern' }, s) === 0)!;
    const chamber = seeds.find((s) => caveCloseness({ biome: 'cavern' }, s) > 0.8)!;
    const at = (seed: number) => thunderThrough(world({ biome: 'cavern', variant: 'dark' }, seed).world, strike(2))!.level;
    expect(at(chamber)).toBeLessThan(0.75 * at(hall));
  });

  it('narrows a sound that came through water or rock: from one place at 0, as it was at 1', () => {
    const pair = (): [Float32Array, Float32Array] => [Float32Array.from([1, 0, 0.5]), Float32Array.from([0, 1, -0.5])];
    const same = pair();
    narrow(same, 1);
    expect([...same[0]]).toEqual([1, 0, 0.5]);
    const one = pair();
    narrow(one, 0);
    expect([...one[0]]).toEqual([...one[1]]);
    expect([...one[0]]).toEqual([0.5, 0.5, 0]);
    const half = pair();
    narrow(half, 0.5);
    expect([...half[0]]).toEqual([0.75, 0.25, 0.25]);
    expect([...half[1]]).toEqual([0.25, 0.75, -0.25]);
  });

  it("gives each cave look its own echo, a wide hall's long and late, a chamber's shorter as it closes in", () => {
    for (const biome of ['cavern', 'icecave'] as const) for (const variant of VARIANTS[biome]) expect(CAVE_SPACES[variant], variant).toBeDefined();
    const seeds = Array.from({ length: 80 }, (_, i) => i + 1);
    const hall = seeds.find((s) => caveCloseness({ biome: 'cavern' }, s) === 0)!;
    const roomy = seeds.find((s) => caveCloseness({ biome: 'cavern' }, s) > 0.3 && caveCloseness({ biome: 'cavern' }, s) < 0.5)!;
    const tight = seeds.find((s) => caveCloseness({ biome: 'cavern' }, s) > 0.9)!;
    const space = (biome: 'cavern' | 'icecave', variant: string, seed: number) => world({ biome, variant: variant as Environment['variant'] }, seed).world.space;
    // By its walls: smooth ice rings longest and brightest, soft fungi least.
    expect(space('icecave', 'blue', hall).decay).toBeGreaterThan(space('cavern', 'dark', hall).decay);
    expect(space('cavern', 'dark', hall).decay).toBeGreaterThan(space('cavern', 'fungi', hall).decay);
    expect(space('icecave', 'blue', hall).brightness).toBeGreaterThan(space('cavern', 'dark', hall).brightness);
    expect(space('cavern', 'crystals', hall).brightness).toBeGreaterThan(space('cavern', 'fungi', hall).brightness);
    // By its size: a hall's echo the look's whole length, its first reflections from far walls; closer, shorter.
    const [h, r, t] = [hall, roomy, tight].map((s) => space('cavern', 'dark', s));
    expect(h!.decay).toBeCloseTo(CAVE_SPACES.dark!.decay, 6);
    expect(h!.decay).toBeGreaterThan(r!.decay);
    expect(r!.decay).toBeGreaterThan(t!.decay);
    expect(t!.decay).toBeGreaterThan(0.8);
    expect(h!.predelay!).toBeGreaterThan(r!.predelay!);
    expect(r!.predelay!).toBeGreaterThan(t!.predelay!);
    // The sea's: dull, longer over the abyss.
    expect(world({ biome: 'undersea', variant: 'abyss' }).world.space.decay).toBeGreaterThan(world({ biome: 'undersea', variant: 'coral' }).world.space.decay);
  });
});

describe('the wind', () => {
  it("blows as the weather engine's wind does (shared windAt: its speed, gusts and way)", () => {
    for (const kind of ['clear', 'rain', 'storm', 'blizzard'] as const) {
      const c = conditionsAt(FOREST.world, FOREST.env, 1000, 1000, { weather: kind });
      expect(c.wind).toEqual(windAt(FOREST.env, SEED, 1000, weatherAt(FOREST.env, SEED, 1000, kind)));
      expect(c.windAhead).toBe(windAt(FOREST.env, SEED, 2500, c.weather).speed);
      const w = bed(bedsOf(FOREST.world, c), 'wind')!;
      expect(w.params.speed).toBe(c.wind.speed);
      // (A thunderstorm's is louder: test/tempest.test.ts.)
      const usual = windLevel(c.wind.speed) * windUnderRain(c.weather.rain * c.rainSwing);
      if (kind === 'storm') expect(w.level).toBeGreaterThan(2 * usual);
      else expect(w.level).toBeCloseTo(usual, 12);
    }
    // The gusts move with the real time, even when the moment (a frozen viewer's) does not.
    const a = conditionsAt(FOREST.world, FOREST.env, 0, 5000);
    expect(a.wind).toEqual(windAt(FOREST.env, SEED, 0, a.weather));
  });

  it('is always a little heard in the open air, louder with its speed, a gale loud', () => {
    expect(windLevel(0)).toBeGreaterThan(AUDIBLE * 3);
    expect(windLevel(5)).toBeGreaterThan(windLevel(2));
    expect(windLevel(GALE)).toBeGreaterThan(windLevel(5) * 4);
    const calm = bed(bedsOf(FOREST.world, at({ wind: 0.1 })), 'wind')!;
    const gale = bed(bedsOf(FOREST.world, at({ wind: 1 })), 'wind')!;
    expect(gale.level).toBeGreaterThan(calm.level * 8);
    // Under the rain: a gale quieter than the heaviest rain, and a heavy rain masking most of it.
    const pouring = bedsOf(FOREST.world, at({ wind: 1, rain: 1 }));
    expect(bed(pouring, 'wind')!.level).toBeLessThan(0.5 * bed(pouring, 'rain')!.level);
    expect(bed(pouring, 'wind')!.level).toBeLessThan(0.5 * gale.level);
    expect(windLevel(GALE)).toBeLessThan(bed(pouring, 'rain')!.level);
  });

  it('rains louder still in a violent world’s downpours, by 5 dB at the very worst; as ever in any other rain', () => {
    const louder = (rain: number, lightning: number, power: number) => 20 * Math.log10(downpour({ rain, snow: 0, lightning, power }));
    expect(louder(1, 1, 1)).toBeCloseTo(0, 6);
    expect(louder(1, 0, 5)).toBe(0);
    expect(louder(1, 1, 3)).toBeGreaterThan(1);
    expect(louder(1, 1, 5)).toBeGreaterThan(louder(1, 1, 3) + 1);
    expect(louder(1, 1, 5)).toBeLessThan(5.1);
  });

  it('brings each gust from its side: the trees upwind hear it first', () => {
    const gusting = at({ wind: 0.6 }, { windAhead: 20, wind: { mean: 12, speed: 12, gust: 1, direction: Math.PI } });
    const trees = bed(bedsOf(FOREST.world, gusting), 'broadleaf')!;
    expect(trees.params).toMatchObject({ ahead: 20, speed: 12 });
    // As loud as the gust makes them there already.
    expect(trees.level).toBe(plantLevel(trees.plant!, 20));
    // Blowing to the left: it comes from the right.
    expect(trees.params.upwind).toBeCloseTo(1, 6);
    // And gone by, those downwind hear it still.
    const gone = at({ wind: 0.6 }, { windPast: 20 });
    expect(bed(bedsOf(FOREST.world, gone), 'broadleaf')!.level).toBe(plantLevel(trees.plant!, 20));
  });

  it('blows through what grows there, in its season, and over the land as it is', () => {
    const grown = (biome: Biome, variant: string, rest: Partial<Environment> = {}) => world({ biome, variant, ...rest }).world.cover.plants;
    const main = (biome: Biome, variant: string) => [...grown(biome, variant)].sort((a, b) => b.amount - a.amount)[0]?.kind;
    expect(['mixed', 'spring', 'autumn', 'winter'].map((v) => main('forest', v))).toEqual(['broadleaf', 'youngLeaves', 'dryLeaves', 'bareBranches']);
    expect([main('taiga', 'spruce'), main('taiga', 'larch'), main('beach', 'tropical'), main('jungle', 'lowland'), main('swamp', 'cypress'), main('savanna', 'dry'), main('plains', 'grass'), main('heath', 'moor'), main('frond', 'fronds'), main('floaters', 'tethered')]).toEqual(
      ['needles', 'softNeedles', 'palms', 'hardLeaves', 'reeds', 'dryGrass', 'grass', 'heather', 'fans', 'streamers'],
    );
    // Bare worlds have none, nor what the open air never reaches; bare hills (the editor's detail) no trees.
    for (const [biome, variant] of [['desert', 'erg'], ['ice', 'glacier'], ['rocky', 'barren'], ['saltflat', 'crust'], ['volcanic', 'lava'], ['undersea', 'kelp'], ['cavern', 'fungi']] as const) expect(grown(biome, variant), biome).toEqual([]);
    expect(grown('forest', 'mixed', { detail: 0 }).every((p) => p.amount === 0)).toBe(true);
    // Each planet's trees its own.
    expect(world({ biome: 'forest', variant: 'mixed' }, 5).world.cover.plants[0]!.seed).not.toBe(world({ biome: 'forest', variant: 'mixed' }, 6).world.cover.plants[0]!.seed);
    const relief = (biome: Biome, variant: string) => world({ biome, variant }).world.cover.relief;
    expect(relief('desert', 'canyon').hollow).toBe(1);
    expect(relief('saltflat', 'crust')).toMatchObject({ rough: 0, hollow: 0 });
    expect(relief('volcanic', 'ash').rough).toBeGreaterThan(0.8);
  });

  it('is drowned by the trees from a fresh breeze up (the owner: "sometimes louder than the wind itself"), still under the heaviest rain', () => {
    const trees = (wind: number, rest = {}) => bed(bedsOf(FOREST.world, at({ wind, ...rest })), 'broadleaf')!;
    const air = (wind: number) => bed(bedsOf(FOREST.world, at({ wind })), 'wind')!;
    expect(trees(0.1).level).toBeLessThan(air(0.1).level);
    for (const wind of [0.5, 0.7, 1]) expect(trees(wind).level, `${wind}`).toBeGreaterThan(1.2 * air(wind).level);
    const pouring = bedsOf(FOREST.world, at({ wind: 1, rain: 1 }));
    expect(bed(pouring, 'broadleaf')!.level).toBeLessThan(0.7 * bed(pouring, 'rain')!.level);
    expect(bed(pouring, 'broadleaf')!.params.wet).toBe(1);
    // Snow lying: grass under it is silent, a wood quieter.
    const plains = world({ biome: 'plains', variant: 'grass' }).world;
    expect(bed(bedsOf(plains, at({ wind: 0.7 }, { snowCover: 1 })), 'grass')!.level).toBeLessThan(0.1 * bed(bedsOf(plains, at({ wind: 0.7 })), 'grass')!.level);
    expect(bed(bedsOf(FOREST.world, at({ wind: 0.7 }, { snowCover: 1 })), 'broadleaf')!.level).toBeLessThan(0.8 * trees(0.7).level);
  });
});

describe('the rain', () => {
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
    expect(bed(bedsOf(FOREST.world, at({ hail: 0.6 })), 'hail')!.level).toBeGreaterThan(0.12);
    // Hail lands on what is there, the puddles too; snow lying muffles it.
    const hail = bed(bedsOf(FOREST.world, at({ hail: 0.6 }, { puddles: 1, snowCover: 0.5 })), 'hail')!;
    expect(hail.params.water).toBe(FOREST.world.ground.water);
    expect(hail.params.puddle).toBeCloseTo(0.5 * (1 - FOREST.world.ground.water));
    expect(hail.params.leaves).toBeLessThan(FOREST.world.ground.leaves);
    expect(hail.params.snow).toBe(0.5);
  });

  it('comes in bursts in showers, steadier under a front, the same for everyone', () => {
    const spread = (showery: number) => {
      const f = Array.from({ length: 2000 }, (_, i) => rainSwingAt(SEED, i * 1700, showery));
      const mean = f.reduce((a, b) => a + b, 0) / f.length;
      return { mean, sd: Math.sqrt(f.reduce((a, b) => a + (b - mean) ** 2, 0) / f.length), min: Math.min(...f), max: Math.max(...f) };
    };
    const steady = spread(0);
    const showers = spread(1);
    expect(steady.mean).toBeCloseTo(1, 1);
    expect(showers.sd).toBeGreaterThan(steady.sd * 3);
    expect(showers.max).toBeGreaterThan(1.4);
    expect(showers.min).toBeLessThan(0.6);
    // Smooth: a second changes it little.
    for (let i = 0; i < 500; i++) expect(Math.abs(rainSwingAt(SEED, i * 3000 + 1000, 1) - rainSwingAt(SEED, i * 3000, 1))).toBeLessThan(0.15);
    const swung = bed(bedsOf(FOREST.world, at({ rain: 0.5 }, { rainSwing: 1.5 })), 'rain')!;
    expect(swung.params.rain).toBeCloseTo(0.75);
    // A cold front's showers swing more than a warm front's rain.
    const cold = conditionsAt(FOREST.world, FOREST.env, 0, 0, { weather: { ...CALM, rain: 0.5, front: 'cold', layers: { ...CALM.layers, convective: 0.7 } } });
    expect(cold.rainSwing).toBe(rainSwingAt(SEED, 0, 0.7 * 1.4 + 0.4));
  });

  it('falls in the puddles it has made, apart from open water, and drips from the leaves during and after', () => {
    const dry = bed(bedsOf(FOREST.world, at({ rain: 0.6 })), 'rain')!;
    const puddled = bed(bedsOf(FOREST.world, at({ rain: 0.6 }, { puddles: 1 })), 'rain')!;
    expect(dry.params.puddle).toBe(0);
    expect(puddled.params.puddle).toBeGreaterThan(0.3);
    expect(puddled.params.water).toBe(dry.params.water);
    for (const { params: p } of [dry, puddled]) expect(p.leaves! + p.hard! + p.water! + p.puddle! + p.soft!).toBeCloseTo(1, 6);
    expect(bed(bedsOf(FOREST.world, at({ rain: 0.6 })), 'drip')!.level).toBeGreaterThan(AUDIBLE);
    // Well under the rain that made them.
    for (const rain of [0.2, 0.6, 1]) expect(bed(bedsOf(FOREST.world, at({ rain })), 'drip')!.level).toBeLessThan(0.75 * bed(bedsOf(FOREST.world, at({ rain })), 'rain')!.level);
    // The rain has stopped, the leaves still drip while they are wet; a dry wood doesn't.
    expect(bed(bedsOf(FOREST.world, at({}, { wet: 0.8 })), 'drip')!.level).toBeGreaterThan(AUDIBLE);
    expect(bed(bedsOf(FOREST.world, at({})), 'drip')).toBeUndefined();
    // On the lower leaves, the ground and the puddles under them; fewer as they dry; a gust shakes more loose.
    const drip = (rest: Partial<Conditions>) => bed(bedsOf(FOREST.world, at({}, { wet: 0.8, ...rest })), 'drip')!.params;
    for (const p of [drip({}), drip({ puddles: 1 })]) expect(p.leaves! + p.ground! + p.water!).toBeCloseTo(1, 6);
    expect(drip({ puddles: 1 }).water).toBeGreaterThan(drip({}).water! + 0.2);
    expect(drip({ wet: 0.2 }).rate).toBeLessThan(0.5 * drip({}).rate!);
    expect(drip({}).shake).toBe(0);
    expect(drip({ wind: { mean: 8, speed: 11, gust: 1.4, direction: 0 } }).shake).toBeGreaterThan(0.5);
    // A conifer's are finer.
    expect(bed(bedsOf(world({ biome: 'taiga' }).world, at({}, { wet: 0.8 })), 'drip')!.params.fine).toBeGreaterThan(drip({}).fine!);
    // A cloud forest drips in its fog; a desert has nothing to drip from.
    expect(bed(bedsOf(world({ biome: 'jungle', variant: 'cloud' }).world, at({ fog: 0.8 })), 'drip')).toBeDefined();
    expect(bed(bedsOf(world({ biome: 'desert', variant: 'erg' }).world, at({ rain: 1 }, { wet: 1 })), 'drip')).toBeUndefined();
  });
});

describe('the other beds', () => {
  it('lifts sand over about 5 m/s of wind, snow over about 10, and lets ash fall', () => {
    const desert = world({ biome: 'desert', variant: 'erg' }).world;
    expect(bed(bedsOf(desert, at({ dust: 0.8, wind: 0.1 })), 'drift')).toBeUndefined();
    const sand = bed(bedsOf(desert, at({ dust: 0.8, wind: 0.9 })), 'drift')!;
    expect(sand.params.snow).toBe(0);
    const ice = world({ biome: 'ice', variant: 'glacier' }).world;
    expect(bed(bedsOf(ice, at({ wind: 0.3 })), 'drift')).toBeUndefined();
    expect(bed(bedsOf(ice, at({ snow: 1, wind: 1 })), 'drift')!.params.snow).toBe(1);
    expect(bed(bedsOf(FOREST.world, at({ ash: 0.7 })), 'ash')!.level).toBeGreaterThan(AUDIBLE);
  });

  it("follows the planet's own weather (shared weatherAt), and a forced one", () => {
    const storm = conditionsAt(FOREST.world, FOREST.env, 0, 0, { weather: 'storm' });
    expect(storm.lightning).toBeGreaterThan(0);
    expect(bed(bedsOf(FOREST.world, storm), 'rain')!.level).toBeGreaterThan(0.08);
    const clear = conditionsAt(FOREST.world, FOREST.env, 0, 0, { weather: 'clear' });
    expect(clear.lightning).toBe(0);
    expect(bedsOf(FOREST.world, clear).map((b) => b.id)).toEqual(['wind', 'broadleaf', 'needles']);
  });

  it('hushes under snow: duller and quieter', () => {
    const clear = mixOf(FOREST.world, at({}));
    expect(clear).toEqual({ level: 1, cutoff: 20000, hush: 0 });
    const snowy = mixOf(FOREST.world, at({ snow: 0.5 }, { snowCover: 1 }));
    expect(snowy.hush).toBe(1);
    expect(snowy.cutoff).toBeLessThan(clear.cutoff / 2);
    expect(snowy.level).toBeLessThan(clear.level);
  });

  it("plays the gate room on Earth, and nothing of a planet's air there", () => {
    const earth = world({ biome: 'plains' }, 1, true);
    const storm = conditionsAt(earth.world, earth.env, 0, 0, { weather: 'storm', farStorm: 1 });
    expect(storm.lightning).toBe(0);
    expect(storm.farStorm).toBe(0);
    expect(bedsOf(earth.world, storm).map((b) => b.id)).toEqual(['roomTone', 'hum']);
    expect(bed(bedsOf(earth.world, storm), 'hum')!.params.mains).toBe(60);
    const hits = hitsBetween(earth.env, earth.world, storm, 0, 3_600_000);
    // Rare and far: about one every two minutes.
    expect(hits.length).toBeGreaterThan(15);
    expect(hits.length).toBeLessThan(60);
    expect(new Set(hits.map((h) => h.voice))).toEqual(new Set(['door', 'clank']));
  });

  it("gives the sea and the caves their own sounds, none of the open air's weather, and lets a storm above be heard there", () => {
    for (const [biome, variant] of [['undersea', 'kelp'], ['cavern', 'shaft'], ['icecave', 'moulin']] as const) {
      const w = world({ biome, variant });
      const c = conditionsAt(w.world, w.env, 0, 0, { weather: 'storm', farStorm: 1 });
      const beds = bedsOf(w.world, c).map((b) => b.voice);
      expect(beds.length).toBeGreaterThan(0);
      for (const weather of ['wind', 'rain', 'drip', 'hail', 'drift', 'ash'] as const) expect(beds).not.toContain(weather);
      const hits = hitsBetween(w.env, w.world, c, 0, 600_000);
      expect(hits.some((h) => h.voice === 'thunder')).toBe(true);
    }
    // None under the SGC's mountain.
    const earth = world({ biome: 'plains' }, 1, true);
    const c = conditionsAt(earth.world, earth.env, 0, 0, { weather: 'storm', farStorm: 1 });
    expect(c.lightning).toBe(0);
    expect(hitsBetween(earth.env, earth.world, c, 0, 600_000).some((h) => h.voice === 'thunder')).toBe(false);
  });
});

describe('the thunder', () => {
  const storm = conditionsAt(FOREST.world, FOREST.env, 0, 0, { weather: 'storm' });
  const seen = (hits: ReturnType<typeof hitsBetween>) => hits.filter((h) => h.id.startsWith('thunder:'));

  it('follows each flash the scene shows, from where it struck: its distance over the speed of sound', () => {
    const from = 1_000_000;
    const to = from + 600_000;
    const hits = seen(hitsBetween(FOREST.env, FOREST.world, storm, from, to));
    expect(hits.length).toBeGreaterThan(20);
    // Every flash (shared nextLightning, at the scene's strength), found again behind its thunder.
    const flashes: number[] = [];
    for (let t = from - 150_000; ; ) {
      const next = nextLightning(FOREST.env, SEED, t, storm.lightning, storm.weather.power);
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
      // Heard first from its nearest part: where a ground strike hit, a cloud flash's run kilometres up.
      const nearest = th.bolt.kind === 'ground' ? th.distance : Math.hypot(th.distance, th.bolt.cloud);
      expect(th.delay).toBeCloseTo((nearest * 1000) / storm.speed, 6);
      const flash = flashes.find((f) => Math.abs(f + th.delay * 1000 - hit.at) < 1e-6);
      expect(flash, hit.id).toBeDefined();
      const shown = lightningAt(FOREST.env, SEED, flash! + 1, storm.lightning, storm.weather.power);
      expect(hit.id).toBe(`thunder:${shown.id}`);
      // The distance the flash itself says (shared flashDistance), and whether it struck the ground (flashGrounds).
      expect(th.distance).toBeCloseTo(shown.distance, 9);
      expect(th.bolt.kind).toBe(shown.ground ? 'ground' : 'cloud');
      expect(Math.abs(hit.pan)).toBeLessThanOrEqual(0.85);
    }
  });

  it("runs a breaking cell's thunders into one rumble: each begun while the last still sounds, only its first and last spreading far", () => {
    const hits = seen(hitsBetween(FOREST.env, FOREST.world, { ...storm, lightning: 1 }, 1_000_000, 4_600_000));
    const compact = hits.filter((h) => h.voice === 'thunder' && h.thunder.bolt.compact);
    expect(compact.length).toBeGreaterThan(50);
    // Most of them within five seconds of the next.
    const soon = compact.filter((h) => hits.some((o) => o !== h && Math.abs(o.at - h.at) < 5000)).length;
    expect(soon / compact.length).toBeGreaterThan(0.95);
    const one = thunderOf(SEED, 1, 2, 343);
    expect(inOutbreak(one, { nth: 0, of: 1 }).bolt.compact).toBeUndefined();
    expect([0, 1, 2].map((nth) => inOutbreak(one, { nth, of: 3 }).bolt.compact ?? false)).toEqual([false, true, false]);
  });

  it('is close and strong under a full storm, only far at its edge', () => {
    const nearest = (lightning: number) =>
      Math.min(...seen(hitsBetween(FOREST.env, FOREST.world, { ...storm, lightning }, 0, 1_800_000)).map((h) => (h.voice === 'thunder' ? h.thunder.distance : Infinity)));
    expect(nearest(1)).toBeLessThan(1);
    expect(nearest(0.5)).toBeGreaterThan(3);
  });

  it('rumbles far off from storms the gate does not see, from their side', () => {
    const thunder = (hits: ReturnType<typeof hitsBetween>) => hits.filter((h) => h.voice === 'thunder');
    expect(thunder(hitsBetween(FOREST.env, FOREST.world, at({}), 0, 3_600_000))).toEqual([]);
    const coming = at({}, { farStorm: 1, wind: { mean: 5, speed: 5, gust: 1, direction: 0 } });
    const far = thunder(hitsBetween(FOREST.env, FOREST.world, coming, 0, 3_600_000));
    // Up to one in three slots of 6 s: about one every 18 s at full.
    expect(far.length).toBeGreaterThan(100);
    expect(far.length).toBeLessThan(300);
    for (const h of far) {
      if (h.voice !== 'thunder') throw new Error('thunder');
      expect(h.id.startsWith('far:')).toBe(true);
      expect(h.thunder.distance).toBeGreaterThanOrEqual(9);
      expect(h.thunder.crack).toBe(0);
    }
    // The wind blows to the right: the storm is upwind, on the left.
    expect(far.reduce((s, h) => s + h.pan, 0) / far.length).toBeLessThan(-0.4);
  });

  it("hears a storm coming before it breaks, and a forced storm's far flashes", () => {
    // A warm world's (seed 7, about 27 °C: storms flash most in the warmth, shared lightningDrive; seed 4242's
    // world is a cold one, its storms snowstorms with hardly a flash).
    const JUNGLE = world({ biome: 'jungle' }, 7);
    const period = systemMs(JUNGLE.env);
    let found = false;
    for (let t = 0; t < 40 * period && !found; t += period / 60) {
      if (weatherAt(JUNGLE.env, 7, t).lightning === 0 && farStormAt(JUNGLE.env, 7, t) > 0.15) found = true;
    }
    expect(found).toBe(true);
    expect(farStormAt(FOREST.env, SEED, 0, 'storm')).toBeGreaterThan(0.5);
    expect(farStormAt(FOREST.env, SEED, 0, 'clear')).toBe(0);
  });

  it('is the same for every player, and windows join with no gap and no double', () => {
    const c = { ...storm, farStorm: 0.5 };
    const whole = hitsBetween(FOREST.env, FOREST.world, c, 0, 300_000);
    expect(whole.some((h) => h.id.startsWith('far:'))).toBe(true);
    expect(hitsBetween(FOREST.env, FOREST.world, c, 0, 300_000)).toEqual(whole);
    const pieces: typeof whole = [];
    for (let t = 0; t < 300_000; t += 2500) pieces.push(...hitsBetween(FOREST.env, FOREST.world, c, t, t + 2500));
    expect(pieces.map((h) => h.id)).toEqual(whole.map((h) => h.id));
  });

  it("is as loud as real thunder by its distance (the owner's baselines), squeezed into the game's range", () => {
    // 120 dB at 10 m, less 20 dB each tenfold distance, less the air's half a dB a km.
    expect(thunderSpl(0.1)).toBeCloseTo(100 - 0.05, 1);
    expect(thunderSpl(1)).toBeCloseTo(80 - 0.5, 1);
    expect(thunderSpl(3)).toBeCloseTo(70.5 - 1.5, 0);
    expect(thunderSpl(10)).toBeCloseTo(60 - 5, 1);
    // A thin air takes more on the way.
    expect(thunderSpl(10, { absorb: 10, pitch: 1 })).toBeLessThan(thunderSpl(10) - 40);
    // The game's scale: 100 dB is the full loudness, the range squeezed by half.
    expect(gameLevel(100)).toBe(1);
    expect(gameLevel(120)).toBe(1);
    expect(20 * Math.log10(gameLevel(80))).toBeCloseTo(-10, 6);
    const near = thunderOf(SEED, 1, 0.3, 343);
    const mid = thunderOf(SEED, 1, 3, 343);
    const far = thunderOf(SEED, 1, 15, 343);
    expect(near.level).toBeGreaterThan(mid.level);
    expect(mid.level).toBeGreaterThan(far.level);
    // Within its ±1.5 dB spread of the physics, and its flash's own strength kept wider (outside the game's squeeze).
    expect(Math.abs(20 * Math.log10(mid.level / (gameLevel(thunderSpl(3)) * mid.bolt.energy! ** 0.4)))).toBeLessThanOrEqual(0.75 + 1e-9);
    // Flashes at one distance differ by about 9 dB from the softest tenth to the loudest (more yet beyond them).
    const levels = Array.from({ length: 200 }, (_, id) => 20 * Math.log10(thunderOf(SEED, id, 3, 343).level)).sort((a, b) => a - b);
    expect(levels[180]! - levels[20]!).toBeGreaterThan(7);
    expect(near.crack).toBeGreaterThan(0.8);
    expect(mid.crack).toBe(0);
    expect(thunderOf(SEED, 1, 0.3, 343, 0, 'cloud').crack).toBe(0);
    // Later on a Titan: the slower air.
    expect(thunderOf(SEED, 1, 3, 194).delay).toBeGreaterThan(thunderOf(SEED, 1, 3, 343).delay * 1.7);
  });

  it('is a ground strike or, most often, a flash in the cloud: heard from its height over the gate, softer', () => {
    // From the storm's cloud base up through the cell: a third along the base itself, the rest up to 6 km above it.
    const heights = Array.from({ length: 300 }, (_, id) => thunderOf(SEED, id, 0, 343, 0, 'cloud', undefined, 0.5).bolt.cloud);
    for (const h of heights) {
      expect(h).toBeGreaterThanOrEqual(0.5);
      expect(h).toBeLessThanOrEqual(6.5);
    }
    const low = heights.filter((h) => h < 0.81).length / 300;
    expect(low).toBeGreaterThan(0.25);
    expect(low).toBeLessThan(0.42);
    // Its delay and loudness by its nearest part, overhead; a weaker current than a return stroke's.
    const above = thunderOf(SEED, 5, 0, 343, 0, 'cloud');
    expect(above.delay).toBeCloseTo((Math.hypot(0.15, above.bolt.cloud) * 1000) / 343, 6);
    // A ground strike's channel climbs to about the base.
    const strike = thunderOf(SEED, 5, 0.3, 343, 0, 'ground', undefined, 0.5);
    expect(strike.bolt.cloud).toBeGreaterThanOrEqual(0.4);
    expect(strike.bolt.cloud).toBeLessThanOrEqual(0.6);
    let louder = 0;
    for (let id = 1; id <= 40; id++) if (thunderOf(SEED, id, 0.3, 343).level > thunderOf(SEED, id, 0, 343, 0, 'cloud').level) louder++;
    expect(louder).toBeGreaterThan(36);
    // A storm's own flashes: most heard as flashes in the cloud (shared flashGrounds).
    const c = conditionsAt(FOREST.world, FOREST.env, 0, 0, { weather: 'storm' });
    const kinds = hitsBetween(FOREST.env, FOREST.world, { ...c, farStorm: 0 }, 0, 1_800_000).map((h) => (h.voice === 'thunder' ? h.thunder.bolt.kind : 'other'));
    expect(kinds.filter((k) => k === 'cloud').length).toBeGreaterThan(2 * kinds.filter((k) => k === 'ground').length);
  });

  it('gives each flash its own energy: strong on the whole, the weak ones rare, a positive strike now and then', () => {
    const flashes = Array.from({ length: 1000 }, (_, id) => thunderOf(SEED, id, 2, 343).bolt);
    const energies = flashes.map((b) => b.energy!).sort((a, b) => a - b);
    expect(energies[500]!).toBeGreaterThan(1.4);
    expect(energies[500]!).toBeLessThan(2);
    // The weak tail thinner than the strong: a tenth under 0.7, a tenth over 7.
    expect(energies[100]!).toBeGreaterThan(0.55);
    expect(energies[900]!).toBeGreaterThan(6);
    const positive = flashes.filter((b) => b.positive).length / 1000;
    expect(positive).toBeGreaterThan(0.07);
    expect(positive).toBeLessThan(0.13);
    // Each its own rip close by (some tear, others boom); a cloud flash less on the whole.
    const rips = flashes.map((b) => b.rip!).sort((a, b) => a - b);
    expect(rips[900]! / rips[100]!).toBeGreaterThan(4);
    const cloudRips = Array.from({ length: 1000 }, (_, id) => thunderOf(SEED, id, 2, 343, 0, 'cloud').bolt.rip!).sort((a, b) => a - b);
    expect(cloudRips[500]!).toBeLessThan(0.75 * rips[500]!);
    // Each its own crispness and peals: from smeared to crisp, from one roar to distinct claps.
    const micros = flashes.map((b) => b.micro!);
    expect(Math.min(...micros)).toBeLessThan(0.35);
    expect(Math.max(...micros)).toBeGreaterThan(0.95);
    const beams = flashes.map((b) => b.beam!);
    expect(Math.min(...beams)).toBeLessThan(1.05);
    expect(Math.max(...beams)).toBeGreaterThan(2.9);
    // Most blended: distinct peals the rarer.
    expect(beams.filter((b) => b > 2).length).toBeLessThan(400);
    // Never a positive one within the cloud; the same for every player.
    expect(Array.from({ length: 200 }, (_, id) => thunderOf(SEED, id, 2, 343, 0, 'cloud').bolt.positive).some(Boolean)).toBe(false);
    expect(thunderOf(SEED, 9, 2, 343)).toEqual(thunderOf(SEED, 9, 2, 343));
  });

  it("comes from the storm's cloud base: low under a downpour's cell, high in a dry storm, the planet's own sky", () => {
    // The low deck as the scene draws it (lib/skyDecks.ts: 1.2 km by the air's scale height against Earth's): this
    // seed's cold world's air is squat, its deck low.
    const tall = (env: Environment, seed: number) => Math.min(2.5, Math.max(0.5, starSystem(env, seed).planet.scaleHeight / 8.5));
    expect(FOREST.world.cloudBase).toBeCloseTo(1.2 * tall(FOREST.env, SEED), 6);
    const downpour = stormBase(FOREST.world, at({ rain: 1 }));
    const dry = stormBase(FOREST.world, at({ rain: 0 }));
    expect(downpour).toBeLessThan(0.5 * FOREST.world.cloudBase);
    expect(dry).toBeGreaterThan(1.5 * FOREST.world.cloudBase);
    // Under a downpour's cell, a flash along its base is heard from a few hundred metres up, about 2 s after.
    const low = Array.from({ length: 60 }, (_, id) => thunderOf(SEED, id, 0, 343, 0, 'cloud', undefined, downpour)).reduce((a, b) => (b.delay < a.delay ? b : a));
    expect(low.delay).toBeLessThan(2.6);
    // Each planet its own: a warm world's air is taller than this cold one's, its deck higher.
    const warm = world({ biome: 'jungle' }, 7);
    expect(warm.world.cloudBase).toBeCloseTo(1.2 * tall(warm.env, 7), 6);
    expect(warm.world.cloudBase).toBeGreaterThan(FOREST.world.cloudBase);
  });

  it("is shaped by the planet's air: duller and lower in a thin one, sharper in a dense one", () => {
    const earth = thunderAir(ATMOSPHERE_PRESETS.earth.atmosphere, 343);
    expect(earth.absorb).toBeCloseTo(1, 6);
    expect(earth.pitch).toBeCloseTo(1, 6);
    const mars = thunderAir(ATMOSPHERE_PRESETS.mars.atmosphere, 240);
    expect(mars.absorb).toBe(30);
    expect(mars.pitch).toBe(0.35);
    const venus = thunderAir(ATMOSPHERE_PRESETS.venus.atmosphere, 260);
    expect(venus.absorb).toBe(0.3);
    expect(venus.pitch).toBeGreaterThan(2);
    const titan = thunderAir(ATMOSPHERE_PRESETS.titan.atmosphere, 194);
    expect(titan.pitch).toBeLessThan(0.8);
    // The air goes with each thunder to its render.
    const th = thunderOf(SEED, 1, 2, 194, 0, 'ground', titan);
    expect(th.bolt.pitch).toBe(titan.pitch);
    expect(th.bolt.absorb).toBe(titan.absorb);
  });
});

describe('the place', () => {
  it("hears a seasonal biome in its season's look, as the scene shows it", () => {
    const env: Environment = { ...FOREST.env, variant: 'mixed', year: { hours: 100, tilt: 30, offset: 0 } };
    let winter: number | null = null;
    for (let t = 0; t < 100 * 3_600_000 && winter === null; t += 3_600_000) if (seasonNow(env, SEED, t) === 'winter') winter = t;
    expect(winter).not.toBeNull();
    const place = planetPlace({ key: 'p', now: () => winter!, env, seed: SEED });
    const { world: w } = place.at(winter!);
    expect(w.variant).toBe('winter');
    expect(w.cover.leaves).toBeLessThan(0.1);
  });

  it("takes the viewer's frozen moment and forced weather, the wind on the real clock", () => {
    const place = planetPlace({ key: 'v', now: () => 0, env: FOREST.env, seed: SEED, weather: 'rain', time: 123_456 });
    const a = place.at(10_000);
    const b = place.at(20_000);
    expect(a.conditions.weather).toEqual(b.conditions.weather);
    expect(a.conditions.weather.rain).toBeGreaterThan(0);
    expect(a.conditions.wind.speed).not.toBe(b.conditions.wind.speed);
    // Its ground is the weather's (a forced rain soaks it).
    expect(a.conditions.wet).toBeGreaterThan(0.3);
  });

  it("hears the viewer's weather set by hand as the scene shows it: its rain, its wind, its lightning, its far storms", () => {
    const own = planetPlace({ key: 'v', now: () => 0, env: FOREST.env, seed: SEED, weather: 'clear', time: 123_456 }).at(10_000);
    const tweaks = { 'weather.rain': 0.9, 'weather.wind': 1, 'weather.lightning': 0.8 };
    const set = planetPlace({ key: 'v', now: () => 0, env: FOREST.env, seed: SEED, weather: 'clear', time: 123_456, tweaks }).at(10_000);
    expect(set.conditions.weather.rain).toBe(0.9);
    expect(set.conditions.lightning).toBe(0.8);
    expect(set.conditions.wind.speed).toBeGreaterThan(own.conditions.wind.speed);
    expect(set.conditions.farStorm).toBeGreaterThan(own.conditions.farStorm);
    // The rest as the weather made it; its ground the weather's own, as the scene's is.
    expect(set.conditions.weather.snow).toBe(own.conditions.weather.snow);
    expect(set.conditions.wet).toBe(own.conditions.wet);
    // None set: as before.
    expect(planetPlace({ key: 'v', now: () => 0, env: FOREST.env, seed: SEED, weather: 'clear', time: 123_456, tweaks: {} }).at(10_000).conditions).toEqual(own.conditions);
    // A storm's lightning set to none: no far thunder from it either.
    expect(farStormAt(FOREST.env, SEED, 0, 'storm', { 'weather.lightning': 0, 'layers.convective': 0 })).toBe(0);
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
    for (const kind of ['patter', 'ash'] as const) {
      const s = drops(kind, 8000, 2, 50, random());
      expect(s.length).toBe(16000);
      expect(Math.max(...s.map(Math.abs))).toBeCloseTo(0.9, 5);
      // Sparse: far quieter on the whole than at its peaks.
      expect(rms(s)).toBeLessThan(0.3);
    }
  });

  it('makes hail as a dense patter, harder than rain, by what it lands on', () => {
    // At the game's own rate for hail (voices.ts HAIL_RATE); safe at any (see the last lines).
    const rate = 24000;
    const textures = (['hard', 'soft', 'leaves'] as const).map((surface) => [surface, hailstones(surface, rate, 1, 150, random())] as const);
    for (const [surface, [l, r]] of textures) {
      expect(l.length, surface).toBe(24000);
      expect(r.length, surface).toBe(24000);
      // Its loudness set by its RMS (a few % less once its rarest peaks are rounded off).
      const both = new Float32Array([...l, ...r]);
      expect(rms(both), surface).toBeGreaterThan(0.07);
      expect(rms(both), surface).toBeLessThanOrEqual(0.0801);
      expect(Math.max(...both.map(Math.abs)), surface).toBeLessThan(0.08 * 10 ** (24 / 20));
      // Dense, as rain is: no tenth of a second without stones.
      for (let s = 0; s + 2400 <= l.length; s += 2400) expect(rms(l.subarray(s, s + 2400)), surface).toBeGreaterThan(0.01);
      // Each stone its own place: the two sides apart.
      let lr = 0;
      for (let i = 0; i < l.length; i++) lr += l[i]! * r[i]!;
      expect(lr / (rms(l) * rms(r) * l.length), surface).toBeLessThan(0.9);
    }
    // Soil's thuds duller than rock's taps: less of their change from one sample to the next.
    const roughness = (s: Float32Array) => rms(s.map((v, i) => v - (s[i - 1] ?? 0))) / rms(s);
    const of = (surface: string) => textures.find(([name]) => name === surface)![1][0];
    expect(roughness(of('soft'))).toBeLessThan(roughness(of('hard')));
    // At a low rate too (its pitches held under the Nyquist frequency): its loudness still its RMS.
    const low = hailstones('hard', 8000, 1, 150, random());
    expect(rms(new Float32Array([...low[0], ...low[1]]))).toBeGreaterThan(0.07);
    // The same for every player.
    expect(hailstones('hard', rate, 1, 100, (() => { let x = 3; return () => (x = (x * 16807) % 2147483647) / 2147483647; })())).toEqual(hailstones('hard', rate, 1, 100, (() => { let x = 3; return () => (x = (x * 16807) % 2147483647) / 2147483647; })()));
  });

  it("makes the land's echo of a thunder late and swelling: nothing in its first 0.15 s, then growing", () => {
    const [l] = impulseResponse(8000, 3, 0.2, random(), 0.15, 0.35);
    expect(rms(l.subarray(0, 1200))).toBe(0);
    expect(rms(l.subarray(1200, 1600))).toBeLessThan(rms(l.subarray(3600, 4400)));
  });

  it("makes the land's echo of a thunder die octave by octave, the highs first", () => {
    // The decays (s to fall 60 dB): about 3 s in the deep lows, 1.3 at 1 kHz, half a second at 4 kHz.
    expect(echoDecayAt(63, 3.2, 700)).toBeGreaterThan(2.9);
    expect(echoDecayAt(1000, 3.2, 700)).toBeCloseTo(1.3, 1);
    expect(echoDecayAt(4000, 3.2, 700)).toBeLessThan(0.6);
    const rate = 16000;
    const [l, r] = outdoorImpulse(rate, 3.2, 700, random(), 0.15, 0.35);
    expect(l.length).toBe(Math.round(rate * 0.15) + Math.round(rate * 3.2));
    expect(r).not.toEqual(l);
    // A band's level in a window (dB): four two-pole bandpasses in a row.
    const band = (x: Float32Array, f: number, from: number, to: number) => {
      const w = (2 * Math.PI * f) / rate;
      const alpha = Math.sin(w) / 2.8;
      const [b0, a1, a2] = [alpha / (1 + alpha), (-2 * Math.cos(w)) / (1 + alpha), (1 - alpha) / (1 + alpha)];
      const stages = Array.from({ length: 4 }, () => [0, 0, 0, 0]);
      let e = 0;
      for (let i = 0; i < Math.round(to * rate); i++) {
        let v = x[i]!;
        for (const st of stages) {
          const y = b0 * v - b0 * st[1]! - a1 * st[2]! - a2 * st[3]!;
          st[1] = st[0]!;
          st[0] = v;
          st[3] = st[2]!;
          st[2] = y;
          v = y;
        }
        if (i >= from * rate) e += v * v;
      }
      return 10 * Math.log10(e + 1e-30);
    };
    // Against the lows, the 2 kHz octave far weaker late than early: its highs gone, its lows rolling on.
    const early = band(l, 2000, 0.5, 0.7) - band(l, 125, 0.5, 0.7);
    const late = band(l, 2000, 2.2, 2.4) - band(l, 125, 2.2, 2.4);
    expect(late).toBeLessThan(early - 12);
    // Nothing before its first echoes.
    expect(rms(l.subarray(0, Math.round(rate * 0.15)))).toBe(0);
  });

  it("makes a place's echo that dies away", () => {
    const [l, r] = impulseResponse(8000, 1.5, 0.5, random());
    // Its 12 ms before the first reflection, then its 1.5 s to die away.
    expect(l.length).toBe(96 + 12000);
    expect(r).not.toEqual(l);
    expect(rms(l.subarray(10800))).toBeLessThan(rms(l.subarray(100, 1300)) / 20);
  });
});
