// Smoke and steam rising from the land (lib/plumes.ts), hot springs (lib/springs.ts), where the scene puts them among
// its land's shapes (lib/scene.ts, lib/mount.ts), and their passes on the graphics card (lib/glGround.ts). How they look
// is seen in the scene viewer and on web/land.html.
import { biomeColors, seededWorld, type Biome, type Environment, type Rgb } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { billowsAlong, passBox } from '../src/lib/glGround.ts';
import { buildMount } from '../src/lib/mount.ts';
import { PLUME_POINTS, plumeBend, plumeBox, plumeHeight, plumeOf, plumePath, rangeVeil, type PlumeScene } from '../src/lib/plumes.ts';
import { buildScene } from '../src/lib/scene.ts';
import { springBox, springLook } from '../src/lib/springs.ts';
import { ACROSS } from '../src/lib/skyProjection.ts';
import type { PlumeSource } from '../src/lib/terrain.ts';

const WHITE: Rgb = { r: 255, g: 255, b: 255 };
const GREY: Rgb = { r: 180, g: 180, b: 190 };
const box = { width: 1920, height: 1080, viewportWidth: 1920, viewportHeight: 1080 };
const world = (biome: Biome, seed: number, patch: Partial<Environment> = {}): Environment => ({ biome, detail: 1, mount: 'ramp', ...seededWorld(seed, biome), ...patch });
const scene = (env: Environment, seed: number) => buildScene({ seed, environment: env, colors: { ...biomeColors(env, seed), sky: 'blue' }, ...box, temperature: 15 });

const volcano: PlumeSource = { kind: 'ash', x: 960, y: 400, w: 20, range: 0, distance: 30, perKm: 1000 / 30, power: 0.4, seed: 1234 };
const spring: PlumeSource = { kind: 'steam', x: 700, y: 700, w: 30, range: 1, distance: 0.5, perKm: 2000, power: 0.5, seed: 99 };
const calm: PlumeScene = {
  weather: { wind: 0, ash: 0, rain: 0, snow: 0, temperature: 10 },
  wind: [1, 0],
  vw: 1920,
  across: ACROSS,
  sun: [0.5, 0.5, 0.3],
  sunShows: 1,
  night: 0,
  cloud: { lit: WHITE, body: { r: 220, g: 220, b: 225 }, shade: GREY },
  light: WHITE,
  haze: { r: 170, g: 190, b: 220 },
  aerial: 0.3,
  air: [0.7, 0.1],
  lava: { r: 255, g: 120, b: 40 },
};
const windy: PlumeScene = { ...calm, weather: { ...calm.weather, wind: 1 } };
const top = (points: number[]) => ({ x: points[points.length - 4]!, y: points[points.length - 3]! });

