// Under the sea and underground (lib/realms.ts): what the gate sees there, how close a cave's rock comes, the shaft of
// daylight placed by the sun.
import { describe, expect, it } from 'vitest';
import { seededPlanet, type Body, type Environment } from '@stargate/shared';
import { beamOutline, caveCloseness, daylight, realmLook, realmOf, realmWeather, SHAFT_DIFFUSE, shaftBeam, TIGHT_ODDS, waterRays, WATERS } from '../src/lib/realms.ts';
import type { SkyLook } from '../src/lib/atmosphere.ts';

const noon: SkyLook = {
  stops: [{ color: 'rgb(80, 140, 220)', at: 0 }, { color: 'rgb(190, 215, 240)', at: 100 }],
  computedOpacity: 1,
  glow: { inner: 'rgba(255,255,255,0.3)', outer: 'rgba(255,255,255,0)' },
  glow2: null,
  sun: { cast: '#fff', shows: 1, color: 'rgb(255, 250, 240)', core: 'white', corona: 'white', opacity: 1, radius: 20, bloom: 'white', reach: 1 },
  light: { r: 255, g: 255, b: 255 },
  wash: null,
  horizon: { r: 190, g: 215, b: 240 },
  aerial: 0.2,
  stars: 0,
  overcast: { color: 'grey', opacity: 0 },
  cloud: { r: 255, g: 255, b: 255 },
  night: 0,
};
const night: SkyLook = { ...noon, light: { r: 8, g: 10, b: 18 }, night: 1, stars: 1 };
const world = (biome: Environment['biome'], variant?: string): Environment => ({ ...seededPlanet(7), biome, ...(variant ? { variant } : {}) }) as Environment;

describe('which realm the gate stands in', () => {
  it('is the sea for an ocean world, a cave for both kinds of cave, none on the surface', () => {
    expect(realmOf({ biome: 'undersea' })).toBe('undersea');
    expect(realmOf({ biome: 'cavern' })).toBe('cavern');
    expect(realmOf({ biome: 'icecave' })).toBe('cavern');
    expect(realmOf({ biome: 'forest' })).toBeNull();
  });
});

describe('the look under the sea', () => {
  it('hides the sky: no sun, no stars, no overcast', () => {
    const look = realmLook(noon, world('undersea', 'coral'), 7);
    expect(look.sun.opacity).toBe(0);
    expect(look.stars).toBe(0);
    expect(look.overcast.opacity).toBe(0);
  });

  it('filters the light that reaches the floor, red first, and less of it in the deep', () => {
    const coral = realmLook(noon, world('undersea', 'coral'), 7).light;
    const abyss = realmLook(noon, world('undersea', 'abyss'), 7).light;
    expect(coral.r).toBeLessThan(coral.b);
    expect(abyss.g + abyss.b).toBeLessThan((coral.g + coral.b) / 3);
  });

  it('fades the far floor into the water, the deep always dark enough for its glowing life', () => {
    const coral = realmLook(noon, world('undersea', 'coral'), 7);
    expect(coral.veil).toBeDefined();
    expect(realmLook(noon, world('undersea', 'abyss'), 7).night).toBe(1);
    expect(realmLook(noon, world('undersea', 'coral'), 7).night).toBe(0);
  });

  it('lets the daylight fall in rays where the water is shallow, never in the deep nor at night', () => {
    expect(waterRays(noon, world('undersea', 'coral'), 7)).toBeCloseTo(WATERS.coral.rays * daylight(noon), 6);
    expect(waterRays(noon, world('undersea', 'abyss'), 7)).toBe(0);
    expect(waterRays(night, world('undersea', 'coral'), 7)).toBeLessThan(0.05);
  });

  it('lets no weather fall and no fog lie, but the water keeps its own haze', () => {
    const layers = realmWeather({ fog: { color: { r: 1, g: 2, b: 3 }, far: 0.5, mid: 0.5, near: 0.5, blown: 0.3 }, far: [], near: [] }, realmLook(noon, world('undersea', 'kelp'), 7), world('undersea', 'kelp'));
    expect(layers.fog.far).toBe(0);
    expect(layers.fog.near).toBeGreaterThan(0);
    expect(layers.near).toHaveLength(0);
  });
});

describe('the look underground', () => {
  it('lights a cave by what it holds, day or night', () => {
    for (const variant of ['crystals', 'fungi', 'magma', 'dark']) {
      const day = realmLook(noon, world('cavern', variant), 7);
      expect(day.light, variant).toEqual(realmLook(night, world('cavern', variant), 7).light);
      expect(day.night, variant).toBe(1);
    }
  });

  it('lets a shaft of daylight in by day only, and an ice cave glow blue through its ice', () => {
    expect(daylight(realmLook(noon, world('cavern', 'shaft'), 7))).toBeGreaterThan(daylight(realmLook(night, world('cavern', 'shaft'), 7)) * 5);
    expect(daylight(realmLook(noon, world('icecave', 'moulin'), 7))).toBeGreaterThan(daylight(realmLook(night, world('icecave', 'moulin'), 7)) * 5);
    const blue = realmLook(noon, world('icecave', 'blue'), 7).light;
    expect(blue.b).toBeGreaterThan(blue.g);
    expect(blue.g).toBeGreaterThan(blue.r);
    expect(realmLook(night, world('icecave', 'blue'), 7).light.b).toBeLessThan(blue.b / 4);
  });
});

