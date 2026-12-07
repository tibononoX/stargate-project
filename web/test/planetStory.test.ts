// The planet in plain words (lib/planetStory.ts): the planet info panel's description, before its figures.
import { BIOMES, VARIANTS, deriveEnvironment, gasGiant, gateSurvival, needsSuit, glyphByLetter, seededPlanet, starSystem, weatherAt, windSpeed, yearOf, type Biome, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import type { Planet } from '../src/lib/api.ts';
import { peopleWords } from '../src/lib/survivalWords.ts';
import { describePlanet, lockedWords, plantWords, starWords, stormsOf, warmthWord } from '../src/lib/planetStory.ts';

const COLORS = { front: 'red', mid: 'green', sky: 'blue' };
const planet = (seed: number, env: Partial<Environment> = {}, over: Partial<Planet> = {}): Planet => ({
  id: 9,
  name: 'Somewhere',
  seed,
  colors: COLORS,
  environment: { ...seededPlanet(seed), ...env },
  environmentChosen: false,
  lore: null,
  hidden: false,
  gone: false,
  about: null,
  goneWhy: null,
  address: 'MNOPQR',
  poo: glyphByLetter('S')!.id,
  dialMode: 'dhd',
  hasIris: false,
  privateIris: false,
  alarm: false,
  ...over,
});
const chosen = (seed: number, env: Partial<Environment>) => planet(seed, { ...env, world: 'chosen' });
const text = (p: Planet) => describePlanet(p, Date.UTC(2026, 11, 5, 12)).join(' ');

describe('the planet in plain words', () => {
  it('reads cleanly for every kind of world: whole sentences, no gaps, no figures gone wrong', () => {
    for (let seed = 1; seed <= 400; seed++) {
      const words = text(planet(seed));
      expect(words, String(seed)).not.toMatch(/undefined|NaN|null|\[object|\s\s|\.\./);
      for (const paragraph of describePlanet(planet(seed), 0)) expect(paragraph, String(seed)).toMatch(/^[A-Z"].*\.$/);
    }
    for (const biome of BIOMES) {
      for (const variant of VARIANTS[biome as Biome]) {
        const words = text(chosen(7, { biome, variant }));
        expect(words, `${biome} ${variant}`).toMatch(/^(An ocean covers this world\. )?Its gate stands /);
        expect(words, `${biome} ${variant}`).not.toMatch(/undefined|NaN/);
      }
    }
  });

  it('says what the gate stands in, under the sea or underground too', () => {
    expect(text(chosen(7, { biome: 'desert', variant: 'erg' }))).toMatch(/^Its gate stands in a dry desert.*dunes/);
    const sea = text(chosen(7, { biome: 'undersea', variant: 'abyss' }));
    expect(sea).toMatch(/floor of the deep sea/);
    expect(sea).toMatch(/deep under water: only an armoured diving suit/);
    expect(sea).not.toMatch(/good to breathe/);
    expect(text(chosen(7, { biome: 'cavern', variant: 'shaft' }))).toMatch(/underground, .*shaft of daylight/);
    expect(text(chosen(7, { biome: 'icecave', variant: 'blue' }))).toMatch(/a cave of ice, glowing blue/);
  });

  it('tells whether people can breathe there, and why not', () => {
    const base = deriveEnvironment(7, COLORS);
    const airless = text(chosen(7, { biome: 'rocky', variant: 'barren', atmosphere: { ...base.atmosphere, pressure: 0 } }));
    expect(airless).toMatch(/People need a suit here: no air to breathe/);
    expect(airless).toMatch(/black even by day/);
    const earthlike = text(chosen(7, { biome: 'plains', variant: 'grass', atmosphere: { pressure: 1, gases: { n2: 0.78, o2: 0.21, ar: 0.01, co2: 0.0004, ch4: 0, h2o: 0.01, so2: 0 }, dust: 0, haze: 0, clouds: 0.3 }, star: { temperature: 5778, insolation: 1 } }));
    expect(earthlike).toMatch(/good to breathe/);
  });

  it('says how strong a world’s storms are: the more violent, the stronger its winds and the heavier its downpours; none without air', () => {
    const worlds = Array.from({ length: 400 }, (_, i) => i + 1);
    const storms = worlds.flatMap((seed) => stormsOf(seededPlanet(seed), seed) ?? []).sort((a, b) => a.power - b.power);
    const words = ['Gentle', 'Ordinary', 'Strong', 'Violent', 'Among the most violent'];
    expect(new Set(storms.map((s) => s.word)).size).toBeGreaterThanOrEqual(4);
    storms.slice(1).forEach((s, i) => {
      expect(words.indexOf(s.word)).toBeGreaterThanOrEqual(words.indexOf(storms[i]!.word));
      expect(s.wind).toBeGreaterThanOrEqual(storms[i]!.wind);
    });
    const wet = storms.filter((s) => s.rain !== null);
    expect(wet.length).toBeGreaterThan(20);
    expect(wet.length).toBeLessThan(storms.length);
    wet.slice(1).forEach((s, i) => expect(s.rain!).toBeGreaterThanOrEqual(wet[i]!.rain!));
    expect(stormsOf({ ...seededPlanet(1), atmosphere: { ...seededPlanet(1).atmosphere, pressure: 0 } }, 1)).toBeNull();
    // None where its year never has one (a crystal world's calm sky), whatever its air could do.
    for (const seed of worlds.filter((s) => seededPlanet(s).biome === 'crystal')) expect(stormsOf(seededPlanet(seed), seed), String(seed)).toBeNull();
    // Told as they come: no wind of its weather past what is said.
    for (const seed of worlds.slice(0, 24)) {
      const env = seededPlanet(seed);
      const told = stormsOf(env, seed);
      const year = yearOf(env, seed).hours * 3_600_000;
      const strongest = Math.max(...Array.from({ length: 120 }, (_, i) => weatherAt(env, seed, 1.8e12 + (i * year) / 120)).map((w) => 3.6 * windSpeed(w.wind, w.power)));
      expect(strongest, String(seed)).toBeLessThan(told ? told.wind + 6 : 70);
    }
    // In words for the worst only.
    const told = (power: (p: number) => boolean) => worlds.find((seed) => !['undersea', 'cavern', 'icecave'].includes(seededPlanet(seed).biome) && power(stormsOf(seededPlanet(seed), seed)?.power ?? -1))!;
    expect(text(planet(told((p) => p >= 2.5)))).toMatch(/Its storms are (violent|among the most violent anywhere): winds of up to \d+ km\/h/);
    expect(text(planet(told((p) => p > 0 && p < 2)))).not.toMatch(/Its storms are/);
  }, 20_000);

  it('describes a tidally locked world by where its still sun stands', () => {
    expect(lockedWords(60)).toMatch(/on its day side, under a sun that never moves/);
    expect(lockedWords(3)).toMatch(/its sun forever low/);
    expect(lockedWords(-9)).toMatch(/endless dusk/);
    expect(lockedWords(-40)).toMatch(/darkness that never ends/);
    expect(text(chosen(7, { day: { minutes: 30, offset: 0, latitude: 0, locked: 180 } }))).toMatch(/tidally locked.*darkness that never ends/);
  });

  it('gives a world seasons as its calendar does: none under a tilt of 3°, though 2.6° reads "3°"', () => {
    const tilted = (tilt: number) => text(chosen(7, { giant: 'none', year: { hours: 100, tilt, offset: 0 } }));
    expect(tilted(2.6)).toMatch(/barely tilts, so it has no real seasons/);
    expect(tilted(3.2)).toMatch(/its axis tilts 3°, giving it seasons/);
  });

  it("says a world set back past its star's Roche limit is warmed by its tides", () => {
    const seed = Array.from({ length: 20000 }, (_, i) => i + 1).find((n) => starSystem(seededPlanet(n), n).orbit.tides >= 0.5)!;
    expect(text(planet(seed))).toMatch(/warmed from within, so close that the star's pull kneads it/);
    expect(text(planet(7))).not.toMatch(/kneads/);
  });

  it('says how deadly a magnetar is, wherever there is one', () => {
    const deadly = /A magnetar is the deadliest kind of star there is/;
    // A magnetar alone, and one with a far companion.
    for (const seed of [486, 1242]) expect(text(planet(seed))).toMatch(/Its sun is a magnetar, .*A magnetar is the deadliest kind of star there is/);
    for (let seed = 1; seed <= 400; seed++) {
      const magnetar = starSystem(seededPlanet(seed), seed).stars.some((s) => s.kind === 'magnetar');
      expect(deadly.test(text(planet(seed))), String(seed)).toBe(magnetar);
    }
    // Its air good or not, people need a suit there.
    for (const seed of [175, 486, 2008]) expect(text(planet(seed))).toMatch(/People need a suit here: [^.]*the deadly radiation of its magnetar/);
  });

  it('says so on every world that needs a suit, and only there (the owner, 2026-12-07)', () => {
    for (let seed = 1; seed <= 1500; seed++) {
      const env = seededPlanet(seed);
      const needed = needsSuit(gateSurvival(env, starSystem(env, seed)));
      const words = text(planet(seed));
      expect(/People need a suit here|they need diving gear|only an armoured diving suit/.test(words), String(seed)).toBe(needed);
      expect(/without a suit/.test(words), String(seed)).toBe(!needed);
      if (/deadly (cold|hot) there/.test(words)) expect(needed, String(seed)).toBe(true);
    }
  });

  it('says what shields the gate from a deadly star, and what no suit helps against', () => {
    expect(text(planet(43))).toMatch(/without a suit\. .*Its magnetic field and its air shield it from the deadly radiation of its pulsar\./);
    expect(text(planet(134))).toMatch(/The planet itself shields the gate from its pulsar/);
    expect(text(planet(2111))).toMatch(/People need a suit here: the deadly radiation of its pulsar\./);
    expect(text(planet(271))).toMatch(/Its air stops the deadly radiation of its black hole\./);
    expect(text(planet(20))).toMatch(/People need a suit here: a heat so damp that sweat cannot cool the body\./);
    expect(text(chosen(7, { biome: 'undersea', variant: 'abyss' }))).toMatch(/only an armoured diving suit can bear its weight, \d+ times that of Earth's air/);
    expect(text(chosen(7, { biome: 'undersea', variant: 'coral' }))).toMatch(/they need diving gear/);
    expect(peopleWords([], 1)).toBe('Can live here unprotected');
    expect(peopleWords(['gravity'], 3)).toBe('No suit needed, but not for long: a gravity a body cannot bear for long');
    expect(peopleWords(['pulsar', 'no_air', 'gravity'], 0.1)).toBe('Need a suit: the deadly radiation of its pulsar, no air to breathe; no suit helps against too little gravity to stay healthy');
    expect(peopleWords(['pulsar', 'no_air', 'gravity'], 0.1, { most: 1 })).toBe('Need a suit: the deadly radiation of its pulsar and 1 more');
  });

  it('names a gas giant overhead', () => {
    const seed = Array.from({ length: 300 }, (_, i) => i + 1).find((n) => gasGiant(n) !== null)!;
    expect(text(planet(seed))).toMatch(/It is itself a moon of a .*giant/);
  });

  it('puts warmth, stars and plants into words', () => {
    expect([-70, -40, -10, 0, 10, 20, 28, 40, 60].map(warmthWord)).toEqual(['deadly cold', 'bitterly cold', 'freezing', 'cold', 'cool', 'mild', 'warm', 'hot', 'deadly hot']);
    const env = deriveEnvironment(7, COLORS);
    expect(plantWords({ ...env, star: { temperature: 3000, insolation: 1 } })).toMatch(/violet/);
    expect(plantWords({ ...env, star: { temperature: 4400, insolation: 1 } })).toMatch(/red/);
    expect(plantWords({ ...env, star: { temperature: 5778, insolation: 1 } })).toBeNull();
    const star = { id: 's', spectral: 'G', temperature: 5778, mass: 1, luminosity: 1, radius: 1, age: 4.6, activity: 1, violence: 1, cycleHours: 10, cycleOffset: 0 } as const;
    expect(starWords({ ...star, kind: 'main' })).toBe('a yellow star much like ours');
    expect(starWords({ ...star, kind: 'black hole', spectral: 'BH', disc: true })).toMatch(/glowing disc/);
  });

  it("gives Earth a line of its own: its gate under Cheyenne Mountain", () => {
    expect(describePlanet(planet(0, {}, { alarm: true }), 0)).toEqual(['Our own world. Its gate stands deep under Cheyenne Mountain, at Stargate Command.']);
  });
});
