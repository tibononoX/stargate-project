// The land behind the gate (lib/terrain.ts): ranges in depth, landforms by biome and bedrock, zones by height from
// the climate, faces lit by where the sun is, textures that tile.
import { ATMOSPHERE_PRESETS, BIOMES, ROCKS, seededWorld, surfaceTemperature, type Biome, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { pathBounds } from '../src/lib/bounds.ts';
import { buildTerrain, extremes, faceLight, groundEdge, heightLines, pairFaceLight, textureTile, type Terrain } from '../src/lib/terrain.ts';

const world = (biome: Biome, seed: number, patch: Partial<Environment> = {}): Environment => ({ biome, detail: 1, mount: 'ramp', ...seededWorld(seed, biome), ...patch });
const land = (env: Environment, seed: number, viewportWidth = 1920): Terrain =>
  buildTerrain({ seed, environment: env, width: Math.max(1920, viewportWidth), height: 1080, viewportWidth, temperature: surfaceTemperature(env) });
const top = (skyline: [number, number][]) => Math.min(...skyline.map(([, y]) => y));
const SEEDS = [1, 2, 3, 7, 42, 4242, 12487];

describe('the land behind the gate', () => {
  it('is the same for the same planet, different for another seed', () => {
    const env = world('forest', 4242);
    expect(land(env, 4242)).toEqual(land(env, 4242));
    expect(land(env, 4243).far).not.toEqual(land(env, 4242).far);
  });

  it('draws every biome on every rock with no broken numbers, at any width', () => {
    // (Plain checks, every one of them, the first wrong kept: an expect for each shape was most of the time.)
    const wrong: string[] = [];
    for (const biome of BIOMES) {
      for (const rock of ROCKS) {
        for (const seed of SEEDS) {
          for (const width of [360, 1280, 1920]) {
            const t = land(world(biome, seed, { rock }), seed, width);
            const all = [...t.far, ...t.near].map((s) => s.d + (s.clip ?? '') + (s.texture?.d ?? '')).join('');
            if (/NaN|Infinity|undefined/.test(all)) wrong.push(`${biome} ${rock} ${seed} ${width}: ${/.{0,40}(NaN|Infinity|undefined).{0,40}/.exec(all)![0]}`);
            for (const s of [...t.far, ...t.near]) {
              for (const slot of [s.fill, s.stroke, s.texture?.fill]) {
                if (slot && /^r\d/.test(slot) && t.palette[slot as keyof typeof t.palette] === undefined) wrong.push(`${biome}: ${slot} not in the palette`);
              }
            }
          }
        }
      }
    }
    expect(wrong.slice(0, 5)).toEqual([]);
  }, 120_000);

  it('stands each range higher than the one in front of it, so it shows over it', () => {
    for (const biome of BIOMES) {
      for (const seed of SEEDS) {
        const ranges = land(world(biome, seed), seed).ranges.filter((r) => r.form !== 'isles' && r.form !== 'headland');
        for (let i = 1; i < ranges.length; i++) expect(top(ranges[i - 1]!.skyline), `${biome} ${seed}`).toBeLessThan(top(ranges[i]!.skyline));
        // Farther ranges are farther away, and more air veils them.
        for (let i = 1; i < ranges.length; i++) expect(ranges[i - 1]!.distance, `${biome} ${seed}`).toBeGreaterThan(ranges[i]!.distance);
      }
    }
  });

  it('hides every range\'s foot behind the near ground (an island\'s in the sea)', () => {
    for (const biome of BIOMES) {
      for (const seed of SEEDS) {
        const t = land(world(biome, seed), seed);
        const edge = (Math.max(...groundEdge(seed, 1920).map((p) => p.y)) / 100) * 1080;
        for (const r of t.ranges) {
          const foot = pathBounds(r.shapes[0]!.d)!;
          if (r.form === 'isles' || r.form === 'headland') expect(foot.y + foot.h, `${biome} ${seed}`).toBeLessThanOrEqual(t.horizon + 4);
          else expect(foot.y + foot.h, `${biome} ${seed}`).toBeGreaterThan(edge);
        }
      }
    }
  });

  it('shapes the land from the biome and the bedrock: mesas of sandstone, domes of granite, towers of limestone, a volcano on volcanic worlds', () => {
    const forms = (biome: Biome, rock: Environment['rock']) => SEEDS.flatMap((seed) => land(world(biome, seed, { rock }), seed).ranges.map((r) => r.form));
    expect(forms('desert', 'sandstone')).toContain('mesa');
    expect(forms('savanna', 'granite')).toContain('domes');
    expect(forms('jungle', 'limestone')).toContain('karst');
    for (const seed of SEEDS) expect(land(world('volcanic', seed), seed).ranges[0]!.form).toBe('volcano');
    expect(forms('desert', 'sandstone')).toContain('dunes');
    expect(forms('ice', undefined)).toContain('icecap');
    // An airless rocky world shows craters on some seeds; a beach, its sea and islands only.
    expect(SEEDS.some((seed) => land(world('rocky', seed, { atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere }), seed).ranges.some((r) => r.form === 'craters'))).toBe(true);
    for (const seed of SEEDS) expect(land(world('beach', seed), seed).near).toEqual([]);
  });

  it('smokes and glows on a live volcano only', () => {
    for (const seed of SEEDS) {
      const t = land(world('volcanic', seed), seed);
      const smoke = t.plumes.filter((p) => p.kind === 'ash');
      expect(smoke.length).toBeGreaterThan(0);
      expect(t.far.some((s) => s.fill === 'lava' && s.night)).toBe(true);
      // Each from its crater, on its range, its scale that range's.
      for (const p of smoke) {
        const range = t.ranges[p.range]!;
        expect(range.form).toBe('volcano');
        expect(p.distance).toBe(range.distance);
        expect(p.perKm).toBeGreaterThan(0);
        expect(p.power).toBeGreaterThanOrEqual(0);
        expect(p.power).toBeLessThanOrEqual(1);
        const top = Math.min(...range.skyline.map(([, y]) => y));
        expect(p.y).toBeGreaterThanOrEqual(top - 1);
      }
      // No glow of its own in the air over the crater (the smoke takes the crater's light, lib/plumes.ts).
      expect(t.ranges[smoke[0]!.range]!.shapes.some((x) => x.halo)).toBe(false);
    }
    const dormant = SEEDS.map((seed) => land(world('jungle', seed, { rock: 'basalt' }), seed)).filter((t) => t.ranges.some((r) => r.form === 'volcano'));
    expect(dormant.length).toBeGreaterThan(0);
    for (const t of dormant) expect(t.plumes).toEqual([]);
  });

  it('steams over hot springs and geysers, nearer than the far land', () => {
    for (const seed of SEEDS) {
      const t = land(world('geothermal', seed), seed);
      const steam = t.plumes.filter((p) => p.kind === 'steam');
      expect(steam.length).toBeGreaterThan(0);
      for (const p of steam) expect(t.ranges[p.range]!.place).not.toBe('far');
    }
  });

  it('keeps each zone and its faces inside the range they cover', () => {
    for (const seed of SEEDS) {
      for (const r of land(world('taiga', seed), seed).ranges) {
        const body = r.shapes[0]!.d;
        const bands = r.shapes.filter((s) => s.clip === body).map((s) => s.d);
        for (const s of r.shapes.slice(1)) if (s.clip && s.clip !== body) expect(bands, `seed ${seed}`).toContain(s.clip);
      }
    }
  });
});

describe('zones by height', () => {
  it('puts the snow line and the tree line where the climate does', () => {
    const temperate = heightLines(world('forest', 1, { day: { minutes: 60, offset: 0, latitude: 46 } }), 11);
    expect(temperate.tree).toBeGreaterThan(1.4);
    expect(temperate.tree).toBeLessThan(2.3);
    expect(temperate.snow).toBeGreaterThan(temperate.tree + 0.8);
    expect(temperate.snow).toBeLessThan(4.2);
    expect(heightLines(world('desert', 1, { day: { minutes: 60, offset: 0, latitude: 25 } }), 34).snow).toBeGreaterThan(5.5);
    expect(heightLines(world('ice', 1), -25).snow).toBe(0);
    expect(heightLines(world('tundra', 1, { day: { minutes: 60, offset: 0, latitude: 65 } }), -8).tree).toBe(0);
    // No snow without water in the air.
    expect(heightLines(world('rocky', 1, { atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere }), -40).snow).toBe(Infinity);
  });

  it('whitens a temperate world\'s high peaks, never a hot desert\'s; covers an ice world', () => {
    const snowy = (biome: Biome, hot = false) =>
      SEEDS.filter((seed) => !hot || surfaceTemperature(world(biome, seed)) > 20).some((seed) => land(world(biome, seed), seed).ranges.some((r) => r.zones.some((z) => z.cover === 'snow')));
    expect(snowy('taiga')).toBe(true);
    expect(snowy('desert', true)).toBe(false);
    for (const seed of SEEDS) for (const r of land(world('ice', seed, { variant: 'glacier' }), seed).ranges) expect(r.zones[0]!.cover).toBe('snow');
  });

  it('grows forests on the slopes of forest worlds, bare rock up high', () => {
    for (const seed of SEEDS) {
      const ranges = land(world('forest', seed, { variant: 'mixed' }), seed).ranges;
      expect(ranges.at(-1)!.zones[0]!.cover).toBe('forest');
      for (const r of ranges.filter((x) => x.form === 'alpine')) expect(r.zones.map((z) => z.cover)).toContain('rock');
    }
  });
});

describe('the light on the land', () => {
  const sun = (altitude: number, across: number, ahead: number) => ({ altitude, across, ahead });

  it('lights every face alike with the sun gone or hidden', () => {
    expect(faceLight(sun(-10, 0.5, 0.5), 0, 40)).toEqual({ a: 1, b: 1 });
    expect(faceLight(sun(30, 0.5, 0.5), 1, 40)).toEqual({ a: 1, b: 1 });
  });

  it('lights the side towards a low sun, shades the other', () => {
    const left = faceLight(sun(5, -0.9, 0.3), 0, 40);
    expect(left.a).toBeGreaterThan(1);
    expect(left.b).toBeLessThan(0.7);
    const right = faceLight(sun(5, 0.9, 0.3), 0, 40);
    expect(right.b).toBeGreaterThan(right.a);
  });

  it('backlights steep ranges with the sun ahead, and lights gentle land almost as flat ground', () => {
    const steep = faceLight(sun(45, 0.1, 0.7), 0, 45);
    expect(steep.a).toBeLessThan(0.9);
    expect(steep.b).toBeLessThan(0.95);
    const gentle = faceLight(sun(45, 0.1, 0.7), 0, 6);
    expect(Math.abs(gentle.a - 1)).toBeLessThan(0.12);
    expect(Math.abs(gentle.b - 1)).toBeLessThan(0.12);
  });

  it("lights each face by a close pair's two suns, each by its share and in its colour: shade from one, light from the other", () => {
    // A white sun low on the left, a red one as bright low on the right.
    const white = { body: sun(5, -0.9, 0.3), hidden: 0 };
    const red = { body: sun(5, 0.9, 0.3), hidden: 0 };
    const light = { first: [1, 1, 1], second: [1, 0.4, 0.2] };
    const both = pairFaceLight(white, { ...red, light }, 40);
    const alone = faceLight(white.body, 0, 40);
    // The face turned from the white sun is lit by the red one: brighter than in the white one's shade, and redder.
    expect(both.b[0]).toBeGreaterThan(alone.b);
    expect(both.b[0]).toBeGreaterThan(both.b[2]);
    // The face towards the white sun is in the red one's shade: bluer than the one sun alone would leave it.
    expect(both.a[2]).toBeGreaterThan(both.a[0]);
    // A second sun giving no light (set, or hidden) changes nothing; none, the one sun's light on every channel.
    const dark = pairFaceLight(white, { ...red, light: { first: [1, 1, 1], second: [0, 0, 0] } }, 40);
    expect(dark.a[0]).toBeCloseTo(alone.a, 9);
    expect(dark.b[2]).toBeCloseTo(alone.b, 9);
    expect(pairFaceLight(white, null, 40)).toEqual({ a: [alone.a, alone.a, alone.a], b: [alone.b, alone.b, alone.b] });
  });
});

describe('the parts', () => {
  it('finds peaks and cols, alternating, each standing out enough', () => {
    const ys = [50, 40, 30, 45, 60, 58, 61, 20, 25, 70];
    const ex = extremes(ys, 8);
    for (let i = 1; i < ex.length; i++) expect(ex[i]!.peak).not.toBe(ex[i - 1]!.peak);
    expect(ex.filter((e) => e.peak).map((e) => e.i)).toEqual([2, 7]);
    expect(ex.filter((e) => !e.peak).map((e) => e.i)).toContain(6);
  });

  it('tiles textures without a seam, none on snow', () => {
    expect(textureTile('snow', null, 8, () => 0.5)).toBeNull();
    for (const cover of ['forest', 'grass', 'rock', 'soil'] as const) {
      let n = 0;
      const random = () => ((n = (n * 9301 + 49297) % 233280) / 233280);
      const tile = textureTile(cover, 'round', 8, random)!;
      expect(tile.d).not.toMatch(/NaN/);
      // Whatever crosses an edge is drawn again across the opposite one: a canopy's crowns cross every edge.
      const b = pathBounds(tile.d)!;
      expect(b.x).toBeGreaterThan(-3 * 8 * 1.6);
      expect(b.x + b.w).toBeLessThan(tile.w + 3 * 8 * 1.6);
      if (cover === 'forest') {
        expect(b.x).toBeLessThan(0);
        expect(b.x + b.w).toBeGreaterThan(tile.w);
      }
    }
  });

  it('keeps the near ground\'s edge where the old one was, lower on narrow screens', () => {
    for (const seed of SEEDS) {
      for (const p of groundEdge(seed, 1920)) {
        expect(p.y).toBeGreaterThan(51.5);
        expect(p.y).toBeLessThan(53.5);
      }
      expect(groundEdge(seed, 360)[0]!.y).toBeCloseTo((groundEdge(seed, 1920)[0]!.y * 360) / 638, 5);
    }
  });
});

describe('variants of the land', () => {
  it('runs lava down a lava world\'s slopes and across its ground, smoking volcanoes behind', () => {
    for (const seed of SEEDS) {
      const t = land(world('volcanic', seed, { variant: 'lava' }), seed);
      expect(t.near.some((s) => s.fill === 'lava'), `seed ${seed}`).toBe(true);
      expect(t.plumes.some((p) => p.kind === 'ash')).toBe(true);
    }
  });

  it('covers the land in snow in winter, its forests dark on it', () => {
    for (const seed of SEEDS) {
      for (const r of land(world('forest', seed, { variant: 'winter' }), seed).ranges) expect(r.zones.at(-1)!.cover).toBe('snow');
    }
  });

  it('mirrors the sky and the far mountains in a flooded salt flat', () => {
    const t = land(world('saltflat', 4242, { variant: 'mirror' }), 4242);
    expect(t.ranges.filter((r) => r.form === 'flats').every((r) => r.shapes.some((s) => s.fill === 'sky'))).toBe(true);
  });

  it('builds nothing: no pyramids or terraces, those are for a layer of their own', () => {
    for (const biome of BIOMES) for (const seed of SEEDS) for (const r of land(world(biome, seed), seed).ranges) expect(r).not.toHaveProperty('landmark');
  });
});

describe("the land by the planet's gravity", () => {
  it('raises the far mountains under a low gravity and lowers them under a high one (where nearer ranges let them)', () => {
    const far = (t: Terrain) => t.ranges.find((r) => r.place === 'far')!;
    let light = 0;
    let heavy = 0;
    for (const seed of SEEDS) {
      const env = world('rocky', seed);
      const at = (gravity: number) => far(buildTerrain({ seed, environment: env, width: 1920, height: 1080, viewportWidth: 1920, temperature: surfaceTemperature(env), gravity }));
      const earth = at(1);
      // (A far range is never lower than one in front of it, which can hold it up: on the average.)
      expect(at(0.3).elevation).toBeGreaterThanOrEqual(earth.elevation);
      expect(at(2.5).elevation).toBeLessThanOrEqual(earth.elevation * 1.01);
      expect(top(at(0.3).skyline)).toBeLessThanOrEqual(top(earth.skyline));
      light += at(0.3).elevation / earth.elevation / SEEDS.length;
      heavy += at(2.5).elevation / earth.elevation / SEEDS.length;
      // Within limits: a world lighter still raises them no more.
      expect(at(0.05).elevation).toBeCloseTo(at(0.3).elevation, 6);
    }
    expect(light).toBeGreaterThan(1.15);
    expect(heavy).toBeLessThan(0.95);
  });
});

