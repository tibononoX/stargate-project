// Where the gate stands on its planet (src/tuner/camera/place.ts, docs/TERRAIN_PLAN.md phase 6): the planet made first, the gate drawn among the
// places it can stand, its world read off its place; the trial's land with nothing made for the gate.
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { biomeAt } from '../src/tuner/camera/biomes.ts';
import { planet } from '../src/tuner/camera/globe.ts';
import { aside, cellOf, globeMap, globePlan, mapAt, onMap, toMap, type GlobeMap } from '../src/tuner/camera/globeMap.ts';
import { heavensAt } from '../src/tuner/camera/heavens.ts';
import { OWN_AT } from '../src/tuner/camera/relief.ts';
import { APRON, FLAT, flatAround, heightAt, climates, here, KAWOOSH, KAWOOSH_MARGIN, ownAt, planetLand, points, steepAround } from '../src/tuner/camera/land.ts';
import { FINE as FINER, gatheredThings, kindOf, LAIN, thingsIn } from '../src/tuner/camera/thingPlaces.ts';
import { acrossOf, bigOf, BLOCK, chartFit, gateClear, gathered, latticeOf, nameOf, onChart, reachOfTree, TILE, treeOf, treesIn, wayOfCell, WORDS } from '../src/tuner/camera/treePlaces.ts';
import { BY_WATER, dangersOf, drawnOf, drawPlace, FINE, finestOf, gameBiome, KIND, LIGHT, placedEnvironment, placesOf, STEEPEST } from '../src/tuner/camera/place.ts';
import { ENV, SEEDED } from '../src/tuner/camera/planet.ts';

const made = new Map<number, { map: GlobeMap; places: ReturnType<typeof placesOf> }>();
/** A world's map, small, and where its gate could stand on it, made once. */
function worldOf(seed: number) {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  if (!made.has(seed)) {
    const map = globeMap(env, seed, system.planet, system.star.age, 48);
    made.set(seed, { map, places: placesOf(map, env, system.planet.gravity, dangersOf(env, system), drawnOf(map)) });
  }
  return { env, system, ...made.get(seed)! };
}

