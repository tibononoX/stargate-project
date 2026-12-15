// Which of the system's worlds are made, held, drawn and taken by the ship as it flies (systemWorlds.ts; docs/ONE_SYSTEM_PLAN.md phases 4 to 6; the owner,
// 2026-12-15: "Finish the one star system first"): pure, its bodies made up here.
import { describe, expect, it } from 'vitest';
import type { V3 } from '../src/tuner/camera/heavens.ts';
import type { Body } from '../src/tuner/camera/space.ts';
import { HELD_MOST, LAND_PX, LEAVING, PLANET, SCENE_FROM, SCENES_MOST, TAKEN_AT, detailPx, stageOf, worldsNear, worldsWanted, type Near, type Own } from '../src/tuner/camera/systemWorlds.ts';

const M = 6e24;
const R = 6_000_000;
/** From the page's world's frame, a planet with one big moon at 60 of its radii, a small one nearer; another planet far off with a moon, a giant's place further. */
const home: Body = { key: 'home', id: 'p3', kind: 'home', at: [0, 0, 0], radius: R, mass: M, sphere: 150 * R };
const moon: Body = { key: 'moon0', id: 'p3-m1', kind: 'moon', at: [60 * R, 0, 0], radius: 1_800_000, mass: M / 80, sphere: 0, index: 0 };
const rock: Body = { key: 'moon1', id: 'p3-m2', kind: 'moon', at: [0, 0, 20 * R], radius: 12_000, mass: 1e15, sphere: 0, index: 1 };
const far: Body = { key: 'planet1', id: 'p1', kind: 'planet', at: [0, 0, -20_000 * R], radius: R, mass: M, sphere: 150 * R, index: 1 };
const farMoon: Body = { key: 'planet1moon0', id: 'p1-m1', kind: 'moon', at: [50 * R, 0, -20_000 * R], radius: 1_500_000, mass: M / 90, sphere: 0, index: 0, of: 1 };
const gas: Body = { key: 'planet5', id: 'p5', kind: 'planet', at: [40_000 * R, 0, 0], radius: 10 * R, mass: 300 * M, sphere: 800 * R, index: 5 };
const bodies = [home, moon, rock, far, farMoon, gas];
const own: Own = { moon: null, round: null, sphere: home.sphere };
const canLand = (i: number) => i !== 5;
const near = (at: V3, ahead: V3, its: Own = own, of: readonly Body[] = bodies) => worldsNear(at, ahead, its, of, canLand, 200_000, 900);
const one = (list: readonly Near[], id: string) => list.find((n) => n.id === id)!;

describe('how a world is drawn from where the eye is', () => {
  it('goes from a dot to a disc, a ball, then its land as it comes, its land where half a pixel of its relief is seen', () => {
    const stages = [1e6, 1000, 100, 1.5].map((radii) => stageOf(R, radii * R, 900));
    expect(stages).toEqual(['dot', 'disc', 'ball', 'land']);
    // (Where its land takes over: the wider of its relief and a texel of its ball, half a pixel.)
    const at = (off: number) => detailPx(1_800_000, off, 900);
    expect(at(1_800_000 + (8000 * 900) / LAND_PX)).toBeCloseTo(LAND_PX, 6);
    // (A big ball's texel is wider than its relief.)
    expect(detailPx(60_000_000, 120_000_000, 900)).toBeGreaterThan(detailPx(6_000_000, 66_000_000, 900));
  });
});

