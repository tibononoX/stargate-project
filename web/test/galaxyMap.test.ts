// The galaxy map (lib/galaxyMap.ts, lib/galaxy/places.ts, lib/glGalaxy.ts; the owner's request, 2026-12-07): the address book's
// systems and no others, each where its address says; the camera; the way into a system as one movement.
import { EARTH_ENVIRONMENT, LORE_SEEDS, LORE_WORLDS, SOLAR_SYSTEM, loreAddress, seededAddress, seededPlanet, systemBodies, type Vec3 } from '@stargate/shared';
import { describe, expect, it, vi } from 'vitest';
import type { Planet } from '../src/lib/api.ts';
import { chart } from '../src/lib/galaxy/atlas.ts';
import { GALAXY_RADIUS, apart, calibrate, calibrating, starsAt } from '../src/lib/galaxy/system.ts';
import { addressPlace, chartReady, prepareChart } from '../src/lib/galaxy/places.ts';
import { diveAt, heldTarget, homeCamera, keptUnder, knownSystems, lightYears, pickDistance, planeUnder, scaleBar, searched, shortLightYears, systemCard, systemUnder, toward, zoomedTarget, type SystemShot } from '../src/lib/galaxyMap.ts';
import { boxesAt, starCloud } from '../src/lib/glGalaxy.ts';
import { worldOf } from '../src/lib/planetDetails.ts';
import { project, viewOf, type MapCamera, type Shown } from '../src/lib/starMap.ts';
import { addressBook } from '../src/lib/state.ts';

const planet = (id: number, name: string, seed: number, more: Partial<Planet> = {}): Planet =>
  ({ id, name, seed, ...seededAddress(seed), dialMode: 'dhd', hasIris: false, alarm: false, colors: { front: '', mid: '', sky: '' }, environment: seededPlanet(seed), environmentChosen: false, privateIris: false, lore: null, gone: false, hidden: false, about: null, goneWhy: null, ...more }) as Planet;
const canon = (id: number, name: string, more: Partial<Planet> = {}) => {
  const seed = LORE_SEEDS[name]![0]!;
  const { address, poo } = loreAddress(LORE_WORLDS.find((w) => w.name === name)!, seed);
  return planet(id, name, seed, { address, poo, lore: name, ...more } as Partial<Planet>);
};
const EARTH = planet(1, 'Earth', 1, { address: 'bZEjKc', poo: 1, dialMode: 'earth', alarm: true });
const CHULAK = canon(3, 'Chulak');
const ABYDOS = canon(2, 'Abydos', { gone: true, goneWhy: 'Destroyed by Anubis.' });
const OURS = planet(40, 'Ours', 4242);
const HIDDEN = planet(60, 'PXX-060', 977, { hidden: true });
const PLANETS = [OURS, CHULAK, EARTH, ABYDOS, HIDDEN];
const ALL = { oneWay: true, unreachable: true, players: true, canon: true, found: true };
const systems = knownSystems(addressBook(PLANETS, EARTH, ALL));

describe("the systems on the map", () => {
  it('are the address book’s, filters and all: nothing it does not show', () => {
    expect(systems.map((s) => s.id).sort((a, b) => a - b)).toEqual([1, 2, 3, 40, 60]);
    const some = knownSystems(addressBook(PLANETS, EARTH, { ...ALL, canon: false, found: false }));
    expect(some.map((s) => s.id).sort((a, b) => a - b)).toEqual([1, 40]);
    // (A hidden world not found is not in the planets the page has: nowhere to come from.)
    expect(knownSystems(addressBook([EARTH, CHULAK], EARTH, ALL))).toHaveLength(2);
  });

  it('stand where their addresses say, as the galaxy explorer has them: Earth first, then the nearest', () => {
    const { worlds } = chart();
    for (const s of systems.filter((s) => s.entry.planet.lore || s.id === 1)) expect(s.at, s.name).toEqual([...worlds.find((w) => w.name === s.name)!.at]);
    expect(systems[0]!.id).toBe(1);
    expect(systems[1]!.name).toBe('Abydos');
    expect(systems[1]!.far).toBeGreaterThan(250);
    expect(systems[1]!.far).toBeLessThan(350);
    for (let i = 2; i < systems.length; i++) expect(systems[i]!.far).toBeGreaterThanOrEqual(systems[i - 1]!.far);
  });

  it('are measured from where one is', () => {
    const from = knownSystems(addressBook(PLANETS, CHULAK, ALL));
    expect(from[0]!.name).toBe('Chulak');
    expect(from.find((s) => s.id === 1)!.far).toBeCloseTo(systems.find((s) => s.id === 3)!.far, 6);
  });

  it('are found by name or by address, as in the book', () => {
    expect(searched(systems, 'chul').map((s) => s.name)).toEqual(['Chulak']);
    expect(searched(systems, CHULAK.address).map((s) => s.name)).toEqual(['Chulak']);
    expect(searched(systems, '  ')).toHaveLength(5);
  });

  it('say when their gate can’t be reached', () => {
    expect(systems.find((s) => s.id === 2)!.shut).toBe(true);
    expect(systems.find((s) => s.id === 1)!.shut).toBe(false);
  });

  it('need six of the dial’s glyphs', () => {
    expect(addressPlace('bZEjK')).toBeNull();
    expect(addressPlace('bbEjKc')).toBeNull();
    expect(addressPlace('AZEjKc')).toBeNull();
  });
});