describe('a plume', () => {
  it('rises as high as it blows hard: a spring some metres, a volcano a kilometre or more, an eruption many', () => {
    expect(plumeHeight('steam', 1)).toBeLessThan(0.1);
    expect(plumeHeight('steam', 0)).toBeGreaterThan(0.005);
    expect(plumeHeight('ash', 0)).toBeGreaterThanOrEqual(0.8);
    expect(plumeHeight('ash', 1)).toBeGreaterThan(8);
    expect(plumeHeight('ash', 0.4, 0.5)).toBeGreaterThan(plumeHeight('ash', 0.4));
  });

  it('is bent over by the wind, less the harder it blows itself', () => {
    expect(plumeBend(1, 0.4)).toBeGreaterThan(plumeBend(0, 0.4));
    expect(plumeBend(0.5, 1)).toBeLessThan(plumeBend(0.5, 0.1));
    for (const w of [0, 0.5, 1]) for (const p of [0, 0.5, 1]) expect(plumeBend(w, p)).toBeGreaterThan(0), expect(plumeBend(w, p)).toBeLessThan(1);
  });

  it('rises from its vent, widening as it goes, its points in order', () => {
    const points = plumePath(100, 500, 6, 200, 120, 0.5, 0, 7);
    expect(points).toHaveLength(PLUME_POINTS * 4);
    expect(points.slice(0, 4)).toEqual([100, 500, 6, 0]);
    expect(points[points.length - 1]).toBe(1);
    for (let i = 4; i < points.length; i += 4) {
      expect(points[i + 1]!).toBeLessThan(points[i - 3]!);
      expect(points[i + 2]!).toBeGreaterThan(points[i - 2]!);
    }
    // Its billows read along it in its own half widths: in order from its foot.
    const b = billowsAlong(points);
    expect(b).toHaveLength(PLUME_POINTS);
    expect(b[0]).toBe(0);
    for (let i = 1; i < b.length; i++) expect(b[i]!).toBeGreaterThan(b[i - 1]!);
  });

  it('leans downwind and lies lower in a wind; stands up in calm air', () => {
    const still = plumeOf(volcano, calm)!;
    const blown = plumeOf(volcano, windy)!;
    const against = plumeOf(volcano, { ...windy, wind: [-1, 0] })!;
    expect(Math.abs(top(still.points).x - volcano.x)).toBeLessThan(Math.abs(top(blown.points).x - volcano.x));
    // The wind towards the view's right blows it right; the other way, left.
    expect(top(blown.points).x).toBeGreaterThan(volcano.x);
    expect(top(against.points).x).toBeLessThan(volcano.x);
    expect(volcano.y - top(blown.points).y).toBeLessThan(volcano.y - top(still.points).y);
    // A wind along the line of sight hardly moves it across the screen.
    const along = plumeOf(volcano, { ...windy, wind: [0, 1] })!;
    expect(Math.abs(top(along.points).x - volcano.x)).toBeLessThan(Math.abs(top(blown.points).x - volcano.x) * 0.3);
  });

  it('is as tall on the screen as its range is near, and its billows move', () => {
    const near = plumeOf({ ...volcano, perKm: 100 }, calm)!;
    const far = plumeOf(volcano, calm)!;
    expect(volcano.y - top(near.points).y).toBeGreaterThan(volcano.y - top(far.points).y);
    expect(far.speed).toBeGreaterThan(0);
  });

  it('is veiled by the air before its range as its range is, and its foot lit by the crater at night', () => {
    expect(rangeVeil(0.3, 0.7)).toBeCloseTo(Math.min(0.9, 1 - Math.pow(0.7, 0.3 + 2.8)), 6);
    const hazeB = calm.haze.b / 255;
    const far = plumeOf(volcano, calm)!;
    const near = plumeOf({ ...volcano, range: 1 }, calm)!;
    expect(Math.abs(far.body[2] - hazeB)).toBeLessThan(Math.abs(near.body[2] - hazeB));
    const night = plumeOf(volcano, { ...calm, night: 1 })!;
    expect(night.glow[3]).toBeGreaterThan(plumeOf(volcano, calm)!.glow[3] * 3);
    expect(plumeOf(spring, { ...calm, night: 1 })!.glow[3]).toBe(0);
  });

  it('is darker the harder the volcano blows, ash rather than gas', () => {
    const lum = (c: [number, number, number]) => c[0] + c[1] + c[2];
    expect(lum(plumeOf({ ...volcano, power: 0.95 }, calm)!.body)).toBeLessThan(lum(plumeOf({ ...volcano, power: 0.1 }, calm)!.body));
  });

  it('of steam shows in the cold, hardly in a hot dry noon', () => {
    const cold = plumeOf(spring, { ...calm, weather: { ...calm.weather, temperature: -5 } })!;
    const hot = plumeOf(spring, { ...calm, weather: { ...calm.weather, temperature: 35 } })!;
    expect(cold.steam).toBe(true);
    expect(cold.opacity).toBeGreaterThan(hot.opacity * 2);
  });

  it('is drawn within its box: its line, its widths and its ragged edge', () => {
    const p = plumeOf(volcano, windy)!;
    const b = plumeBox(p.points)!;
    for (let i = 0; i < p.points.length; i += 4) {
      const r = p.points[i + 2]! * 1.75;
      expect(p.points[i]! - r).toBeGreaterThanOrEqual(b.x);
      expect(p.points[i]! + r).toBeLessThanOrEqual(b.x + b.w);
      expect(p.points[i + 1]! - r).toBeGreaterThanOrEqual(b.y);
    }
    expect(passBox({ kind: 'plume', ...p }, 1920, 1080)).not.toBeNull();
    expect(passBox({ kind: 'plume', ...p, opacity: 0 }, 1920, 1080)).toBeNull();
  });
});

