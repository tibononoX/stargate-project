// The planet in plain words (lib/planetStory.ts): the planet info panel's description, before its figures.
import { BIOMES, VARIANTS, deriveEnvironment, gasGiant, glyphByLetter, seededPlanet, starSystem, type Biome, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import type { Planet } from '../src/lib/api.ts';
import { describePlanet, lockedWords, plantWords, starWords, warmthWord } from '../src/lib/planetStory.ts';

const COLORS = { front: 'red', mid: 'green', sky: 'blue' };
const planet = (seed: number, env: Partial<Environment> = {}, over: Partial<Planet> = {}): Planet => ({
  id: 9,
  name: 'Somewhere',
  seed,
  colors: COLORS,
  environment: { ...seededPlanet(seed), ...env },
  environmentChosen: false,
  lore: null,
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
    expect(sea).toMatch(/under water: they need diving gear/);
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
