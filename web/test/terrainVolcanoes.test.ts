// A world's volcanoes (src/tuner/camera/volcanoes.ts, docs/TERRAIN_RULES.md 2.8 and 2.12, docs/TERRAIN_PLAN.md phase 7c): its big ones by its
// regime, its hot spots' chains carried off by their plates; its small ones each finer level's, its arcs' a band along them, its seamounts; each
// shaped by its kind, its volume kept on any level; standing over its worn and carved land.
import { EARTH_HEAT, innerHeat, IO_TIDES, seededPlanet, starSystem, tidalHeat } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { CHANNELS, faceWay, globePlan, levelSize, smallFacts, tileOf, TILE, TILE_SIDE, wayFace, type V3 } from '../src/tuner/camera/globeMap.ts';
import {
  ARCS,
  bigVolcanoes,
  GIANTS,
  PATERAE,
  riseOf,
  smallVolcanoes,
  SPOTS,
  type BigFacts,
  type PlaceFacts,
  type SmallFacts,
  type Volcano,
} from '../src/tuner/camera/volcanoes.ts';

const RAD = Math.PI / 180;
const R = 6371;
const unit = (v: V3): V3 => {
  const l = Math.hypot(...v);
  return [v[0] / l, v[1] / l, v[2] / l];
};
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const way = (lat: number, lon: number): V3 => [Math.cos(lat * RAD) * Math.sin(lon * RAD), Math.sin(lat * RAD), Math.cos(lat * RAD) * Math.cos(lon * RAD)];
const latOf = (d: V3) => Math.asin(d[1]) / RAD;

/** An Earth whose one plate turns about the pole: everything on it moves east; a continent north of 30°; a ridge along 60° E. */
const earth = (over: Partial<BigFacts> = {}): BigFacts => ({
  seed: 7,
  radiusKm: R,
  regime: 'plates',
  heat: 1,
  shield: 9500,
  plateAt: (d) => {
    const motion = cross([0, 1, 0], d);
    const lon = Math.atan2(d[0], d[2]) / RAD;
    return { plate: 0, motion, speed: 6 * Math.hypot(...motion), continent: latOf(d) > 30, parting: Math.abs(lon - 60) * 111 * Math.cos(latOf(d) * RAD) };
  },
  ...over,
});

