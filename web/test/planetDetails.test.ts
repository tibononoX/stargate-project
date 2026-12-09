import { ATMOSPHERE_PRESETS, GIANT_LABELS, GIANT_ORBIT_LABELS, deriveEnvironment, gasGiant, glyphByLetter, starName, starSystem, type Environment, type Star } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import type { Planet } from '../src/lib/api.ts';
import { age, amount, composition, duration, latitude, orbitTime, ovalWords, percent, planetDetails, pressure, starClass, starTemperature, times } from '../src/lib/planetDetails.ts';

const COLORS = { front: 'red', mid: 'green', sky: 'blue' };
const planet = (over: Partial<Planet> = {}, env: Partial<Environment> = {}): Planet => ({
  id: 9,
  name: 'Chulak',
  seed: 9,
  colors: COLORS,
  environment: { ...deriveEnvironment(9, COLORS), ...env },
  environmentChosen: true,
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
const row = (p: Planet, label: string) => planetDetails(p, 0).flatMap((s) => s.rows).find((r) => r.label === label)?.value;

describe('planet details: numbers in words', () => {
  it('writes shares, pressures, durations and latitudes as people read them', () => {
    expect([percent(0.78), percent(0.0093), percent(0.0004), percent(0.0000018)]).toEqual(['78 %', '0.93 %', '0.04 %', '< 0.01 %']);
    expect([pressure(0), pressure(1), pressure(0.006), pressure(92), pressure(1.5)]).toEqual(['None (vacuum)', '1 bar', '0.006 bar', '92 bar', '1.5 bar']);
    expect([duration(45), duration(120), duration(90), duration(1440)]).toEqual(['45 min', '2 h', '1 h 30 min', '24 h']);
    expect([latitude(0), latitude(23.4), latitude(-45)]).toEqual(['0° (equator)', '23° N', '45° S']);
    expect([amount(0), amount(0.1), amount(0.3), amount(0.6), amount(0.9)].map((a) => a.split(' ')[0])).toEqual(['None', 'Little', 'Some', 'Much', 'Thick']);
  });

  it("names the star's own class and temperature, whatever it is", () => {
    const star = (kind: Star['kind'], spectral: Star['spectral'], temperature = 0, disc?: boolean) => ({ kind, spectral, temperature, disc });
    expect(starClass(star('main', 'G'))).toBe('G: yellow star, like the Sun');
    expect(starClass(star('main', 'M'))).toBe('M: red dwarf');
    expect(starClass(star('main', 'O'))).toBe('O: blue star');
    // Not as a main-sequence star of their light's colour (a red giant was "M: red dwarf", a magnetar "B").
    expect(starClass(star('giant', 'M'))).toBe('M: red giant');
    expect(starClass(star('brown dwarf', 'Y'))).toBe('Y: brown dwarf');
    expect(starClass(star('white dwarf', 'D'))).toBe('D: white dwarf');
    expect(starClass(star('magnetar', 'NS'))).toMatch(/^None/);
    expect(starClass(star('black hole', 'BH'))).toMatch(/^None/);
    // Its own temperature, not held to what the scene draws (2,000 to 15,000 K).
    expect(starTemperature(star('main', 'G', 5772))).toBe('5,772 K');
    expect(starTemperature(star('pulsar', 'NS', 850000))).toBe('850,000 K');
    expect(starTemperature(star('brown dwarf', 'Y', 420))).toBe('420 K');
    expect(starTemperature(star('black hole', 'BH', 12800, true))).toBe('12,800 K (its disc)');
    expect(starTemperature(star('black hole', 'BH', 0, false))).toMatch(/^None/);
  });

  it('writes light, ages and orbits as people read them (no "2e-7", "0.0 billion" or "1 days")', () => {
    expect([times(570000), times(1.1), times(0.0063), times(2e-7)]).toEqual(['570,000', '1.1', '0.0063', '0.0000002']);
    expect([age(4.6), age(0.9), age(0.027), age(0.01), age(0.00002)]).toEqual(['4.6 billion', '900 million', '27 million', '10 million', '20,000']);
    expect([orbitTime(365.25), orbitTime(1.6), orbitTime(1), orbitTime(0.33)]).toEqual(['365 days', '2 days', '24 h', '7 h 55 min']);
    // The auroral oval's band, or one latitude where its star's wind presses it flat (it read "8° to 8°").
    expect(ovalWords({ equatorward: 64.2, poleward: 73.9 })).toBe('64° to 74° from its equator');
    expect(ovalWords({ equatorward: 8.05, poleward: 8.05 })).toBe('About 8° from its equator');
  });

  it("says how much of a world's warmth its star's tides give, set back past its Roche limit", () => {
    const tidesOf = (n: number) => starSystem(deriveEnvironment(n, COLORS), n).orbit.tides;
    const seeds = Array.from({ length: 20000 }, (_, i) => i + 1);
    const kneaded = seeds.find((n) => tidesOf(n) > 0.5)!;
    const p = planet({ seed: kneaded }, deriveEnvironment(kneaded, COLORS));
    expect(row(p, 'Heat from tides')).toMatch(/^\d+ % of its warmth/);
    // The light it really gets there, far less than its warmth (shared system.ts `starlight`).
    expect(Number(row(p, 'Light received')!.split(' ')[0])).toBeLessThan(0.5);
    const plain = seeds.find((n) => tidesOf(n) === 0)!;
    expect(row(planet({ seed: plain }, deriveEnvironment(plain, COLORS)), 'Heat from tides')).toBeUndefined();
  });

  it("describes the planet's sun as the star named above it, for every kind of star", () => {
    // Seeds round every kind (a magnetar's world, a brown dwarf's...): the class row agrees with the star's name.
    const kinds = new Set<string>();
    for (let seed = 1; seed < 4000 && kinds.size < 10; seed++) {
      const p = planet({ seed }, deriveEnvironment(seed, COLORS));
      const sun = starSystem(p.environment, seed).star;
      if (kinds.has(sun.kind)) continue;
      kinds.add(sun.kind);
      expect(row(p, 'Class'), starName(sun)).toBe(starClass(sun));
      expect(row(p, 'Temperature')).toBe(starTemperature(sun));
      expect(row(p, 'Its sun')).not.toMatch(/e-\d|0\.0 billion/);
      expect(row(p, 'Orbit')).not.toMatch(/\b[01] days/);
    }
    expect(kinds.size).toBeGreaterThan(6);
  });
});

describe('planet details: the panel', () => {
  it("lists the air's gases, most first, none in a vacuum", () => {
    const earth = { ...deriveEnvironment(1, COLORS), atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere };
    const gases = composition(earth);
    // Shares of the whole air (Earth's preset has 1 % water vapour besides): nitrogen 77 %.
    expect(gases[0]).toEqual({ label: 'Nitrogen N₂', value: '77 %' });
    expect(gases[1]!.label).toBe('Oxygen O₂');
    expect(composition({ ...earth, atmosphere: { ...earth.atmosphere, pressure: 0 } })).toEqual([]);
  });

  it('gives the description, the overview, the world, the atmosphere, the star system and the gate', () => {
    // A world set by hand keeps its biome and landscape (any other is wholly its seed's).
    const p = planet({}, { biome: 'desert', rock: 'sandstone', moons: 2, mount: 'buried', world: 'chosen' });
    expect(planetDetails(p, 0).map((s) => s.title)).toEqual(['About', 'Overview', 'The world', 'Atmosphere', 'Star system', 'Stargate']);
    expect(row(p, 'Biome')).toBe('Desert');
    expect(row(p, 'Bedrock')).toBe('Sandstone');
    expect(row(p, 'Moons')).toBe('2');
    expect(row(p, 'Stands')).toBe('In the ground');
    expect(row(p, 'Local time')).toMatch(/^\d\d:\d\d$/);
    expect(row(p, 'Weather now')).toBeTruthy();
    expect(row(p, 'Its storms')).toMatch(/^(Gentle|Ordinary|Strong|Violent|Among the most violent): winds of up to \d+ km\/h(, downpours of up to \d+ mm an hour)?$/);
    expect(row(p, 'Mean temperature')).toMatch(/^-?\d+ °C$/);
    expect(row(p, 'Warmth at the gate')).toMatch(/^-?\d+ °C \(its latitude and its axis's tilt\)$/);
    expect(row(p, 'A year')).toMatch(/\(real time\), its axis tilted \d+°$/);
    expect(row(p, 'Its look')).toBeTruthy();
    expect(row(p, 'Gravity')).toMatch(/^\d\.\d\d g$/);
    expect(row(p, 'People')).toBeTruthy();
    expect(row(p, 'Star') ?? row(p, 'Stars')).toBeTruthy();
    expect(row(p, 'Planets')).toMatch(/^\d+, the gate's world among them/);
    // Not under the sea or underground: no word of it.
    expect(row(p, 'Where the gate stands')).toBeUndefined();
  });

  it("opens with the planet in words: a canon world's description first, then what it is like, and why its gate is gone", () => {
    const plain = planetDetails(planet(), 0)[0]!;
    expect(plain.title).toBe('About');
    expect(plain.text!.length).toBeGreaterThan(0);
    expect(plain.rows).toEqual([]);
    const canon = planetDetails(planet({ lore: 'Vorash', about: 'A Tok\'ra world.', gone: true, goneWhy: 'Its star went supernova.' }), 0)[0]!;
    expect(canon.text![0]).toBe("A Tok'ra world.");
    expect(canon.text!.length).toBeGreaterThan(1);
    expect(canon.rows).toEqual([{ label: 'Its gate', value: 'Gone. Its star went supernova.' }]);
  });

  it("says nothing of storms without air, and 'None' where its year never has one", () => {
    const air = ATMOSPHERE_PRESETS.earth.atmosphere;
    expect(row(planet({}, { biome: 'crystal', world: 'chosen', atmosphere: air }), 'Its storms')).toBe('None');
    expect(row(planet({}, { biome: 'rocky', world: 'chosen', atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere }), 'Its storms')).toBeUndefined();
  });

  it('says where a gate under the sea or underground stands, and a locked day', () => {
    expect(row(planet({}, { biome: 'undersea', variant: 'kelp', world: 'chosen' }), 'Where the gate stands')).toMatch(/sea floor/);
    expect(row(planet({}, { biome: 'cavern', variant: 'crystals', world: 'chosen' }), 'Where the gate stands')).toMatch(/underground/);
    const locked = planet({}, { world: 'chosen', day: { minutes: 30, offset: 0, latitude: 0, locked: 0 } });
    expect(row(locked, 'Length of a day')).toMatch(/^None: tidally locked, on its day side/);
    expect(row(locked, 'Warmth at the gate')).toMatch(/its place towards the sun/);
  });

  it('names the gas giant a planet orbits, and says nothing of one when there is none', () => {
    const seed = Array.from({ length: 200 }, (_, i) => i + 1).find((n) => gasGiant(n) !== null)!;
    const withGiant = planet({ seed });
    const g = gasGiant(seed)!;
    expect(row(withGiant, 'Orbits')).toBe(`${GIANT_LABELS[g.kind]}, ${GIANT_ORBIT_LABELS[g.orbit]}`);
    // Its air: its clouds, its haze, its methane, its warmth and how high it reaches (shared giant.ts giantAtmosphere).
    expect(row(withGiant, "The giant's air")).toMatch(/^(Ammonia|Water|No) clouds under (a clear sky|a (thin|thick) (pale|tan|brown) haze)(, a haze layer floating higher up)?; [\d.]+ % methane; -?\d+ °C at the cloud tops, a scale height of \d+ km$/);
    const lone = Array.from({ length: 200 }, (_, i) => i + 1).find((n) => gasGiant(n) === null)!;
    expect(row(planet({ seed: lone }), 'Orbits')).toBeUndefined();
    expect(row(planet({ seed: lone }), "The giant's air")).toBeUndefined();
  });

  it("leaves out the sky's weather and hour on Earth's underground gate", () => {
    const earth = planet({ alarm: true, dialMode: 'earth', hasIris: true });
    expect(row(earth, 'Weather now')).toBeUndefined();
    expect(row(earth, 'Local time')).toBeUndefined();
    expect(row(earth, 'Iris')).toBe('Yes');
    expect(row(earth, 'Dialling')).toMatch(/computer/);
    // Earth's world and system are the real ones (shared solar.ts), not its seed's.
    expect(row(earth, 'Where the gate stands')).toMatch(/Cheyenne Mountain/);
    expect(row(earth, 'Star')).toBe('The Sun, a G yellow star');
    expect(row(earth, 'Planets')).toBe('Eight, and the dwarf Pluto');
    expect(row(earth, 'Gravity')).toBe('1.00 g');
    // Its day and its year at the game's pace (the owner's request, 2026-12-06), as any other planet's.
    expect(row(earth, 'Length of a day')).toBe('24 min (real time)');
    expect(row(earth, 'A year')).toBe('6.1 days (real time), its axis tilted 23°');
    expect(row(earth, 'People')).toBe('Can live here unprotected');
    expect(row(earth, 'Biome')).toBeUndefined();
  });
});

describe("the gas giant's motion in the details panel", () => {
  it('says whether it hangs still or rises and sets, and how often it comes back (real time)', async () => {
    const { giantMotion } = await import('../src/lib/planetDetails.ts');
    const { gasGiant } = await import('@stargate/shared');
    const seeds = Array.from({ length: 3000 }, (_, i) => i + 1);
    const locked = gasGiant(seeds.find((s) => gasGiant(s)?.motion.kind === 'locked')!)!;
    const free = gasGiant(seeds.find((s) => gasGiant(s)?.motion.kind === 'free')!)!;
    expect(giantMotion(locked, 30)).toMatch(/Hangs in the sky/);
    expect(giantMotion(free, 30)).toMatch(/^Rises and sets, back every \d+ min \(real time\)$/);
  });
});