describe('a hot spring', () => {
  const site = { x: 500, y: 800, rx: 60, ry: 6, seed: 3 };
  it('has its mats where life can live, its minerals where none can, in the light of the hour', () => {
    const living = springLook(site, true, WHITE, GREY);
    const dead = springLook(site, false, WHITE, GREY);
    expect(living.bands).toHaveLength(3);
    expect(living.bands).not.toEqual(dead.bands);
    const dark = springLook(site, true, { r: 40, g: 40, b: 60 }, GREY);
    expect(dark.deep[0] + dark.deep[1] + dark.deep[2]).toBeLessThan(living.deep[0] + living.deep[1] + living.deep[2]);
    expect(living.sky).toEqual([180 / 255, 180 / 255, 190 / 255]);
  });

  it('is drawn within its box, crust and runoff round it', () => {
    const b = springBox(site);
    expect(b.x).toBeLessThan(site.x - 2 * site.rx);
    expect(b.y + b.h).toBeGreaterThan(site.y + 2 * site.ry);
    expect(passBox({ kind: 'spring', ...springLook(site, true, WHITE, GREY) }, 1920, 1080)).not.toBeNull();
  });
});

describe('where the scene puts them', () => {
  it('draws a volcano’s smoke after its own range, before the nearer ones; no ash particles at its foot', () => {
    for (const seed of [7, 4242, 12487]) {
      const g = scene(world('volcanic', seed), seed);
      const smoke = g.plumes.filter((p) => p.source.kind === 'ash');
      expect(smoke.length, `seed ${seed}`).toBeGreaterThan(0);
      for (const p of smoke) {
        expect(p.layer).toBe('far');
        expect(p.at).toBeGreaterThan(0);
        expect(p.at).toBeLessThanOrEqual(g.far.length);
      }
    }
  });

  it('lays hot springs on a geothermal world’s ground, steam over some, the geysers’ columns', () => {
    for (const seed of [7, 4242]) {
      const g = scene(world('geothermal', seed, { variant: 'geysers' }), seed);
      expect(g.springs.length).toBeGreaterThan(0);
      for (const s of g.springs) expect(s.at).toBeLessThanOrEqual(g.details.length);
      const steam = g.plumes.filter((p) => p.layer === 'details');
      expect(steam.length).toBeGreaterThan(g.springs.length / 3);
      for (const p of steam) expect(p.source.kind).toBe('steam');
      // No pool drawn as shapes any more.
      expect(g.details.some((s) => s.fill === 'water')).toBe(false);
    }
  });

  it('steams from the vents round the gate on land, never under water', () => {
    const gate = { cx: 960, top: 54, size: 650 };
    const withVents = (biome: Biome) => [...Array(40).keys()].map((seed) => buildMount({ seed, environment: world(biome, seed), gate, ...box })).filter((m) => m.plumes.length > 0);
    expect(withVents('geothermal').length).toBeGreaterThan(0);
    for (const m of withVents('geothermal')) for (const p of m.plumes) expect(p.kind).toBe('steam');
    expect(withVents('undersea')).toEqual([]);
  });

  it('lays hot springs on the ground round the gate in place of its plain pools, under what stands there, steam over some', () => {
    const gate = { cx: 960, top: 54, size: 650 };
    for (const seed of [7, 4242, 12487]) {
      for (const mount of ['ramp', 'buried'] as const) {
        const env = { ...world('geothermal', seed), mount };
        const m = buildMount({ seed, environment: env, gate, ...box });
        expect(m.springs.length, `seed ${seed} ${mount}`).toBeGreaterThan(0);
        // No pool drawn as a shape any more (they were the only water on this ground).
        expect(m.shapes.some((s) => s.fill === 'water')).toBe(false);
        for (const sp of m.springs) {
          // Laid among the shapes, with something standing after it (stones, grass).
          expect(sp.at).toBeGreaterThanOrEqual(0);
          expect(sp.at).toBeLessThan(m.shapes.length);
          expect(sp.site.rx).toBeGreaterThan(sp.site.ry);
        }
        expect(m.plumes.filter((p) => p.kind === 'steam').length).toBeGreaterThanOrEqual(Math.ceil(m.springs.length / 3));
      }
    }
    // Other worlds have none.
    expect(buildMount({ seed: 7, environment: world('forest', 7), gate, ...box }).springs).toEqual([]);
  });
});