describe('how close a cave comes round its gate', () => {
  it('is a wide hall for about half the caves, a chamber for the rest, never anything but a cave', () => {
    const all = Array.from({ length: 2000 }, (_, i) => caveCloseness({ biome: 'cavern' }, i + 1));
    const tight = all.filter((c) => c > 0);
    expect(tight.length / all.length).toBeGreaterThan(TIGHT_ODDS - 0.05);
    expect(tight.length / all.length).toBeLessThan(TIGHT_ODDS + 0.05);
    expect(Math.min(...tight)).toBeGreaterThanOrEqual(0.3);
    expect(Math.max(...tight)).toBeLessThanOrEqual(1);
    expect(caveCloseness({ biome: 'icecave' }, 3)).toBe(caveCloseness({ biome: 'cavern' }, 3));
    expect(caveCloseness({ biome: 'forest' }, 3)).toBe(0);
  });
});

describe('a cave’s shaft of daylight', () => {
  const opening = { x: 800, y: 40, rx: 100, ry: 30, floor: 500, depth: 400 };
  const sun = (altitude: number, across: number, ahead = 0.5): Body => ({ altitude, across, ahead });

  it('falls straight down with the sun overhead, away from the sun when it is to one side', () => {
    const high = shaftBeam(opening, sun(89, 0, 0.01), 7)!;
    expect(Math.abs(high.foot.x - opening.x)).toBeLessThan(5);
    expect(shaftBeam(opening, sun(40, -0.5), 7)!.foot.x).toBeGreaterThan(opening.x);
    expect(shaftBeam(opening, sun(40, 0.5), 7)!.foot.x).toBeLessThan(opening.x);
  });

  it('keeps slanting more as the sun gets lower, never stopping', () => {
    const lean = (alt: number) => {
      const b = shaftBeam(opening, sun(alt, -0.5), 7)!;
      return (b.foot.x - opening.x) / (b.foot.y - opening.y);
    };
    expect(lean(40)).toBeGreaterThan(lean(60));
    expect(lean(30)).toBeGreaterThan(lean(40) * 1.1);
  });

  it('always fills the whole hole, and fades away gradually as the sun gets too low to shine down the shaft', () => {
    for (const alt of [80, 50, 30, 20]) expect(shaftBeam(opening, sun(alt, 0.5), 7)!.top.half).toBeCloseTo(opening.rx * 0.95, 6);
    let last = 1;
    for (let alt = 80; alt >= 0; alt -= 1) {
      const strength = shaftBeam(opening, sun(alt, 0.5), 7)!.strength;
      expect(strength).toBeLessThanOrEqual(last + 1e-9);
      expect(last - strength, `at ${alt}°`).toBeLessThan(0.25);
      last = strength;
    }
    expect(last).toBe(0);
  });

  it("dims to the sky's diffuse light under clouds that hide the sun, never going out", () => {
    const clear = shaftBeam(opening, sun(50, 0.2), 7)!;
    const overcast = shaftBeam(opening, sun(50, 0.2), 7, 0)!;
    expect(overcast.strength).toBeCloseTo(clear.strength * SHAFT_DIFFUSE, 9);
    expect(overcast.strength).toBeGreaterThan(0);
    // Its streaks are the sun's own: none under a full overcast.
    expect(overcast.rays.every((r) => r.strength === 0)).toBe(true);
    expect(shaftBeam(opening, sun(50, 0.2), 7, 0.5)!.strength).toBeGreaterThan(overcast.strength);
    // Where it falls stays the same.
    expect(overcast.foot).toEqual(clear.foot);
  });

  it('lands no nearer than the floor it is given; the opening glows by day, nothing at night', () => {
    for (const ahead of [-1, 0, 0.5, 1]) expect(shaftBeam(opening, sun(50, 0.2, ahead), 7)!.foot.y).toBeLessThanOrEqual(opening.floor);
    expect(shaftBeam(opening, sun(30, 0.5), 7)!.hole.glare).toBe(1);
    expect(shaftBeam(opening, sun(-3, 0.5), 7)!.strength).toBe(0);
    expect(shaftBeam(opening, sun(-10, 0.5), 7)).toBeNull();
  });

  it('is outlined from the opening round to its patch, never by a ruled line across its top', () => {
    const beam = shaftBeam(opening, sun(40, -0.5), 7)!;
    const d = beamOutline(beam);
    expect(d.startsWith('M')).toBe(true);
    expect(d.endsWith('Z')).toBe(true);
    const pts = [...d.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((m) => [Number(m[1]), Number(m[2])]);
    // The top follows the opening's round rim: several points above its middle, none in a straight row across it.
    const topPts = pts.filter(([, y]) => y! < opening.y);
    expect(topPts.length).toBeGreaterThan(4);
    expect(new Set(topPts.map(([, y]) => Math.round(y!))).size).toBeGreaterThan(3);
  });
});