describe("the gate's place on its planet", () => {
  it('stands where it can: dry land as it is drawn, out of its lakes, its region gentle; its biome its place’s', () => {
    for (const seed of [3000, 68, 99, 7]) {
      const { map, places } = worldOf(seed);
      const p = drawPlace(places, seed);
      expect(drawPlace(places, seed)).toEqual(p);
      const drawn = drawnOf(map);
      const at = mapAt(map.cells, map.size, aside(p.up, map.radiusKm));
      const wet = mapAt(map.wet, map.size, aside(p.up, map.radiusKm));
      const [belts, rugged] = [at[3]! * drawn.ridges, drawn.rugged(at[0]!)];
      if (!p.makeDo) {
        expect(at[0]! + drawn.mid + ownAt(OWN_AT, belts, rugged), String(seed)).toBeGreaterThan(2);
        expect(p.flat, String(seed)).toBeLessThanOrEqual(FLAT);
        expect(wet[0]!, String(seed)).toBeLessThanOrEqual(at[0]!);
        expect(p.steep, String(seed)).toBeLessThanOrEqual(STEEPEST);
        expect(p.places).toBe(places.able.length);
        expect(p.cells.filter((f) => f & 1).length).toBe(p.places);
      }
      expect(p.above).toBeCloseTo(at[0]!, 3);
      expect(p.latitude).toBeCloseTo((Math.asin(p.up[1]) * 180) / Math.PI, 6);
      expect(p.quick).toBe(biomeAt(Math.max(1, at[0]!), at[1]!, at[2]!, mapAt(map.climate, map.size, aside(p.up, map.radiusKm))));
      expect(p.facing).toBeGreaterThanOrEqual(0);
      expect(p.facing).toBeLessThan(2 * Math.PI);
    }
  }, 30_000);

  it('stands within FLAT on its finest level, valleys and all, as Play in 3D draws its ground, its own hills and rolling land gentle there', () => {
    // (Its finest level's ground under the 3D world's gate sloped 6.5° on the first level's choice, another world's 19°: the owner, 2026-12-10.)
    for (const seed of [3000, 7, 42]) {
      const env = seededPlanet(seed);
      const system = starSystem(env, seed);
      const { map, plan } = globePlan(env, seed, system.planet, system.star.age, 48);
      const places = placesOf(map, env, system.planet.gravity, dangersOf(env, system), drawnOf(map));
      const finest = finestOf(plan, map);
      const p = drawPlace(places, seed, finest);
      expect(drawPlace(places, seed, finestOf(plan, map))).toEqual(p);
      expect(p.makeDo, String(seed)).toBe(false);
      expect(p.flat, String(seed)).toBeLessThanOrEqual(FLAT);
      expect(finest.made, String(seed)).toBeLessThanOrEqual(FINE.tiles);
      // (Its own ground judged again: its finest level's slope, its own hills', its rolling land's.)
      const at = mapAt(map.cells, map.size, aside(p.up, map.radiusKm));
      const drawn = drawnOf(map);
      const fine = finest.tiltAt(p.up);
      expect(fine).not.toBeNull();
      expect(flatAround(at[3]! * drawn.ridges, drawn.rugged(at[0]!), drawn.tilt + fine!), String(seed)).toBeCloseTo(p.flat, 6);
    }
    // The rolling land under every gate within a twentieth of a degree, whatever its world's size (its noise read where it is so: `midShift`).
    for (const radius of [2.1e6, 4e6, 6.371e6, 9e6]) {
      const tilt = drawnOf({ ...worldOf(3000).map, radiusKm: radius / 1000 }).tilt;
      expect((Math.atan(tilt) * 180) / Math.PI, String(radius)).toBeLessThan(0.05);
    }
    // Its own hills, uplands and massifs at the gate: where in their pattern it stands (`OWN_AT`), gentle all three.
    expect(flatAround(0, 1)).toBeLessThan(0.5);
    expect(flatAround(0.2, 1)).toBeLessThan(FLAT);
  }, 30_000);

  it('is drawn on its own stream, likelier where people could live and by water', () => {
    const { places } = worldOf(3000);
    const draws = Array.from({ length: 1500 }, (_, k) => drawPlace(places, 10_000 + k));
    // (Each seed its own place, as a rule.)
    expect(new Set(draws.map((d) => d.up.join())).size).toBeGreaterThan(1250);
    const total = places.weights.reduce((s, w) => s + w, 0);
    const share = (f: (c: number) => boolean) => places.able.reduce((s, c, k) => s + (f(c) ? places.weights[k]! : 0), 0) / total;
    const kind = share((c) => places.spots[c]!.livable);
    const wet = share((c) => places.spots[c]!.byWater);
    // (Some three standard errors: by the cells drawn, what their middles are; a place within one may differ.)
    const drawnCell = (d: (typeof draws)[number]) => places.spots[cellOf(d.up[0], d.up[1], d.up[2], places.size)]!;
    expect(Math.abs(draws.filter((d) => drawnCell(d).livable).length / draws.length - kind)).toBeLessThan(0.05);
    expect(Math.abs(draws.filter((d) => drawnCell(d).byWater).length / draws.length - wet)).toBeLessThan(0.05);
    // Their weights: so many times as likely, by their share of the sphere.
    const anyKind = places.able.some((c) => places.spots[c]!.livable);
    places.able.forEach((c, k) => {
      const s = places.spots[c]!;
      const own = places.weights[k]! / ((anyKind && s.livable ? KIND : 1) * (s.byWater ? BY_WATER : 1));
      expect(own).toBeGreaterThan(0.18);
      expect(own).toBeLessThanOrEqual(1);
    });
  }, 30_000);

  it('stands in the light, as a rule, on a world with one face for ever to its sun, its sky’s sun where its climate has it', () => {
    const heightOf = (sunward: readonly number[], up: readonly number[]) => (Math.asin(up[0]! * sunward[0]! + up[1]! * sunward[1]! + up[2]! * sunward[2]!) * 180) / Math.PI;
    for (const seed of [15, 66]) {
      const { env, map, places } = worldOf(seed);
      expect(env.day.locked, String(seed)).toBeDefined();
      const sunward = map.sunward!;
      const total = places.weights.reduce((s, w) => s + w, 0);
      const dark = places.able.reduce((s, c, k) => s + (heightOf(sunward, places.ups[c]!) < -LIGHT.down ? places.weights[k]! : 0), 0) / total;
      const area = places.able.filter((c) => heightOf(sunward, places.ups[c]!) < -LIGHT.down).length / places.able.length;
      expect(dark, String(seed)).toBeLessThan(0.7 * area);
      const p = drawPlace(places, seed);
      const there = placedEnvironment(env, p);
      expect(there.day.locked).toBeCloseTo(p.locked!, 1);
      // (Its sky's sun, whatever the hour, taken to the map: over the place its climate is made round.)
      for (const now of [0, 1.7e12]) {
        const { sun } = heavensAt(there, seed, now, p.latitude, p.facing);
        const over = onMap(toMap(p, p.latitude), sun);
        expect(over[0] * sunward[0] + over[1] * sunward[1] + over[2] * sunward[2], `${seed} ${now}`).toBeGreaterThan(Math.cos((0.2 * Math.PI) / 180));
        expect((Math.asin(sun[1]) * 180) / Math.PI).toBeCloseTo(heightOf(sunward, p.up), 0);
      }
    }
    // A world that turns: no such thing.
    expect(worldOf(3000).map.sunward).toBeNull();
    expect(drawPlace(worldOf(3000).places, 3000).locked).toBeNull();
    expect(placedEnvironment(worldOf(3000).env, drawPlace(worldOf(3000).places, 3000)).day.locked).toBeUndefined();
  }, 30_000);

  it('gives the game its biome for the quick one, a salt flat where its salt lies dry', () => {
    expect(gameBiome('woods', false)).toBe('forest');
    expect(gameBiome('meadows', false)).toBe('plains');
    expect(gameBiome('desert', true)).toBe('saltflat');
    expect(gameBiome('bare rock', false)).toBe('rocky');
    const { env, places } = worldOf(68);
    const p = drawPlace(places, 68);
    const placed = placedEnvironment({ ...env, variant: 'erg' }, p);
    expect(placed.biome).toBe(p.biome);
    expect(placed.day.latitude).toBeCloseTo(p.latitude, 1);
    expect(placed.variant).toBeUndefined();
    expect(placed.atmosphere).toEqual(env.atmosphere);
  });

  // (Its planet made first here, in seconds on a busy machine.)
  it("makes the free camera's world its gate's place's, its gate on its own ground, nothing made for it", { timeout: 30_000 }, () => {
    const p = planet();
    expect(ENV).not.toBe(SEEDED);
    expect(ENV.biome).toBe(p.place.biome);
    expect(ENV.day.latitude).toBeCloseTo(p.place.latitude, 1);
    expect(Math.abs(heightAt(0, 0))).toBeLessThan(0.01);
    expect(p.sea).toBeLessThan(0);
    // Its own climate, its map's there.
    expect(here.rain).toBeCloseTo(p.place.rain, 2);
    // (Its summer warmer than its year at its own ground: the map's warmth there, cooled by its lapse as far as its ground stands over the map's height.)
    expect(here.summer).toBeGreaterThan(p.place.warmth - here.lapse * (-p.sea - p.place.above) - 0.5);
    // Its own ground flat (the owner's request, within 1°): within its apron, nowhere higher or lower than FLAT from the gate; between two places a
    // metre apart, no bump: the trial's own hills' smallest size, some 210 m, curves by up to half a degree more within those 20 m.
    const tan = Math.tan((FLAT * Math.PI) / 180);
    for (let r = 1; r <= APRON[0]; r += 1)
      for (let k = 0; k < 32; k++) {
        const [x, z] = [r * Math.cos((k / 32) * 2 * Math.PI), r * Math.sin((k / 32) * 2 * Math.PI)];
        expect(Math.abs(heightAt(x, z)) / r, `${x}, ${z}`).toBeLessThanOrEqual(tan);
        expect(Math.hypot(heightAt(x + 1, z) - heightAt(x, z), heightAt(x, z + 1) - heightAt(x, z)), `${x}, ${z}`).toBeLessThanOrEqual(Math.tan((2 * FLAT * Math.PI) / 180));
      }
    // In no pit nor on a mound: the ground round it as high, by and large, as the land's slope there takes it, and its apron's edge no steeper than the land further off.
    const steepest = (from: number, to: number) => {
      let most = 0;
      for (let r = from; r <= to; r += 2)
        for (let k = 0; k < 48; k++) {
          const [x, z] = [r * Math.cos((k / 48) * 2 * Math.PI), r * Math.sin((k / 48) * 2 * Math.PI)];
          most = Math.max(most, Math.hypot(heightAt(x + 2, z) - heightAt(x, z), heightAt(x, z + 2) - heightAt(x, z)) / 2);
        }
      return most;
    };
    expect(steepest(APRON[0], APRON[1])).toBeLessThanOrEqual(steepest(APRON[1], 300) + 0.02);
    for (const r of [APRON[1], 2 * APRON[1]]) {
      const ring = Array.from({ length: 32 }, (_, k) => heightAt(r * Math.cos((k / 32) * 2 * Math.PI), r * Math.sin((k / 32) * 2 * Math.PI)));
      expect(Math.abs(ring.reduce((t, h) => t + h, 0) / ring.length), String(r)).toBeLessThan(r * Math.tan((STEEPEST * Math.PI) / 180) / 2);
    }
  });
});