describe("a world's big volcanoes", () => {
  it("has as many hot spots as its size and heat make (Earth's some 45), none on an ice shell", () => {
    const chains = (f: BigFacts) => new Set(bigVolcanoes(f).map((v) => v.chain)).size;
    expect(chains(earth())).toBe(SPOTS.perArea);
    expect(chains(earth({ heat: 0.5 }))).toBe(Math.round(SPOTS.perArea / 2));
    expect(chains(earth({ heat: 9 }))).toBe(SPOTS.most);
    expect(bigVolcanoes(earth({ regime: 'ice' }))).toEqual([]);
  });

  it('carries each chain off along its plate: older and older downstream, worn and sunk, the youngest alone active', () => {
    const vs = bigVolcanoes(earth()).filter((v) => v.kind === 'shield' || v.kind === 'caldera');
    let pairs = 0;
    for (let i = 1; i < vs.length; i++) {
      const [young, old] = [vs[i - 1]!, vs[i]!];
      if (old.chain !== young.chain) continue;
      pairs++;
      expect(old.age).toBeGreaterThan(young.age);
      // (East of it: the plate moves east.)
      expect(dot(unit([old.at[0] - young.at[0], old.at[1] - young.at[1], old.at[2] - young.at[2]]), unit(cross([0, 1, 0], young.at)))).toBeGreaterThan(0.9);
      expect(old.state).not.toBe('active');
    }
    expect(pairs).toBeGreaterThan(100);
    // Worn and sunk: its old ones some third of its young ones.
    const ocean = vs.filter((v) => v.kind === 'shield');
    const first = new Map<number, Volcano>();
    for (const v of ocean) if (!first.has(v.chain)) first.set(v.chain, v);
    const oldest = ocean.filter((v) => v.age > 40);
    for (const v of oldest) expect(v.high).toBeLessThan(0.6 * first.get(v.chain)!.high);
  });

  it("makes a continent's hot spot a row of calderas (Yellowstone's), a ridge's one great island (Iceland's)", () => {
    const vs = bigVolcanoes(earth());
    for (const v of vs) {
      // (A plume under a continent's rift is a ridge's: its one great island.)
      const rift = earth().plateAt(vs.find((w) => w.chain === v.chain)!.at).parting < SPOTS.ridge;
      if (latOf(v.at) > 31 && v.chain >= 0 && !rift && !vs.some((w) => w.chain === v.chain && latOf(w.at) <= 30)) expect(v.kind).toBe('caldera');
    }
    expect(vs.some((v) => v.kind === 'caldera')).toBe(true);
    // (On the ridge: alone in its chain.)
    const island = vs.filter((v) => Math.abs(Math.atan2(v.at[0], v.at[2]) / RAD - 60) * 111 * Math.cos(latOf(v.at) * RAD) < SPOTS.ridge && v.age === 0);
    for (const v of island) expect(vs.filter((w) => w.chain === v.chain)).toHaveLength(1);
  });

  it('counts a giant’s moon’s tides in its heat: more hot spots than its rock alone would raise', () => {
    // (Seed 114: a living moon with plates, kneaded by its giant, not so hard as Io.)
    const seed = 114;
    const env = seededPlanet(seed);
    const system = starSystem(env, seed);
    const [body, age, tides] = [system.planet, system.star.age, tidalHeat(env, seed)];
    expect(body.regime).toBe('plates');
    expect(tides).toBeGreaterThan(0.3);
    expect(tides).toBeLessThan(IO_TIDES);
    const { plan } = globePlan(env, seed, body, age, 24);
    const [own, all] = [innerHeat(body.gravity, age, 0) / EARTH_HEAT, innerHeat(body.gravity, age, tides) / EARTH_HEAT];
    expect(plan.heat).toBeCloseTo(all, 9);
    expect(all).toBeGreaterThan(own + 1);
    // As many hot spots as its size and that heat make (2.8), each a volcano at least: more than its rock's own heat would raise.
    const spots = (heat: number) => Math.round(Math.min(SPOTS.most, SPOTS.perArea * body.radius ** 2 * heat));
    expect(spots(all)).toBeGreaterThan(spots(own));
    // (Each hot spot a chain of its own on a world with plates: as many chains as that heat makes, far more than its rock's own would.)
    const chains = new Set(plan.volcanoes.filter((v) => v.chain >= 0).map((v) => v.chain)).size;
    expect(chains).toBe(spots(all));
    expect(chains).toBeGreaterThan(2 * spots(own));
  });

  it('gives a still lid its giants on a bulge, a lid that floods over its great shields, a heat-pipe world its paterae', () => {
    const still = bigVolcanoes(earth({ regime: 'stagnant', radiusKm: 3390, shield: 25000 }));
    const giants = still.filter((v) => v.kind === 'giant');
    expect(giants.length).toBeGreaterThanOrEqual(1);
    expect(giants.length).toBeLessThanOrEqual(GIANTS.most);
    expect(still.filter((v) => v.kind === 'swell')).toHaveLength(1);
    for (const g of giants) {
      expect(g.high).toBeGreaterThan(0.5 * 25000);
      // (Olympus Mons: some 600 km across, its caldera some 80.)
      expect(2 * g.wide * 3390).toBeGreaterThan(400);
      expect(g.crater / g.wide).toBeCloseTo(GIANTS.crater);
    }
    expect(still.every((v) => v.chain === -1)).toBe(true);
    const venus = bigVolcanoes(earth({ regime: 'episodic' }));
    expect(venus.length).toBeGreaterThan(10);
    expect(venus.every((v) => v.kind === 'shield' && v.wide * R * 1000 > 20 * v.high)).toBe(true);
    const io = bigVolcanoes(earth({ regime: 'heatpipe', radiusKm: 1822 }));
    expect(io.length).toBe(Math.round((4 * Math.PI * 1822 ** 2) / PATERAE.area));
    expect(io.every((v) => v.kind === 'patera')).toBe(true);
    const active = io.filter((v) => v.state === 'active').length / io.length;
    expect(active).toBeGreaterThan(0.4);
    expect(active).toBeLessThan(0.6);
    // (Bigger towards the poles.)
    const mean = (vs: Volcano[]) => vs.reduce((s, v) => s + v.crater, 0) / vs.length;
    expect(mean(io.filter((v) => Math.abs(v.at[1]) > 0.7))).toBeGreaterThan(mean(io.filter((v) => Math.abs(v.at[1]) < 0.3)));
  });

  it('shapes each by its kind, its volume kept on any level, its crater only where its cells show it', () => {
    const cone: Volcano = { at: [0, 0, 1], kind: 'strato', wide: 10 / R, high: 2500, crater: 0.6 / R, deep: 150, age: 0, state: 'active', chain: -1 };
    expect(riseOf(cone, 0, 0.1 / R)).toBeLessThan(2500);
    expect(riseOf(cone, 0, 1 / R)).toBe(2500);
    expect(riseOf(cone, 10 / R, 1 / R)).toBe(0);
    // A concave cone: steeper near its top than near its foot.
    expect(riseOf(cone, 1 / R, 1 / R) - riseOf(cone, 2 / R, 1 / R)).toBeGreaterThan(riseOf(cone, 8 / R, 1 / R) - riseOf(cone, 9 / R, 1 / R));
    /** Its volume, km² × m, summed over rings. */
    const volume = (cell: number) => {
      let v = 0;
      for (let r = 0.05; r < 200; r += 0.1) v += riseOf(cone, r / R, cell / R) * 2 * Math.PI * r * 0.1;
      return v;
    };
    expect(volume(100)).toBeCloseTo(volume(1), -4);
    expect(Math.abs(volume(100) / volume(1) - 1)).toBeLessThan(0.15);
  });
});

