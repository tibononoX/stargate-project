// The 3D planet viewer's numbers set by hand (docs/PLANET_VIEWER_PLAN.md phase 2; camera/tuning.ts, planet3d/Tuning.tsx): each over its seed's draw,
// into the address and back, and into the planet as it is made, in the worker as on the page.
import { seededPlanet, starSystem, surfaceTemperature, waterLayer, yearOf } from '@stargate/shared';
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { globePlan } from '../src/tuner/camera/globeMap.ts';
import { setOnly, tunedWorld, type Tuning } from '../src/tuner/camera/tuning.ts';
import { worldMap } from '../src/tuner/camera/worldMap.ts';
import { ownOf, tuningFrom, tuningQuery } from '../src/tuner/planet3d/Tuning.tsx';
import { madeOf } from '../src/tuner/system/made.ts';
import { surfaceOf } from '../src/tuner/system/surface.ts';

const SEED = 3000;
const SIZE = 32;

describe("the 3D planet viewer's numbers by hand", () => {
  it('go into the address and back, leaving out what is not theirs', () => {
    const t: Tuning = { radius: 1.4, dayHours: 6, retrograde: true, tilt: 40, eccentricity: 0.2, pressure: 3, warmth: 25, water: 5, age: 2.5, life: 'none', regime: 'stagnant', iceAges: 'strong', longSea: 'low' };
    expect(tuningFrom(new URLSearchParams(tuningQuery(t)))).toEqual(t);
    expect(tuningFrom(new URLSearchParams('radius=abc&life=lizards&retrograde=maybe&regime=plates&tilt='))).toEqual({ regime: 'plates' });
    expect(setOnly({ radius: undefined, tilt: 3 })).toEqual({ tilt: 3 });
  });

  it("make the world from its seed, but for what is set: its body, its spin, its air, its tilt, its star's age", () => {
    const env = seededPlanet(SEED);
    const system = starSystem(env, SEED);
    const own = tunedWorld(SEED);
    expect(own.env).toEqual(env);
    expect(own.body).toEqual(system.planet);
    expect(own.age).toBe(system.star.age);
    const set = tunedWorld(SEED, { radius: 1.8, dayHours: 5, retrograde: true, life: 'none', regime: 'stagnant', tilt: 50, pressure: 4, insolation: 1.5, age: 1 });
    expect(set.body.radius).toBeCloseTo(1.8, 6);
    expect(set.body.gravity).toBeGreaterThan(system.planet.gravity);
    expect(set.body).toMatchObject({ dayHours: 5, retrograde: true, life: 'none', regime: 'stagnant', tectonics: false });
    expect(yearOf(set.env, SEED).tilt).toBe(50);
    expect(set.env.atmosphere.pressure).toBe(4);
    expect(set.env.star.insolation).toBe(1.5);
    expect(set.age).toBe(1);
  });

  it("show each number's own value until it is set, the others as they are", () => {
    const own = ownOf(SEED, {}, null);
    const world = tunedWorld(SEED);
    expect(own.radius).toBe(world.body.radius);
    expect(own.dayHours).toBe(world.body.dayHours);
    expect(own.tilt).toBe(yearOf(world.env, SEED).tilt);
    expect(own.warmth).toBeCloseTo(surfaceTemperature(world.env), 6);
    // (A number that follows from another set by hand follows it: its own water by the size set.)
    const big = tunedWorld(SEED, { radius: 2.2 });
    expect(ownOf(SEED, { radius: 2.2 }, null).water).toBe(waterLayer(big.env, SEED, big.body.regime, big.body.gravity));
    expect(ownOf(SEED, { tilt: 70 }, null).tilt).toBe(own.tilt);
  });

  it('make its map from them: more water more sea, a warmer world warmer everywhere, the ice ages and seas set', () => {
    const plan = (t: Tuning) => {
      const w = tunedWorld(SEED, t);
      return globePlan(w.env, SEED, w.body, w.age, SIZE, t);
    };
    const own = plan({});
    expect(plan({ water: 0.6 }).map.land.sea).toBeLessThan(own.map.land.sea);
    expect(plan({ water: 8 }).map.land.sea).toBeGreaterThan(own.map.land.sea);
    const mean = (cells: Float32Array) => {
      let [sum, n] = [0, 0];
      for (let c = 0; c < cells.length; c += 4) [sum, n] = [sum + cells[c + 1]!, n + 1];
      return sum / n;
    };
    expect(mean(plan({ warmth: surfaceTemperature(seededPlanet(SEED)) + 10 }).map.cells)).toBeGreaterThan(mean(own.map.cells) + 6);
    expect(plan({ iceAges: 'strong' }).map.history.iceAges).toBe('strong');
    expect(plan({ longSea: 'high' }).map.history.longSea).toBeGreaterThan(0);
    // (A world with nothing set is the game's own: the same map.)
    expect(Array.from(own.map.cells)).toEqual(Array.from(globePlan(seededPlanet(SEED), SEED, starSystem(seededPlanet(SEED), SEED).planet, starSystem(seededPlanet(SEED), SEED).star.age, SIZE).map.cells));
  }, 60_000);

  it("make the same world in the map's worker as on the page", () => {
    const t: Tuning = { tilt: 35, water: 4 };
    const a = worldMap(SEED, t);
    const b = worldMap(SEED, t);
    expect(Array.from(a.map.cells)).toEqual(Array.from(b.map.cells));
    expect(a.placed.up).toEqual(b.placed.up);
    // (The worker's code never names the worker: it would build itself into itself.)
    expect(readFileSync(new URL('../src/tuner/camera/worldMap.ts', import.meta.url), 'utf8')).not.toContain("from './mapClient");
  }, 60_000);
});

describe('its last step, from space', () => {
  it("paints its ground as the 3D world does: its warm deep sea blue, its ice as white as its snow, no pixel left out", () => {
    const made = madeOf(SEED, SIZE);
    const paint = surfaceOf(made, null);
    // (Seen from near: far off, its snow line is as soft as its pixels are big, as in the 3D world.)
    paint.look(0.0001);
    const px = new Uint8ClampedArray(4);
    let [seas, ices] = [0, 0];
    for (let c = 0; c < made.ways.length; c += 5) {
      const [h, warm] = [made.map.cells[c * 4]!, made.map.cells[c * 4 + 1]!];
      paint.colour(made.ways[c]!, px, 0);
      const [r, g, b] = [px[0]!, px[1]!, px[2]!];
      if (h < -2000 && warm > 12) {
        seas++;
        expect(b, String(c)).toBeGreaterThan(r);
      }
      if (h > 500 && warm + made.map.climate[c * 4]! < -10) {
        ices++;
        expect(Math.min(r, g, b), String(c)).toBeGreaterThan(190);
      }
    }
    expect(seas).toBeGreaterThan(10);
    expect(ices).toBeGreaterThan(0);
    // (Its key: its world's own colours.)
    expect(surfaceOf(made, null).swatches.map((s) => s.label)).toEqual(['its grass', 'its woods', 'its rock', 'its snow']);
  });
});