describe("the calibration, in steps", () => {
  it('gives what it gives at once, no step long', () => {
    const steps = calibrating(undefined, 42, 4000);
    let many = 0;
    for (;;) {
      const s = steps.next();
      if (s.done) {
        expect(s.value).toEqual(calibrate(undefined, 42, 4000));
        break;
      }
      many++;
    }
    expect(many).toBeGreaterThanOrEqual(4);
  });

  it('is done in the background', async () => {
    vi.resetModules();
    vi.useFakeTimers();
    const fresh = await import('../src/lib/galaxy/places.ts');
    expect(fresh.chartReady()).toBe(false);
    fresh.prepareChart(6000);
    vi.advanceTimersByTime(5900);
    expect(fresh.chartReady()).toBe(false);
    // (Its steps are timed on a clock that stands still here: all of them in one go.)
    vi.advanceTimersByTime(200);
    expect(fresh.chartReady()).toBe(true);
    expect(fresh.addressPlace(CHULAK.address)).toEqual(addressPlace(CHULAK.address));
    vi.useRealTimers();
    prepareChart();
    expect(chartReady()).toBe(true);
  });
});

describe("a system's card", () => {
  const cardOf = (id: number, list = systems) => {
    const s = list.find((x) => x.id === id)!;
    const { env, system } = worldOf(s.entry.planet);
    const { kind, rows } = systemCard(s, systemBodies(system, env, s.entry.planet.seed), 1_780_000_000_000);
    return { kind, ...Object.fromEntries(rows.map((r) => [r.label, r.value])) } as Record<string, string>;
  };

  it('says what it is, how far, what it is like', () => {
    const c = cardOf(3);
    expect(c.kind).toBe('A world of the series');
    expect(c.Distance).toMatch(/^1\d,\d00 light years$/);
    expect(c.World).toMatch(/^Forest/);
    expect(c['There now']).toMatch(/^\d\d:\d\d, /);
    expect(c.People).toBeTruthy();
    expect(c.Star ?? c.Stars).toBeTruthy();
    expect(c.Planets).toMatch(/^\d+/);
    expect(cardOf(40).kind).toBe("A player's planet");
    expect(cardOf(60).kind).toBe('A hidden world you found');
  });

  it('is Earth’s own on Earth, with no distance to itself', () => {
    const c = cardOf(1);
    expect(c.kind).toBe('You are here');
    expect(c.Distance).toBeUndefined();
    expect(c.Star).toBe('The Sun');
    expect(c.World).toContain('Cheyenne Mountain');
    expect(systemBodies(SOLAR_SYSTEM, EARTH_ENVIRONMENT, 1).bodies.length).toBeGreaterThan(9);
  });

  it('says why a gate can’t be dialled', () => {
    expect(cardOf(2).Gate).toBe('Gone. Destroyed by Anubis.');
    const blocked = systems.map((s) => ({ ...s, entry: { ...s.entry, kind: 'unreachable' as const } }));
    expect(cardOf(40, blocked).Route).toContain('None from here');
  });

  it('gives distances to three figures', () => {
    expect(lightYears(20.94)).toBe('21 light years');
    expect(lightYears(10_871)).toBe('10,900 light years');
    expect(shortLightYears(301.2)).toBe('301 ly');
  });
});

const INSETS = { top: 8, right: 10, bottom: 8, left: 10 };