/** A plain whose plates meet along the equator: an ocean diving north under a continent (an arc, its distance from the edge the latitude's), a
 * deep ocean floor south of 20° S. */
const arcs = (over: Partial<SmallFacts> = {}): SmallFacts => ({
  seed: 11,
  radiusKm: R,
  regime: 'plates',
  heat: 1,
  gravity: 1,
  faceWay,
  noise: () => 0.5,
  placeAt: (d): PlaceFacts => {
    const lat = latOf(d);
    const edge = Math.abs(lat) * 111.2;
    return lat > 0 ? { meet: 2, edge, push: 0.8, crust: 1, below: -2000 } : { meet: lat > -20 ? 4 : 0, edge, push: 0.8, crust: 0, below: lat < -20 ? 4500 : 1000 };
  },
  ...over,
});

describe("a world's small volcanoes", () => {
  it('stands its arcs a band along them, one every some 40 km, at the distance the sinking plate sets', () => {
    const from = ARCS.from + 25 * Math.round(4 * 0.5);
    const all: Volcano[] = [];
    // (Along the equator on the face that faces it, 1,000 km of arc.)
    for (let lon = -4.5; lon <= 4.5; lon += 1.5) all.push(...smallVolcanoes(arcs(), way(from / 111.2, lon), 120 / R, 2, new Map()));
    const mine = [...new Map(all.map((v) => [v.at.join(), v])).values()].filter((v) => Math.abs(Math.atan2(v.at[0], v.at[2]) / RAD) < 4.5 && latOf(v.at) > 0);
    for (const v of mine) {
      expect(Math.abs(latOf(v.at) * 111.2 - from)).toBeLessThanOrEqual(ARCS.band + 1);
      expect(['strato', 'caldera']).toContain(v.kind);
    }
    const along = 9 * 111.2;
    expect(mine.length).toBeGreaterThan(along / ARCS.spacing / 2);
    expect(mine.length).toBeLessThan((along / ARCS.spacing) * 2);
  });

  it('puts seamounts only on deep ocean floors, a kilometre and more, and as many a km² near a face\'s edge as in its middle', () => {
    const count = (lon: number) => smallVolcanoes(arcs(), way(-35, lon), 1500 / R, 20, new Map()).filter((v) => v.kind === 'seamount' && Math.abs(latOf(v.at) + 35) < 8);
    const [middle, edge] = [count(0), count(40)];
    for (const v of [...middle, ...edge]) {
      expect(latOf(v.at)).toBeLessThan(-20);
      expect(v.high).toBeGreaterThanOrEqual(1000);
    }
    expect(edge.length / middle.length).toBeGreaterThan(0.6);
    expect(edge.length / middle.length).toBeLessThan(1.6);
  });

  it('is the same volcano whichever tile or level asks for it, and none its cells would hide', () => {
    const kept = new Map<number, Volcano | null>();
    const a = smallVolcanoes(arcs(), way(1.5, 0), 200 / R, 2, kept);
    const b = smallVolcanoes(arcs(), way(1.5, 1), 200 / R, 2, new Map());
    const shared = a.filter((v) => b.some((w) => w.at.join() === v.at.join()));
    expect(shared.length).toBeGreaterThan(0);
    for (const v of shared) expect(b.find((w) => w.at.join() === v.at.join())).toEqual(v);
    // (The first level's cells, some 100 km: none of them.)
    expect(smallVolcanoes(arcs(), way(1.5, 0), 200 / R, 100, new Map())).toEqual([]);
  });
});

