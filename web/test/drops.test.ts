// Rain, snow and hail drop by drop (lib/drops.ts): how many, how big, how fast, by how much falls.
import { rainRate } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { drivenSnow, dropDensity, dropSize, dropSpeed, dropsOf, pourDensity, rainVeil } from '../src/lib/drops.ts';
import { weatherLayers, weatherLook } from '../src/lib/weather.ts';
import type { SkyLook } from '../src/lib/atmosphere.ts';

const none = { rain: 0, snow: 0, hail: 0, lightning: 0, power: 1, wind: 0.2, liquid: 'water' as const };
const scene = { light: { r: 255, g: 255, b: 255 }, gravity: 1, density: 1, wind: 3, ground: 545, horizon: 480 };
const of = (w: Partial<typeof none>, s: Partial<typeof scene> = {}) => dropsOf({ ...none, ...w }, { ...scene, ...s });
const filled = (w: Partial<typeof none>) => [...of(w).far, ...of(w).near].flatMap((d) => d.layers).reduce((sum, l) => sum + l.density / (l.column * l.period), 0);

describe('what falls, drop by drop', () => {
  it('has fewer drops in a lighter rain, not just fainter ones, and many more in a downpour', () => {
    expect(of({}).near).toEqual([]);
    const [drizzle, rain, storm, violent] = [filled({ rain: 0.2 }), filled({ rain: 0.7 }), filled({ rain: 1, lightning: 1 }), filled({ rain: 1, lightning: 1, power: 5 })];
    expect(rain).toBeGreaterThan(1.8 * drizzle);
    expect(storm).toBeGreaterThan(1.8 * rain);
    expect(violent).toBeGreaterThan(1.3 * storm);
    expect(dropDensity(0)).toBe(0);
    expect(dropDensity(1000)).toBe(1);
    expect(pourDensity(20)).toBe(0);
    // Each still plainly there: a drizzle's hardly dimmer than a downpour's.
    expect(of({ rain: 0.2 }).near[0]!.layers[0]!.opacity).toBeGreaterThan(0.6 * of({ rain: 1, lightning: 1 }).near[0]!.layers[0]!.opacity);
  });

  it('has bigger, faster drops the harder it rains, faster still under a strong gravity or in thin air', () => {
    expect(dropSize(50)).toBeGreaterThan(1.8 * dropSize(0.5));
    expect(dropSpeed(dropSize(1))).toBeGreaterThan(3);
    expect(dropSpeed(dropSize(100))).toBeLessThan(9);
    expect(dropSpeed(2, 2)).toBeGreaterThan(dropSpeed(2));
    expect(dropSpeed(2, 1, 3)).toBeLessThan(dropSpeed(2));
  });

  it('slants the way the wind blows, a gale driving snow nearly level, in streaks', () => {
    // (Clockwise: what falls drifts left, so a wind to the right turns it back.)
    expect(of({ rain: 0.8 }, { wind: 10 }).near[0]!.angle).toBeLessThan(-20);
    expect(of({ rain: 0.8 }, { wind: -10 }).near[0]!.angle).toBeGreaterThan(20);
    const calm = of({ snow: 0.8 }, { wind: 1 }).near[0]!;
    const gale = of({ snow: 0.8 }, { wind: 30 }).near[0]!;
    expect(calm.layers.every((l) => l.length === 0)).toBe(true);
    expect(gale.layers.every((l) => l.length > 10)).toBe(true);
    expect(gale.angle).toBeLessThan(-60);
    // With it, the snow the gale lifts, low over the ground.
    expect(of({ snow: 0.8 }, { wind: 30 }).ground[0]!.spray).toBe(1);
    expect(of({ snow: 0.8 }, { wind: 1 }).ground).toEqual([]);
  });

  it('shows the gusts crossing it in a wind, not in a light air; a front crosses the near drops sooner', () => {
    expect(of({ rain: 0.8 }, { wind: 1 }).near[0]!.gusty).toBe(0);
    for (const w of [{ rain: 0.8 }, { snow: 0.8 }, { hail: 0.8 }]) {
      const gale = of(w, { wind: -15 });
      expect([gale.far[0]!.gusty, gale.far[0]!.near, gale.near[0]!.near]).toEqual([1, false, true]);
    }
  });

  it('splashes on the ground, its spray only in a downpour; hailstones among the drops', () => {
    expect(of({ rain: 0.6 }).ground[0]!.splash).toBeGreaterThan(0);
    expect(of({ rain: 0.6 }).ground[0]!.spray).toBe(0);
    expect(of({ rain: 1, lightning: 1, power: 4 }).ground[0]!.spray).toBeGreaterThan(0.8);
    expect(of({ rain: 1, lightning: 1, hail: 0.5 }).near.map((d) => d.what)).toEqual(['rain', 'hail']);
    // At most four layers a pass, each its own spacing (the card tells them apart by it).
    for (const d of [...of({ rain: 1, lightning: 1, power: 5, snow: 0.5 }, { wind: 14 }).far, ...of({ snow: 1 }, { wind: 14 }).near]) {
      expect(d.layers.length).toBeLessThanOrEqual(4);
      expect(new Set(d.layers.map((l) => l.period)).size).toBe(d.layers.length);
      for (const l of d.layers) expect(l.length).toBeLessThan(l.period);
    }
  });

  it('hides the far land in a rain, the near land too in the worst, all of it in a blizzard’s driven snow', () => {
    const veil = (w: Partial<typeof none>, from: number, to: number) => rainVeil({ ...none, ...w }, from, to);
    expect(veil({}, 0, 20)).toBe(0);
    expect(veil({ rain: 0.5 }, 0, 1)).toBeLessThan(0.15);
    expect(veil({ rain: 0.5 }, 0, 20)).toBeGreaterThan(0.3);
    expect(veil({ rain: 1, lightning: 1, power: 5 }, 0, 1)).toBeGreaterThan(0.9);
    expect(veil({ snow: 0.5 }, 0, 5)).toBeGreaterThan(veil({ rain: 0.5 }, 0, 5));
    expect(drivenSnow({ snow: 1, wind: 0.3, power: 1 })).toBe(0);
    expect(drivenSnow({ snow: 1, wind: 1, power: 5 })).toBe(1);
  });
});

describe('a violent storm’s sky', () => {
  const look = { light: { r: 200, g: 200, b: 200 }, horizon: { r: 180, g: 180, b: 180 }, cloud: { r: 190, g: 190, b: 190 }, overcast: { color: 'rgb(0, 0, 0)', opacity: 0.5 } } as unknown as SkyLook;
  const weather = (power: number) => ({ ...none, kind: 'storm', cover: 1, rain: 1, lightning: 1, dark: 0.9, wind: 1, power, fog: 0.1, dust: 0, ash: 0 }) as never;
  it('is far darker than an ordinary one’s', () => {
    expect(rainRate(weather(5))).toBeGreaterThan(200);
    expect(weatherLook(look, weather(5)).light.r).toBeLessThan(0.75 * weatherLook(look, weather(1)).light.r);
  });
  it('fills the air with the snow or the dust its gales drive', () => {
    const blown = (w: object) => weatherLayers({ ...(weather(1) as object), rain: 0, lightning: 0, dark: 0, ...w } as never, look, { r: 150, g: 120, b: 90 }).fog.blown;
    expect(blown({ snow: 1, power: 4 })).toBeGreaterThan(0.7);
    expect(blown({ dust: 1, power: 4 })).toBeGreaterThan(0.5);
    expect(blown({ snow: 1, wind: 0.2 })).toBe(0);
  });
});