describe('the camera over the galaxy', () => {
  it('sees all of it at first, in any box, Earth in front', () => {
    for (const [w, h] of [[360, 225], [1600, 900], [390, 800], [900, 400]] as const) {
      const { camera, center } = homeCamera(w, h, INSETS);
      const view = viewOf(camera, w, h, center);
      for (let k = 0; k < 24; k++) {
        const p = project(view, [44_000 * Math.cos(k), 44_000 * Math.sin(k), 0]);
        expect(p.x).toBeGreaterThan(8);
        expect(p.x).toBeLessThan(w - 8);
        expect(p.y).toBeGreaterThan(6);
        expect(p.y).toBeLessThan(h - 6);
      }
      expect(project(view, systems[0]!.at).y).toBeGreaterThan(project(view, [0, 0, 0]).y);
    }
  });

  it('keeps what is under the pointer there as it nears', () => {
    let camera: MapCamera = { target: [-8000, 3000, 0], yaw: 2.6, pitch: 0.9, distance: 60_000 };
    const pivot = systems.find((s) => s.id === 3)!.at;
    const from = project(viewOf(camera, 800, 500), pivot);
    // (The middle of the picture moves too, as the card opens.)
    for (let i = 1; i <= 20; i++) {
      const center = { x: 400 - i * 3, y: 250 + i };
      camera = { ...camera, distance: camera.distance * 0.8, target: zoomedTarget(camera.target, pivot, 0.8) };
      camera = { ...camera, target: keptUnder(camera, 800, 500, center, pivot, from) };
      const at = project(viewOf(camera, 800, 500, center), pivot);
      expect(Math.hypot(at.x - from.x, at.y - from.y)).toBeLessThan(0.5);
    }
    expect(camera.distance).toBeLessThan(1000);
    expect(apart(camera.target, pivot)).toBeLessThan(camera.distance);
  });

  it('finds the plane under a point, none over the horizon', () => {
    const view = viewOf({ target: [1000, 2000, 0], yaw: 1, pitch: 0.5, distance: 9000 }, 600, 400);
    const at = planeUnder(view, 300, 200)!;
    expect(apart(at, [1000, 2000, 0])).toBeLessThan(1e-6);
    expect(planeUnder(viewOf({ target: [0, 0, 0], yaw: 1, pitch: 0.05, distance: 9000 }, 600, 400), 300, 2)).toBeNull();
  });

  it('never leaves the galaxy, and has its centre in the middle once it is seen whole', () => {
    expect(heldTarget([90_000, 0, 0], 1000, 150_000)[0]).toBeCloseTo(GALAXY_RADIUS, 6);
    expect(heldTarget([20_000, 5000, 3000], 150_000, 150_000)).toEqual([0, 0, 0]);
    expect(heldTarget([-26_000, 100, 60], 5000, 150_000)).toEqual([-26_000, 100, 60]);
  });

  it('nears a system picked till the way there fills the room, and never goes back for it', () => {
    const d = pickDistance(150_000, 10_000, 800, 500, INSETS);
    expect(d).toBeLessThan(80_000);
    const view = viewOf({ target: [0, 0, 0], yaw: 0, pitch: 1.5, distance: d }, 800, 500);
    expect(Math.abs(project(view, [0, 10_000, 0]).x - 400)).toBeLessThan(390);
    expect(pickDistance(3000, 10_000, 800, 500, INSETS)).toBe(3000);
    expect(pickDistance(150_000, 20, 800, 500, INSETS)).toBe(2600);
  });

  const at = (x: number, y: number, show = 1): Shown => ({ x, y, depth: 1, scale: 1, r: 2, show });
  it('picks the nearest to the pointer, what matters first among close ones', () => {
    const shown = [at(100, 100), at(106, 100), at(300, 100), at(100, 104, 0.3)];
    expect(systemUnder(shown, 101, 100, 12, () => false)).toBe(0);
    expect(systemUnder(shown, 101, 100, 12, (i) => i === 1)).toBe(1);
    expect(systemUnder(shown, 200, 100, 12, () => true)).toBe(-1);
  });

  it('goes from system to system by the arrows, the way they point', () => {
    const shown = [at(100, 100), at(160, 110), at(140, 220), at(40, 95), at(130, 100, 0.3)];
    expect(toward(shown, 0, 1, 0)).toBe(1);
    expect(toward(shown, 0, -1, 0)).toBe(3);
    expect(toward(shown, 0, 0, 1)).toBe(2);
    expect(toward(shown, 0, 0, -1)).toBe(-1);
  });

  it('has a scale in round numbers', () => {
    for (const px of [0.0021, 0.013, 0.4, 2.7]) {
      const { ly, width } = scaleBar(px);
      expect(String(ly)).toMatch(/^(0\.)?[125]0*$/);
      expect(width).toBeLessThanOrEqual(92);
      expect(width).toBeGreaterThan(30);
    }
  });
});

