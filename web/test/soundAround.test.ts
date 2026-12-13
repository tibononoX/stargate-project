// What lives and grows round the ear in a 3D world, each from where it is (lib/spatial/around.ts; docs/sound-plan/08): the ring of sounds round the
// ear, how much of each side's sound each biome round it is, its beds by that, its singers in their own patches of land, each call from there.
import { ATMOSPHERE_PRESETS, deriveEnvironment, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { FIELD, MOST_BEDS, PATCH, REACH, SIDES, bedsRound, onSides, roundEar, sideWay, songsRound, type CoverAt } from '../src/lib/spatial/around.ts';
import { conditionsAt, lifeBeds, lifeHits, plantBeds } from '../src/lib/ambience/score.ts';
import { soundWorld } from '../src/lib/ambience/world.ts';
import { SONGS } from '../src/lib/ambience/life.ts';

const SEED = 4242;
/** A world of `biome`, its day an Earth's (the seed's own is locked to its sun: an endless dusk, no morning). */
function env(biome: Environment['biome'], variant: Environment['variant']): Environment {
  const own = deriveEnvironment(SEED);
  const { locked: _, ...day } = own.day;
  return { ...own, biome, variant, atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, day: { ...day, minutes: 1440 } };
}
const WOODS = { key: 'woods', world: soundWorld(env('forest', 'mixed'), SEED, false) };
const MEADOW = { key: 'meadow', world: soundWorld(env('plains', 'meadow'), SEED, false) };
/** Woods east of x = 0 (x > 0), a meadow west of it. */
const split: CoverAt = (x) => (x > 0 ? WOODS : MEADOW);
const woodsOnly: CoverAt = () => WOODS;
const sum = (a: number[]) => a.reduce((s, v) => s + v, 0);

/** A summer's morning in the woods, its birds singing. */
function morning() {
  const e = env('forest', 'mixed');
  for (let h = 0; h < 48; h++) {
    const moment = 1_765_000_000_000 + h * 1_800_000;
    const c = conditionsAt(WOODS.world, e, moment, moment, { weather: 'clear' });
    if (c.sun > 8 && c.sun < 30 && c.rising && WOODS.world.life.singers.some((s) => lifeHits(WOODS.world, c, moment, moment + 60_000).some((h) => h.id.startsWith(`life:${s.id}`)))) return { c, moment };
  }
  throw new Error('no morning with birds');
}

describe('the ring round the ear', () => {
  it('shares a way between the two sides it lies between, at equal power', () => {
    for (let k = 0; k < SIDES; k++) {
      const on = onSides(sideWay(k));
      expect(on[k]).toBeCloseTo(1, 9);
      expect(sum(on.map((g) => g * g))).toBeCloseTo(1, 9);
    }
    const between = onSides((sideWay(1) + sideWay(2)) / 2);
    expect(between[1]).toBeCloseTo(Math.SQRT1_2, 9);
    expect(between[2]).toBeCloseTo(Math.SQRT1_2, 9);
    expect(sum(onSides(-0.3).map((g) => g * g))).toBeCloseTo(1, 9);
  });
});

describe('the biomes round the ear', () => {
  it('in the middle of one biome: all of every side, from all round alike', () => {
    const [round, ...rest] = roundEar(0, 0, woodsOnly);
    expect(rest).toEqual([]);
    expect(sum(round!.wide)).toBeCloseTo(1, 9);
    expect(sum(round!.near)).toBeCloseTo(1, 9);
    for (const share of round!.wide) expect(share).toBeCloseTo(1 / SIDES, 1);
  });

  it('at its edge: each from its own side, the near plants more sharply than the far choruses', () => {
    const rounds = roundEar(-0.01, 0, split);
    const woods = rounds.find((r) => r.key === 'woods')!;
    const meadow = rounds.find((r) => r.key === 'meadow')!;
    // (Side 0 faces +x, the woods; side 3 faces -x, the meadow.)
    expect(woods.wide[0]).toBeGreaterThan(0.1);
    expect(woods.wide[3]).toBe(0);
    expect(meadow.wide[3]).toBeGreaterThan(0.1);
    expect(meadow.wide[0]).toBe(0);
    for (let k = 0; k < SIDES; k++) expect(woods.wide[k]! + meadow.wide[k]!).toBeCloseTo(sum(roundEar(0, 0, woodsOnly)[0]!.wide.slice(k, k + 1)), 1);
    // 100 m into the meadow: the woods still heard from their side (some -15 dB: their birds are heard from them apart), their plants hardly.
    const off = roundEar(-100, 0, split).find((r) => r.key === 'woods')!;
    expect(sum(off.wide)).toBeGreaterThan(0.02);
    expect(sum(off.near)).toBeLessThan(sum(off.wide) / 3);
    expect(off.wide[3]).toBe(0);
  });

  it('none of the sea', () => {
    expect(roundEar(0, 0, () => null)).toEqual([]);
    expect(sum(roundEar(0, 0, (x) => (x > 0 ? null : MEADOW))[0]!.wide)).toBeCloseTo(0.5, 1);
  });

  it("plays each biome's choruses and plants as loud as the 2D game's where one stands in it, by how much of the land round it fills", () => {
    const { c } = morning();
    const all = bedsRound(roundEar(0, 0, woodsOnly), { ...c, aloft: 1 });
    const own = [...lifeBeds(WOODS.world, c), ...plantBeds(WOODS.world, c)].sort((a, b) => b.level - a.level).slice(0, MOST_BEDS);
    expect(all.length).toBe(own.length);
    for (const p of all) {
      const bed = own.find((b) => `woods:${b.id}` === p.of.id)!;
      expect(p.of.level * Math.hypot(...p.sides)).toBeCloseTo(bed.level, 6);
    }
    // At the edge, half the land each: each half as strong (power), from its side; high over it, fainter.
    const edge = bedsRound(roundEar(-0.01, 0, split), { ...c, aloft: 1 });
    const woods = edge.filter((p) => p.of.id.startsWith('woods:'));
    expect(woods.length).toBeGreaterThan(0);
    for (const p of woods) expect(p.sides[3]).toBe(0);
    const up = bedsRound(roundEar(0, 0, woodsOnly), { ...c, aloft: 0.25 });
    expect(up[0]!.of.level).toBeCloseTo(all[0]!.of.level * 0.25, 9);
  });
});

describe('the singers round the ear', () => {
  const { c, moment } = morning();
  const minute = (x: number, coverAt = woodsOnly, from = moment) => songsRound(x, 0, from, from + 60_000, { ...c, aloft: 1 }, SEED, coverAt);

  it('sing where they live: the same calls whoever listens, windows joining with no gap and no double', () => {
    const a = minute(0);
    expect(a.length).toBeGreaterThan(0);
    expect(minute(0).map((p) => p.of.id)).toEqual(a.map((p) => p.of.id));
    const halves = [...songsRound(0, 0, moment, moment + 30_000, { ...c, aloft: 1 }, SEED, woodsOnly), ...songsRound(0, 0, moment + 30_000, moment + 60_000, { ...c, aloft: 1 }, SEED, woodsOnly)];
    expect(halves.map((p) => p.of.id).sort()).toEqual(a.map((p) => p.of.id).sort());
    // Ten metres on, the same birds in the same trees: most of the same calls, from a little elsewhere.
    const on = new Set(minute(10).map((p) => p.of.id));
    expect(a.filter((p) => on.has(p.of.id)).length).toBeGreaterThan(0.5 * a.length);
  });

  it('as many as the 2D game has over as much land, each as loud as it is near', () => {
    // Over a long morning, the near ones (within the 2D scene's 120 m) about as many as the 2D game's.
    let [placed, scene] = [0, 0];
    for (let m = 0; m < 30; m++) {
      const from = moment + m * 60_000;
      const ear = songsRound(0, 0, from, from + 60_000, { ...c, aloft: 1 }, SEED, woodsOnly);
      placed += ear.filter((p) => p.of.voice === 'song' && p.of.level >= 0.999 * Math.min(...WOODS.world.life.singers.map((s) => s.level)) * (15 / 120)).length;
      scene += lifeHits(WOODS.world, { ...c, aloft: 1 }, from, from + 60_000).filter((h) => !SONGS[(WOODS.world.life.singers.find((s) => h.id.startsWith(`life:${s.id}:`)) ?? WOODS.world.life.singers[0]!).kind]?.far).length;
    }
    expect(scene).toBeGreaterThan(20);
    expect(placed / scene).toBeGreaterThan(0.4);
    expect(placed / scene).toBeLessThan(2.5);
    for (const p of minute(0)) if (p.of.voice === 'song') expect(p.of.level).toBeLessThanOrEqual(Math.max(...WOODS.world.life.singers.map((s) => s.level)) + 1e-9);
  });

  it('from their side: the woods to the east, nothing from the meadow side but its own', () => {
    const calls = minute(-0.01, (x) => (x > 0 ? WOODS : null));
    expect(calls.length).toBeGreaterThan(0);
    for (const p of calls) {
      expect(p.sides[3]).toBe(0);
      expect(sum(p.sides.map((g) => g * g))).toBeCloseTo(1, 9);
    }
    // Out of reach of every patch, none.
    expect(minute(-(REACH + 2 * PATCH), (x) => (x > 0 ? WOODS : null)).filter((p) => !SONGS[WOODS.world.life.singers.find((s) => p.of.id.startsWith(`life:${s.id}:`))!.kind]?.far)).toEqual([]);
  });

  it('heard over the land between, through the air, so high over it', () => {
    const near = minute(0);
    const behind = songsRound(0, 0, moment, moment + 60_000, { ...c, aloft: 1 }, SEED, woodsOnly, () => ({ gain: 0.01, cutoff: 500 }));
    const placed = near.filter((p) => !p.of.id.includes(':-1:'));
    expect(placed.length).toBeGreaterThan(0);
    for (const p of behind.filter((p) => !p.of.id.includes(':-1:'))) if (p.of.voice === 'song') expect(p.of.cutoff).toBe(500);
    const up = songsRound(0, 0, moment, moment + 60_000, { ...c, aloft: 0.5 }, SEED, woodsOnly);
    expect(up.length).toBe(near.length);
    up.forEach((p, i) => p.of.voice === 'song' && near[i]!.of.voice === 'song' && expect(p.of.level).toBeCloseTo(near[i]!.of.level * 0.5, 9));
  });

  it('the rings are as the field says: log-spaced', () => {
    for (let i = 1; i < FIELD.rings.length; i++) expect(FIELD.rings[i]! / FIELD.rings[i - 1]!).toBeGreaterThan(2);
  });
});