describe('the worlds one may come down to, from where the ship is', () => {
  it('are the planets with ground and the big moons, never the giant, a rock or the page\'s own', () => {
    expect(near([2 * R, 0, 0], [1, 0, 0]).map((n) => n.id).sort()).toEqual(['p1', 'p1-m1', 'p3-m1']);
  });
  it('in its own world\'s pull only what goes round within it may take the ship', () => {
    const there = near([2 * R, 0, 0], [0, 0, -1]);
    expect(one(there, 'p1').over).toBe(0);
    expect(one(there, 'p1').make).toBe(false);
    const toMoon = one(near([45 * R, 0, 0], [1, 0, 0]), 'p3-m1');
    expect([toMoon.make, toMoon.takes]).toEqual([true, false]);
    expect(one(near([45 * R, 0, 0], [-1, 0, 0]), 'p3-m1').make).toBe(false);
    expect(one(near([58 * R, 0, 0], [1, 0, 0]), 'p3-m1').takes).toBe(true);
  });
  it('out of it, a planet the ship heads for is made from 3000 of its radii, whatever its way from 1000, and takes the ship within 240', () => {
    const at = (radii: number, ahead: V3 = [0, 0, -1]) => one(near([0, 0, -20_000 * R + radii * R], ahead), 'p1');
    expect([at(PLANET.from + 10).make, at(PLANET.from - 10).make, at(PLANET.from - 10, [1, 0, 0]).make, at(PLANET.anyway - 10, [1, 0, 0]).make]).toEqual([false, true, false, true]);
    expect([at(TAKEN_AT + 1).takes, at(TAKEN_AT - 1).takes]).toEqual([false, true]);
    expect([at(PLANET.until - 10).done, at(PLANET.until + 10).done]).toEqual([false, true]);
  });
  it('out of a moon\'s, its planet takes the ship a little past its edge, made ahead before it, never to and fro there', () => {
    // (From the moon's frame: its planet among the planets.)
    const planet: Body = { ...home, key: 'planet3', kind: 'planet', index: 3, at: [-60 * R, 0, 0] };
    const moonOwn: Own = { moon: 'p3-m1', round: 'planet3', sphere: 8 * R };
    const list = (radii: number, way: number) => one(near([radii * R, 0, 0], [way, 0, 0], moonOwn, [{ ...moon, key: 'home', kind: 'home', at: [0, 0, 0] }, planet]), 'p3');
    expect([list(8 * LEAVING.from - 0.1, 1).make, list(8 * LEAVING.from + 0.1, 1).make, list(8 * LEAVING.from + 0.1, -1).make]).toEqual([false, true, false]);
    expect([list(8.4, 1).takes, list(8 * LEAVING.over + 0.1, 1).takes]).toEqual([false, true]);
  });
  it('the jumper\'s target is made ahead however far it is and whatever its way, before any other, with its scene (the owner\'s video: the moon "wasn\'t preloaded")', () => {
    const list = (target: string | null) => worldsNear([2 * R, 0, 0], [0, 1, 0], own, bodies, canLand, 200_000, 900, target);
    expect(one(list(null), 'p3-m1')).toMatchObject({ aimed: false, make: false });
    expect(one(list('p3-m1'), 'p3-m1')).toMatchObject({ aimed: true, make: true, done: false, takes: false });
    expect(one(list('p1'), 'p1')).toMatchObject({ make: true, done: false, over: 0, takes: false });
    expect(worldsWanted(list('p1'), []).make?.id).toBe('p1');
    expect(worldsWanted(list('p1'), [{ id: 'p1', whole: true, scene: false }]).scenes).toEqual(['p1']);
    // (Let go as the target, one being made still far off is given up.)
    expect(worldsWanted(list(null), [{ id: 'p1', whole: false, scene: false }]).leave).toEqual(['p1']);
  });
  it('are given the one it is deepest in first: a planet\'s, then its moon\'s as it comes near that', () => {
    const order = (off: number) => near([50 * R, 0, -20_000 * R + off * R], [0, 0, -1]).map((n) => n.id).slice(0, 2);
    expect([order(3), order(1)]).toEqual([['p1', 'p1-m1'], ['p1-m1', 'p1']]);
  });
});

describe('what to do of them, a beat', () => {
  const n = (id: string, share: number, more: Partial<Near> = {}): Near => ({ b: moon, id, near: share * 10, over: 10, share, heading: 1, px: 0, aimed: false, make: true, done: false, takes: share < 1, ...more });
  it('makes one at a time, the nearest first, and none twice', () => {
    expect(worldsWanted([n('a', 1), n('b', 2)], []).make?.id).toBe('a');
    expect(worldsWanted([n('a', 1), n('b', 2)], [{ id: 'a', whole: false, scene: false }]).make).toBeNull();
    expect(worldsWanted([n('a', 1), n('b', 2)], [{ id: 'a', whole: true, scene: false }]).make?.id).toBe('b');
  });
  it('gives up one being made that the ship turned away from; one made is kept', () => {
    const away = [n('a', 5, { make: false, done: true })];
    expect(worldsWanted(away, [{ id: 'a', whole: false, scene: false }]).leave).toEqual(['a']);
    expect(worldsWanted(away, [{ id: 'a', whole: true, scene: false }]).leave).toEqual([]);
  });
  it('holds so many at most, the farthest let go of first', () => {
    const held = Array.from({ length: HELD_MOST }, (_, i) => ({ id: `h${i}`, whole: true, scene: false }));
    const list = [n('new', 0.5), ...held.map((h, i) => n(h.id, 10 + i, { make: false }))];
    expect(worldsWanted(list, held)).toMatchObject({ make: { id: 'new' }, leave: [`h${HELD_MOST - 1}`] });
  });
  it('gives a scene to so many at most, near where their frame takes the ship, kept till twice that far', () => {
    const held = ['a', 'b', 'c'].map((id) => ({ id, whole: true, scene: false }));
    expect(worldsWanted([n('a', 0.5), n('b', 1), n('c', 1.5)], held).scenes).toHaveLength(SCENES_MOST);
    const at = (share: number, scene: boolean) => worldsWanted([n('a', share)], [{ id: 'a', whole: true, scene }]).scenes.length;
    expect([at(SCENE_FROM * 0.9, false), at(SCENE_FROM * 1.5, false), at(SCENE_FROM * 1.5, true), at(SCENE_FROM * 2.1, true)]).toEqual([1, 0, 1, 0]);
  });
});
