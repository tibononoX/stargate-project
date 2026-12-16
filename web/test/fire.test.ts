// The biomes plan's phase 9 (docs/biomes-plan/14): what live volcanoes lay round them (fire.ts), its covers (cover.ts fired), its light (lavaLight.ts), its steam (steam.ts).
import { describe, expect, it } from 'vitest';
import { ASH, COVERS, coverClimate, coverWeights, fired, FIRED_GLSL, MELTS, N_COVERS } from '../src/tuner/camera/cover.ts';
import {
  drawnOf, EACH_FIRE, erupting, fireAt, FIRE_COVERS, FIRE_GLSL, fireNumbers, fireOn, fireShares, firesNear, FLOW, levelled, liveFires, MOST_FIRES, nearOf, NO_FIRE, NO_LAVA, noFire, offFires, pooled, POOL, returnYears, type Fire, type LiveFire,
} from '../src/tuner/camera/fire.ts';
import { planet, planetMade } from '../src/tuner/camera/globe.ts';
import type { V3 } from '../src/tuner/camera/globeMap.ts';
import { EARTHLIKE } from '../src/tuner/camera/kit.ts';
import { gateNumbers, MOST_LAVA } from '../src/tuner/camera/lamps.ts';
import { lampsRound, LavaLight, lavaPool } from '../src/tuner/camera/lavaLight.ts';
import { heightAt, limits } from '../src/tuner/camera/land.ts';
import { BODY } from '../src/tuner/camera/planet.ts';
import { GEYSER, geyserAt, puffsOf, RISES, ventsOf, type Puff } from '../src/tuner/camera/steam.ts';

const R = 6_000_000;
const point = (d: V3): V3 => [R * d[0], R * (d[1] - 1), R * d[2]];
const cone = (seed: number, more: Partial<LiveFire> = {}): Fire => fireOn({ at: [0, 1, 0], wide: 8000 / R, crater: 500 / R, active: true, ashy: true, seed, spring: [6500, 2000, 150], ...more }, R, (d) => d, point);
/** A place so far east and north of it. */
const off = (v: Fire, a: number, b: number): V3 => [0, 1, 2].map((k) => v.c[k]! + a * v.east[k]! + b * v.north[k]!) as unknown as V3;
const seeds = Array.from({ length: 60 }, (_, i) => 7 + 911 * i);

describe('what a volcano lays', () => {
  it('draws the same of one number each time, its flows as long and as wide as FLOW has them', () => {
    for (const s of seeds) {
      const v = cone(s);
      expect(drawnOf(v)).toEqual(drawnOf(v));
      for (const f of v.flows) {
        expect(f.long).toBeGreaterThanOrEqual(FLOW.longs[0]);
        expect(f.long).toBeLessThanOrEqual(FLOW.longs[1]);
        expect(f.half).toBeGreaterThanOrEqual(FLOW.wides[0]);
        expect(f.from).toBeGreaterThanOrEqual(1.2 * v.crater);
      }
    }
    // (Few of the active erupt at once; none of the dormant, their flows all centuries old.)
    const now = seeds.filter((s) => erupting(cone(s))).length / seeds.length;
    expect(now).toBeLessThan(0.2);
    expect(seeds.some((s) => cone(s, { active: false }).flows.some((f) => f.years < 400))).toBe(false);
  });
  it('lays a flow on its middle, thick, nothing past its sides; its youngest where two cross', () => {
    for (const s of seeds.slice(0, 20)) {
      const v = cone(s);
      for (const f of v.flows) {
        const r = f.from + 0.4 * f.long;
        // (Found by going across it: it sways.)
        const hits = Array.from({ length: 161 }, (_, i) => (i - 80) * 0.02 * f.long).map((x) => fireAt(off(v, r * Math.cos(f.way) - x * Math.sin(f.way), r * Math.sin(f.way) + x * Math.cos(f.way)), [v], 0, noFire()));
        const on = hits.filter((h) => h.edge > 0);
        expect(on.length).toBeGreaterThan(0);
        expect(Math.max(...on.map((h) => h.thick))).toBeGreaterThan(1);
        for (const h of on) expect(h.years).toBeLessThanOrEqual(NO_LAVA);
        expect(hits.some((h) => h.years <= f.years)).toBe(true);
      }
    }
  });
  it('leaves what is far from it alone: never anything where nearOf says nothing is', () => {
    let [near, far] = [0, 0];
    for (const s of seeds) {
      const v = cone(s);
      for (let i = 0; i < 400; i++) {
        const [a, b] = [(((i * 7919) % 1000) / 500 - 1) * 11_000, (((i * 104_729 + s) % 1000) / 500 - 1) * 11_000];
        const q = off(v, a, b);
        const h = fireAt(q, [v], 0, noFire());
        if (nearOf(v, q) > 0) {
          far++;
          expect([h.years, h.ash, h.thick]).toEqual([NO_LAVA, 0, 0]);
          expect(h.field).toBeLessThan(-100);
          expect(h.molten).toBeLessThan(-90);
        } else near++;
      }
    }
    expect(near).toBeGreaterThan(1000);
    expect(far).toBeGreaterThan(1000);
  });
  it('has its springs level and white, their pools where the steam rises', () => {
    const v = cone(41);
    expect(v.pools).toHaveLength(POOL.many);
    for (const p of v.pools) {
      const h = fireAt(off(v, p.east, p.north), [v], 0, noFire());
      expect(h.field).toBeGreaterThan(0);
      expect(h.pool).toBeGreaterThan(0.5 * p.wide);
      expect(levelled(h)).toBeLessThan(0.05);
      expect(pooled(h)).toBeLessThan(0);
      // (Not in how its big forms slope: a pool's own hollow had it drawn as on a slope.)
      expect(pooled(h, 70)).toBe(0);
    }
    expect(levelled(NO_FIRE)).toBe(1);
  });
});