describe("the 3D planet's volcanoes", () => {
  it("stands its arcs' cones over its worn, carved ranges", () => {
    const SEED = 3000;
    const env = seededPlanet(SEED);
    const system = starSystem(env, SEED);
    const { map, plan } = globePlan(env, SEED, system.planet, system.star.age, 48);
    const facts = smallFacts(plan);
    // An arc's cone, the tallest of those round one of its arcs.
    let found: Volcano | null = null;
    for (let f = 0; f < 6 && !found; f++)
      for (let j = 4; j < 44 && !found; j += 4)
        for (let i = 4; i < 44 && !found; i += 4) {
          const d = faceWay(f, (i + 0.5) / 48, (j + 0.5) / 48);
          const p = facts.placeAt(d);
          if (p.meet === 2 && p.push > 0.3 && Math.abs(p.edge - 170) < 40)
            found = smallVolcanoes(facts, d, 400 / plan.radiusKm, 2, new Map())
              .filter((v) => v.kind === 'strato' && v.state !== 'extinct')
              .sort((a, b) => b.high - a.high)[0] ?? null;
        }
    expect(found).not.toBeNull();
    const v = found!;
    const level = 3;
    const G = levelSize(level);
    const heightAt = (d: V3) => {
      const [face, s, t] = wayFace(d);
      const key = { level, face, i: Math.floor((s * G) / TILE), j: Math.floor((t * G) / TILE) };
      const tile = tileOf(plan, map, key);
      const [x, y] = [Math.floor(s * G) - key.i * TILE, Math.floor(t * G) - key.j * TILE];
      return tile[((y + 1) * TILE_SIDE + x + 1) * CHANNELS]!;
    };
    const aside = unit(cross(v.at, [0, 1, 0]));
    const off = (km: number): V3 => unit([v.at[0] + (aside[0] * km) / plan.radiusKm, v.at[1] + (aside[1] * km) / plan.radiusKm, v.at[2] + (aside[2] * km) / plan.radiusKm]);
    const round = Math.max(heightAt(off(2.5 * v.wide * plan.radiusKm)), heightAt(off(-2.5 * v.wide * plan.radiusKm)));
    expect(heightAt(v.at)).toBeGreaterThan(round + 0.5 * v.high);
  });
});
