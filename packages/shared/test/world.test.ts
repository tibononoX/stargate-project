// A world set by hand (the full planet editor, for admins): kept as it is, its gas giant and local time chosen
// while the sky, the weather and the water go on by their own rules.
import { describe, expect, it } from 'vitest';
import {
  ATMOSPHERE_PRESETS,
  GIANT_KINDS,
  GIANT_KIND_NAMES,
  RING_MATERIALS,
  RING_MATERIAL_NAMES,
  giantColor,
  orbitOfSize,
  toHsl,
  climate,
  deriveEnvironment,
  environmentSchema,
  gasGiant,
  offsetForHour,
  planetEnvironment,
  planetGiant,
  resolveEnvironment,
  seededEnvironment,
  seededWorld,
  skyClock,
  surfaceTemperature,
  type Environment,
} from '../src/index.js';

const SAND = { front: 'tan', mid: 'beige', sky: 'skyblue' };
const base = deriveEnvironment(12487, SAND);
const handMade: Environment = { ...base, world: 'chosen', moons: 3, atmosphere: ATMOSPHERE_PRESETS.venus.atmosphere, star: { temperature: 9000, insolation: 2 }, day: { minutes: 90, offset: 0.25, latitude: -40 } };

describe('a world set by hand', () => {
  it('is kept as it is, wherever a planet is read; dropping the mark rolls it from the seed again', () => {
    expect(resolveEnvironment(handMade, 12487)).toBe(handMade);
    expect(planetEnvironment({ seed: 12487, colors: SAND, environment: handMade })).toBe(handMade);
    const rolled = seededEnvironment({ ...handMade, giant: { kind: 'ice' } }, 12487);
    expect(rolled.world).toBeUndefined();
    expect(rolled.giant).toBeUndefined();
    expect(rolled).toMatchObject({ biome: handMade.biome, ...seededWorld(12487, handMade.biome) });
  });

  it('chooses its gas giant, part by part, or none; what is not chosen comes from the seed, its path in the sky too', () => {
    const giant = (choice: NonNullable<Environment['giant']>) => planetGiant(12487, { ...handMade, giant: choice });
    // Chosen at all: there, even on a seed that rolls none. Nothing else given: all of it rolled.
    const plain = giant({})!;
    expect(plain.motion).toBeDefined();
    for (const kind of GIANT_KINDS) expect(giant({ kind })!.kind).toBe(kind);
    // Its size sets its orbit, and so how it moves: a huge one is close, held facing the planet.
    for (const size of [60, 200, 500]) expect(giant({ size })).toMatchObject({ size, orbit: orbitOfSize(size) });
    expect(giant({ size: 500 })!.motion.kind).toBe('locked');
    // Its colour: the bands in its hue, still light and dark.
    const blue = giant({ kind: 'jovian', color: '#3060d0' })!;
    for (const band of blue.bands) expect(Math.abs(toHsl({ r: parseInt(band.color.slice(1, 3), 16), g: parseInt(band.color.slice(3, 5), 16), b: parseInt(band.color.slice(5, 7), 16) }).h - 220)).toBeLessThan(6);
    expect(new Set(blue.bands.map((b) => b.color)).size).toBeGreaterThan(2);
    expect(giantColor(blue).b).toBeGreaterThan(giantColor(blue).r);
    // Tilt, storm, rings.
    expect(giant({ tilt: -33 })!.tilt).toBe(-33);
    expect(giant({ kind: 'jovian', storm: false })!.spot).toBeNull();
    const storm = giant({ kind: 'ice', storm: true })!;
    expect(storm.spot).not.toBeNull();
    expect(storm.spotColor ?? 'a colour of its kind').toBeTruthy();
    expect(giant({ kind: 'saturnian', rings: 'none' })!.rings).toBeNull();
    const rings = giant({ kind: 'jovian', rings: { material: 'metallic', width: 1.2, open: 0.4 } })!.rings!;
    expect(rings).toMatchObject({ material: 'metallic', open: 0.4 });
    expect(rings.outer - rings.inner).toBeCloseTo(1.2, 2);
    // One part changed leaves the others as they were; and it is the same for every player.
    const a = giant({ kind: 'saturnian' })!;
    const b = giant({ kind: 'saturnian', color: '#c04020' })!;
    expect({ ...b, bands: a.bands }).toEqual(a);
    expect(giant({ kind: 'saturnian' })).toEqual(a);
    expect(giant('none')).toBeNull();
    // Unchosen, or a world rolled by the seed: the seed's, unchanged.
    expect(planetGiant(12487, handMade)).toEqual(gasGiant(12487));
    expect(planetGiant(12487, { ...base, giant: 'none' })).toEqual(gasGiant(12487));
    expect(GIANT_KIND_NAMES).toEqual(GIANT_KINDS);
    expect(RING_MATERIAL_NAMES).toEqual(RING_MATERIALS);
    expect(environmentSchema.safeParse({ ...handMade, giant: { kind: 'brown dwarf' } }).success).toBe(false);
    expect(environmentSchema.safeParse({ ...handMade, giant: { color: 'blue' } }).success).toBe(false);
    expect(environmentSchema.safeParse({ ...handMade, giant: { kind: 'ice', size: 300, rings: { material: 'icy' } } }).success).toBe(true);
  });

  it("sets the planet's local time now; the day goes on turning from there", () => {
    const now = Date.UTC(2026, 11, 4, 17, 3, 21);
    for (const hour of [0, 6.5, 12, 23.9]) {
      const day = { ...handMade.day, offset: offsetForHour(90, hour, now) };
      // Hours on a circle: 23.9999 is midnight too.
      const off = (a: number, b: number) => Math.abs(((a - b + 36) % 24) - 12);
      expect(off(skyClock({ ...handMade, day }, 12487, now).hour, hour)).toBeLessThan(0.001);
      expect(off(skyClock({ ...handMade, day }, 12487, now + 45 * 60_000).hour, hour + 12)).toBeLessThan(0.001);
    }
  });

  it("keeps its water to its physics: no weather without air, snow when it freezes, the biome's rain when it can", () => {
    const airless = climate({ ...handMade, biome: 'forest', atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere });
    expect(airless).toEqual({ clear: 1 });
    const air = { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0.6 };
    const cold: Environment = { ...handMade, biome: 'forest', atmosphere: air, star: { temperature: 5800, insolation: 0.3 } };
    const warm: Environment = { ...cold, star: { temperature: 5800, insolation: 1.6 } };
    expect(surfaceTemperature(cold)).toBeLessThan(-1);
    expect(surfaceTemperature(warm)).toBeGreaterThan(5);
    expect(climate(cold).rain ?? 0).toBe(0);
    expect(climate(cold).snow ?? 0).toBeGreaterThan(0);
    expect(climate(warm).rain ?? 0).toBeGreaterThan(0);
    expect(climate(warm).snow ?? 0).toBe(0);
  });
});