describe('how life comes back', () => {
  it('in under some 150 years where hot and wet, in thousands where cold or dry (S130)', () => {
    expect(returnYears(25, 3)).toBeLessThanOrEqual(150);
    expect(returnYears(2, 3)).toBeGreaterThan(1500);
    expect(returnYears(25, 0.1)).toBeGreaterThan(900);
  });
  it('bare, then its first plants, then the country; on a world where nothing grows, bare for ever', () => {
    const on = (years: number, noPlants = 0) => fireShares({ ...NO_FIRE, years, edge: 20 }, 25, 3, 0, noPlants).slice();
    expect(on(10)).toEqual([1, 0, 0]);
    expect(on(80)).toEqual([0, 1, 0]);
    expect(on(400)).toEqual([0, 0, 0]);
    expect(on(400, 1)).toEqual([1, 0, 0]);
    expect(on(1e6, 1)).toEqual([1, 0, 0]);
    const ash = (ashYears: number, years = NO_LAVA) => fireShares({ ...NO_FIRE, ash: 1, ashYears, years, edge: years < NO_LAVA ? 20 : 0 }, 25, 3, 0, 0).slice();
    expect(ash(5)).toEqual([0, 0, 1]);
    expect(ash(300)).toEqual([0, 0, 0]);
    // (A flow as young as the ash runs over it; an old one lies under it.)
    expect(ash(5, 5)).toEqual([1, 0, 0]);
    expect(ash(5, 60)).toEqual([0, 0, 1]);
  });
  it('goes over every cover, all of them still adding up to one; not under the sea, nor over old ice', () => {
    const c = coverClimate(26, 2, 2, 0.14, 0.06, 0);
    const of = (years: number, above = 100, climate = c) => {
      const w = coverWeights(climate, 0, 0, new Float32Array(N_COVERS), EARTHLIKE, above);
      return fired(w, climate, 0, { ...NO_FIRE, years, edge: 20 }, EARTHLIKE, above);
    };
    const share = (w: Float32Array, name: (typeof COVERS)[number]) => w[COVERS.indexOf(name)]!;
    expect(share(of(5), 'fresh lava')).toBe(1);
    expect(share(of(70), 'old lava')).toBe(1);
    for (const y of [0, 5, 70, 5000]) expect(of(y).reduce((a, b) => a + b, 0)).toBeCloseTo(1, 5);
    expect(share(of(5, -3), 'fresh lava')).toBe(0);
    const cold = coverClimate(-12, 1, 8, 0.14, 0.06, 0);
    expect(share(of(MELTS - 1, 100, cold), 'fresh lava')).toBe(1);
    expect(share(of(MELTS + 400, 100, cold), 'ice')).toBe(1);
    for (const name of FIRE_COVERS) expect(FIRED_GLSL).toContain(`cw${COVERS.indexOf(name)}_ += k * `);
    // (Ash is bare lava's cover, told apart: no more covers have room, land.ts COVER_ROOM.)
    const ashy = fired(coverWeights(c, 0, 0, new Float32Array(N_COVERS), EARTHLIKE, 100), c, 0, { ...NO_FIRE, ash: 1, ashYears: 5 }, EARTHLIKE, 100);
    expect([share(ashy, 'fresh lava'), ASH.share]).toEqual([1, 1]);
    of(5);
    expect(ASH.share).toBe(0);
  });
});

