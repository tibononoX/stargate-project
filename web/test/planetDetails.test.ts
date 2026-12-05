import { ATMOSPHERE_PRESETS, GIANT_LABELS, GIANT_ORBIT_LABELS, deriveEnvironment, gasGiant, glyphByLetter, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import type { Planet } from '../src/lib/api.ts';
import { amount, composition, duration, latitude, percent, planetDetails, pressure, starClass } from '../src/lib/planetDetails.ts';

const COLORS = { front: 'red', mid: 'green', sky: 'blue' };
const planet = (over: Partial<Planet> = {}, env: Partial<Environment> = {}): Planet => ({
  id: 9,
  name: 'Chulak',
  seed: 9,
  colors: COLORS,
  environment: { ...deriveEnvironment(9, COLORS), ...env },
  environmentChosen: true,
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
const row = (p: Planet, label: string) => planetDetails(p, 0).flatMap((s) => s.rows).find((r) => r.label === label)?.value;

describe('planet details: numbers in words', () => {
  it('writes shares, pressures, durations and latitudes as people read them', () => {
    expect([percent(0.78), percent(0.0093), percent(0.0004), percent(0.0000018)]).toEqual(['78 %', '0.93 %', '0.04 %', '< 0.01 %']);
    expect([pressure(0), pressure(1), pressure(0.006), pressure(92), pressure(1.5)]).toEqual(['None (vacuum)', '1 bar', '0.006 bar', '92 bar', '1.5 bar']);
    expect([duration(45), duration(120), duration(90), duration(1440)]).toEqual(['45 min', '2 h', '1 h 30 min', '24 h']);
    expect([latitude(0), latitude(23.4), latitude(-45)]).toEqual(['0° (equator)', '23° N', '45° S']);
    expect([amount(0), amount(0.1), amount(0.3), amount(0.6), amount(0.9)].map((a) => a.split(' ')[0])).toEqual(['None', 'Little', 'Some', 'Much', 'Thick']);
  });

  it('names the star by its temperature', () => {
    expect(starClass(5800)).toMatch(/^G/);
    expect(starClass(3000)).toMatch(/^M: red dwarf/);
    expect(starClass(12000)).toMatch(/^B/);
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
    expect(row(p, 'Mean temperature')).toMatch(/^-?\d+ °C$/);
    expect(row(p, 'Warmth at the gate')).toMatch(/^-?\d+ °C \(its latitude\)$/);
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
    const lone = Array.from({ length: 200 }, (_, i) => i + 1).find((n) => gasGiant(n) === null)!;
    expect(row(planet({ seed: lone }), 'Orbits')).toBeUndefined();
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