describe('the way into a system', () => {
  const from = { camera: { target: [-20_000, 4000, 0] as Vec3, yaw: 3, pitch: 0.9, distance: 30_000 }, center: { x: 300, y: 200 } };
  const to: SystemShot = { camera: { target: [0, 0, 0], yaw: 1.2, pitch: 0.42, distance: 12 }, center: { x: 340, y: 230 }, truth: 0, now: 0 };
  const place = systems.find((s) => s.id === 3)!.at;

  it('starts at the galaxy as it was seen and ends at the system’s map as it opens', () => {
    const a = diveAt(0, from, place, to);
    expect(a.galaxy).toEqual(from.camera);
    expect(a.center).toEqual(from.center);
    expect([a.galaxyShow, a.star, a.appear, a.sky, a.mark, a.markShow]).toEqual([1, 0, 0, 0, 0, 1]);
    const b = diveAt(1, from, place, to);
    expect(b.system.yaw).toBeCloseTo(to.camera.yaw, 9);
    expect(b.system.pitch).toBeCloseTo(to.camera.pitch, 9);
    expect(b.system.distance).toBeCloseTo(to.camera.distance, 9);
    expect(b.center).toEqual(to.center);
    expect([b.galaxyShow, b.star, b.appear, b.sky, b.markShow]).toEqual([0, 1, 1, 1, 0]);
  });

  it('only ever nears, in no jump, the system’s star there before its mark goes', () => {
    const off = (d: ReturnType<typeof diveAt>) => {
      const p = project(viewOf(d.galaxy, 600, 400, d.center), place);
      return Math.hypot(p.x - d.center.x, p.y - d.center.y);
    };
    let last = diveAt(0, from, place, to);
    const first = off(last);
    for (let u = 0.01; u <= 1.0001; u += 0.01) {
      const d = diveAt(u, from, place, to);
      expect(d.galaxy.distance).toBeLessThanOrEqual(last.galaxy.distance);
      expect(d.system.distance).toBeLessThanOrEqual(last.system.distance);
      expect(Math.log2(last.galaxy.distance / d.galaxy.distance)).toBeLessThan(0.45);
      expect(Math.log2(last.system.distance / d.system.distance)).toBeLessThan(0.3);
      if (d.markShow < 1) expect(d.star).toBe(1);
      // What it falls to hardly strays from the middle more than it was, as the view turns.
      expect(off(d)).toBeLessThan(first * 1.12);
      last = d;
    }
  });
});

describe('the galaxy’s stars', () => {
  it('are where the gate system has the galaxy’s mass, in no order', () => {
    const many = 6000;
    const cloud = starCloud(many);
    expect(cloud).toHaveLength(many * 8);
    const places = Array.from({ length: many }, (_, i) => [cloud[i * 8]!, cloud[i * 8 + 1]!, cloud[i * 8 + 2]!] as const);
    expect(places.every((p) => p.every(Number.isFinite) && Math.hypot(p[0], p[1]) < GALAXY_RADIUS * 1.05)).toBe(true);
    const inside = (list: typeof places) => list.filter((p) => Math.hypot(p[0], p[1]) < 15_000).length / list.length;
    expect(inside(places)).toBeGreaterThan(0.4);
    expect(inside(places)).toBeLessThan(0.75);
    expect(Math.abs(inside(places.slice(0, 1500)) - inside(places.slice(1500)))).toBeLessThan(0.06);
    // More of them on the arms than between.
    const out = places.filter((p) => Math.hypot(p[0], p[1]) > 12_000);
    const mean = out.reduce((sum, p) => sum + starsAt([p[0], p[1], 0]) / starsAt([-p[1] * Math.SQRT1_2 + p[0] * Math.SQRT1_2, p[0] * Math.SQRT1_2 + p[1] * Math.SQRT1_2, 0]), 0) / out.length;
    expect(mean).toBeGreaterThan(1.2);
  });

  it('near the camera come and go gently as it falls', () => {
    expect(boxesAt(60_000)).toEqual([]);
    let last = new Map<number, number>();
    for (let d = 2000; d > 0.4; d *= 0.97) {
      const now = new Map(boxesAt(d).map((b) => [b.level, b.show]));
      expect(now.size).toBeGreaterThanOrEqual(3);
      if (last.size) for (const level of new Set([...now.keys(), ...last.keys()])) expect(Math.abs((now.get(level) ?? 0) - (last.get(level) ?? 0))).toBeLessThan(0.05);
      last = now;
    }
  });
});