describe('the volcanoes handed to the card', () => {
  it('are told in numbers a card keeps whole, what it reads of them what the processor has', () => {
    const list = seeds.slice(0, MOST_FIRES).map((s) => cone(s));
    const q: V3 = [100, 0, -50];
    const out = fireNumbers(list, q);
    expect(out).toHaveLength(4 * EACH_FIRE * MOST_FIRES);
    list.forEach((v, n) => {
      const o = 4 * EACH_FIRE * n;
      expect(out[o + 15]).toBe(v.flows.length);
      v.flows.forEach((f, k) => {
        const at = o + 4 * (5 + 2 * k);
        expect(out[at]).toBeCloseTo(f.from, 1);
        expect(out[at + 3]).toBe(Math.fround(f.years));
        const first = Math.floor(out[at + 7]! / 4096);
        expect((first * 2 * Math.PI) / 4096).toBeCloseTo(f.sways[0], 6);
        expect(((out[at + 7]! - 4096 * first) * 2 * Math.PI) / 4096).toBeCloseTo(f.sways[1], 6);
      });
      v.pools.forEach((p, k) => {
        const at = o + 4 * (5 + 2 * FLOW.most) + 2 * k;
        const east = Math.floor(out[at]! / 4096);
        expect((east - 2048) * 0.125 + v.spring[0]).toBeCloseTo(p.east, 6);
        expect((out[at]! - 4096 * east - 2048) * 0.125 + v.spring[1]).toBeCloseTo(p.north, 6);
        expect(out[at + 1]).toBe(p.wide);
      });
    });
    // (A few hundred numbers of four: the land's shader has room for 1,024 with its own.)
    expect(EACH_FIRE * MOST_FIRES).toBeLessThanOrEqual(260);
    expect(FIRE_GLSL).toContain(`uniform vec4 u_fires[${EACH_FIRE * MOST_FIRES}]`);
    // (Asked of a pixel only where one lies on its piece: 2 to 8 ms a frame else.)
    expect(FIRE_GLSL).toContain('if ((fireMask_ & (1 << n)) == 0) continue;');
  });
  it('the nearest first, none out of reach', () => {
    const list = seeds.slice(0, 20).map((s, i) => fireOn({ at: [Math.sin(0.02 * i), Math.cos(0.02 * i), 0], wide: 8000 / R, crater: 500 / R, active: true, ashy: true, seed: s, spring: [0, 0, 0] }, R, (d) => d, point));
    const near = firesNear(list, [0, 0, 0], 130_000);
    expect(near[0]).toBe(list[0]);
    expect(near).toHaveLength(2);
    expect(firesNear(list, [0, 0, 0], 1e7)).toHaveLength(MOST_FIRES);
  });
});