describe("the trial's land round its gate", () => {
  it('is steeper the more mountainous and cut it is', () => {
    expect(flatAround(0, 0)).toBeLessThan(FLAT / 2);
    expect(flatAround(0.3, 0)).toBeGreaterThan(flatAround(0, 0));
    // (Its point found gentle even in full massifs, relief.ts OWN_AT: steeper there all the same.)
    expect(flatAround(1, 0)).toBeGreaterThan(flatAround(0.3, 0));
    const plain = steepAround(0, 0);
    expect(plain).toBeLessThan(STEEPEST);
    expect(steepAround(0.5, 0)).toBeGreaterThan(plain);
    expect(steepAround(1, 0)).toBeGreaterThan(steepAround(0.5, 0));
    expect(steepAround(0, 1)).toBeGreaterThan(plain);
    expect(steepAround(0, 0, 0.1)).toBeGreaterThan(plain);
  });

  it("grows only what its gate's climate grows, and keeps clear of the gate, its DHD and its kawoosh", { timeout: 60_000 }, () => {
    const gate = onMap(planet().turn, [0, 1, 0]);
    // (Its trees grow by their own places' climate: the one given, everywhere.)
    const was = climates.at;
    climates.at = () => here;
    const trees = (climate: { summer: number; rain: number; lapse: number; edge: number }) => {
      // (Its seasons' half swing 8 °C; what its rain's season adds to its dry edge so that its edge at its ground is the one given: climate.ts edgeOf.)
      planetLand(null, -1000, { ...climate, half: 8, term: climate.edge - 0.02 * (climate.summer - 8), driest: 0.06 });
      let [count, small, cacti] = [0, 0, 0];
      // (Its trees round the gate: the four tiles of their lattice there, some 700 m a side.)
      const [face, i, j] = latticeOf(gate);
      const stands: [number, number, number][] = [];
      for (const [a, b] of [[-1, -1], [0, -1], [-1, 0], [0, 0]] as const) {
        const [ti, tj] = [Math.floor(i / TILE) + a, Math.floor(j / TILE) + b];
        const [bi, bj] = [Math.floor((ti * TILE) / BLOCK), Math.floor((tj * TILE) / BLOCK)];
        const fit = chartFit(face, bi, bj);
        const at = (place: number) => points.fromMap(wayOfCell(face, bi * BLOCK + ((place & 65535) + 0.5) / 256, bj * BLOCK + ((place >>> 16) + 0.5) / 256));
        const { words } = gathered(treesIn(face, ti, tj), (place, tree, size) => gateClear(at(place), tree, size));
        for (let k = 0; k < words.length; k += WORDS) {
          const p = onChart(fit, ...acrossOf(words[k]!));
          stands.push([p.x, p.z, reachOfTree(treeOf(words[k + 1]!)) * bigOf(words[k + 1]!)]);
          if (nameOf(treeOf(words[k + 1]!)) === 'columnCactus') cacti++;
        }
      }
      count = stands.length;
      for (const [x, z, reach] of stands) {
        expect(Math.hypot(x, z)).toBeGreaterThan(3.6 + 0.49 * reach);
        expect(Math.hypot(x + 4.1, z - 4.6)).toBeGreaterThan(1.5 + 0.49 * reach);
        expect(Math.abs(x) < KAWOOSH.wide + KAWOOSH_MARGIN + reach - 0.01 && z > 0 && z < KAWOOSH.long + KAWOOSH_MARGIN + reach - 0.01, `${x}, ${z}`).toBe(false);
      }
      // (What is small round it: the four tiles of its lattice there, some 180 m a side.)
      for (const [a, b] of [[-1, -1], [0, -1], [-1, 0], [0, 0]] as const) {
        const { words } = gatheredThings(thingsIn('small', face, Math.floor((i * FINER) / TILE) + a, Math.floor((j * FINER) / TILE) + b));
        for (let k = 0; k < words.length; k += LAIN) if (['fern', 'yellow', 'tuft'].includes(kindOf(words[k + 1]!))) small++;
      }
      return { count, small, cacti };
    };
    const wood = trees({ summer: 20, rain: 1.4, lapse: 0.0065, edge: 0.4 });
    const desert = trees({ summer: 30, rain: 0.05, lapse: 0.0065, edge: 0.6 });
    const cold = trees({ summer: 1, rain: 0.8, lapse: 0.0065, edge: 0.1 });
    // (The same rain: woods where it is cool; where its heat dries it, past Köppen's dry edge, a savanna's scattered trees at most: cover.ts.)
    const hot = trees({ summer: 32, rain: 0.5, lapse: 0.0065, edge: 0.7 });
    const cool = trees({ summer: 16, rain: 0.5, lapse: 0.0065, edge: 0.15 });
    expect(hot.count).toBeLessThan(cool.count / 2);
    expect(cool.count, "cool").toBeGreaterThan(20);
    expect(wood.count, "wood").toBeGreaterThan(20);
    // (A desert's trees its cacti alone, as many as a tenth of a wood's at most, on a world that has them: forms.ts.)
    expect(desert.count).toBe(desert.cacti);
    expect(desert.cacti).toBeLessThan(wood.count / 3);
    expect(cold.count).toBe(0);
    expect(desert.small).toBeLessThan(wood.small / 5);
    climates.at = was;
  });
});