describe('a world’s', () => {
  it('lie over its sea, its gate on none of what they laid', { timeout: 60_000 }, () => {
    planet();
    const { map, place } = planetMade()!;
    expect(map.fires.length).toBeGreaterThan(0);
    expect(map.fires.some((v) => v.active) && map.fires.some((v) => v.spring[2] > 0)).toBe(true);
    expect(offFires(map.fires, place.up, BODY.radiusKm * 1000)).toBe(true);
    expect(heightAt(0, 0)).toBeGreaterThan(limits.sea);
  });
  it('an extinct one lays nothing; springs need water in the ground', () => {
    const v = { at: [0, 1, 0] as V3, kind: 'strato', wide: 0.002, high: 2000, crater: 0.0001, deep: 100, age: 0.1, state: 'active', chain: -1 } as const;
    expect(liveFires([{ ...v, state: 'extinct' }], null, 6000, () => 500)).toEqual([]);
    expect(liveFires([v], null, 6000, () => -3000)).toEqual([]);
    const many = Array.from({ length: 40 }, (_, i) => ({ ...v, at: [Math.sin(i), Math.cos(i), 0] as V3 }));
    expect(liveFires(many, null, 6000, () => 500).some((f) => f.spring[2] > 0)).toBe(true);
    expect(liveFires(many, null, 6000, () => 500, false).some((f) => f.spring[2] > 0)).toBe(false);
  });
});

describe('its light', () => {
  it('is a few lamps, as much of them as there is molten rock round one', () => {
    const lamps = lampsRound(0, 0, (x) => (x > 20 ? 5 : -5));
    expect(lamps.length).toBeGreaterThan(2);
    expect(lamps.length).toBeLessThanOrEqual(MOST_LAVA);
    expect(lampsRound(0, 0, () => -1)).toEqual([]);
    const all = lamps.reduce((s, l) => s + l.wide, 0);
    expect(all).toBeGreaterThan(0.3 * Math.PI * 112 ** 2);
    expect(lavaPool([])).toEqual([0, 0, 0]);
    const [near, far] = [lavaPool([[10, -2, 0, 2000]]), lavaPool([[90, -2, 0, 2000]])];
    expect(near[0]).toBeGreaterThan(3 * far[0]);
    expect(near[0]).toBeGreaterThan(near[2]);
  });
  it('comes and goes softly as one moves, and goes into the scene’s block after the gate’s', () => {
    const l = new LavaLight();
    const at = (x: number, now: number) => l.seen({ x, y: 2, z: 0 }, now, true, (a) => (a > 60 ? 5 : -5), () => 0);
    const first = at(0, 1000);
    expect(first.length).toBeGreaterThan(0);
    const next = at(30, 1016);
    // (Those new there come up from nothing.)
    expect(next.some((v) => v[3] < 0.1 * 256)).toBe(true);
    const numbers = gateNumbers(null, 3, [[1, 2, 3, 400]]);
    const o = numbers.length - 4 * (MOST_LAVA + 1);
    expect([...numbers.slice(o, o + 8)]).toEqual([1, 3, 0, 0, 1, 2, 3, 400]);
  });
});

describe('what rises', () => {
  it('a geyser erupts on its own clock, the same for everyone, some minutes apart', () => {
    const when = Array.from({ length: 4000 }, (_, i) => geyserAt(1234, 1.7e12 + i * 1000).strength);
    const share = when.filter((s) => s > 0.02).length / when.length;
    expect(share).toBeGreaterThan(GEYSER.lasts / (GEYSER.every[0] + GEYSER.every[1]) / 2);
    expect(share).toBeLessThan((1.2 * GEYSER.lasts) / GEYSER.every[0]);
    expect(Math.max(...when)).toBe(1);
  });
  it('puffs stay by what they rise from, thin at both ends of their time', () => {
    const v = cone(41);
    const vents = ventsOf(v, true, (x, z) => ({ x, y: 10, z }));
    expect(vents.filter((x) => x.kind === 'crater')).toHaveLength(1);
    expect(vents).toHaveLength(POOL.many + 1);
    // (None on ground too steep for water to stand.)
    expect(ventsOf(v, false, () => null)).toEqual([]);
    for (const vent of vents) {
      const out: Puff[] = [];
      puffsOf(vent, 1.7e12, [1, 0], out);
      expect(out.length).toBeLessThanOrEqual(RISES[vent.kind].many);
      for (const p of out) {
        expect(p.thick).toBeGreaterThanOrEqual(0);
        expect(p.thick).toBeLessThanOrEqual(RISES[vent.kind].thick);
        expect(p.y).toBeGreaterThanOrEqual(10);
        expect(Math.hypot(p.x - vent.x, p.z - vent.z)).toBeLessThan(vent.kind === 'crater' ? 1000 : 40);
      }
    }
  });
});
