// The alien worlds' flora, the fireflies' species, the shrubs and the grass along the gate: they draw,
// they glow where they should, and they differ from planet to planet.
import { ALIEN_BIOMES, ATMOSPHERE_PRESETS, biomeColors, deriveEnvironment, seededRandom, seededWorld, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { frond, lanternStalk, mushroom, pitcher, prototaxites } from '../src/lib/alien.ts';
import { fireflies, lifeFor, speciesOf } from '../src/lib/fireflies.ts';
import { buildMount, grassLine } from '../src/lib/mount.ts';
import { buildScene, type Particle } from '../src/lib/scene.ts';
import { glowSteps } from '../src/lib/glowSteps.ts';
import { shrub } from '../src/lib/shapes.ts';

// A forest's world (the seed's own world is whatever its stars make it: these tests want a living one).
const base: Environment = { ...deriveEnvironment(4242), ...seededWorld(4242, 'forest'), biome: 'forest', sky: 'atmosphere' };
const box = { width: 1920, height: 1080, viewportWidth: 1920, viewportHeight: 1080 };
const scene = (env: Environment, seed = 7) => buildScene({ seed, environment: env, colors: { ...biomeColors(env, seed), sky: 'blue' }, ...box, temperature: 15 });
const heightOf = (d: string) => {
  const ys = [...d.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((m) => Number(m[2]));
  return Math.max(...ys) - Math.min(...ys);
};

describe('the alien worlds in the landscape', () => {
  it('each draws its own things, some of them glowing (faint by day: .scene-lum)', () => {
    for (const biome of ALIEN_BIOMES) {
      const s = scene({ ...base, biome, detail: 1 });
      expect(s.details.length, biome).toBeGreaterThan(5);
      expect(s.details.filter((sh) => sh.className?.startsWith('scene-lum')).length, biome).toBeGreaterThan(1);
      const m = buildMount({ seed: 7, environment: { ...base, biome, detail: 1 }, gate: { cx: 960, top: 54, size: 650 }, ...box });
      expect(m.shapes.some((sh) => sh.className?.startsWith('scene-lum')), biome).toBe(true);
    }
  });

  it('glows in a hue its seed picks', () => {
    const hues = new Set(Array.from({ length: 30 }, (_, seed) => scene({ ...base, biome: 'fungal' }, seed).lum.foxfire));
    expect(hues.size).toBeGreaterThan(1);
    expect(scene({ ...base, biome: 'forest' }).lum).toEqual({});
  });

  it('has no giant mushrooms: the tall things of a fungal forest are Prototaxites columns, mushrooms keep their size', () => {
    const r = seededRandom(1, 1);
    const column = prototaxites(0, 0, 200, r);
    expect(heightOf(column.body)).toBeGreaterThan(190);
    // A column is many times taller than it is wide.
    const xs = [...column.body.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((m) => Number(m[1]));
    expect(200 / (Math.max(...xs) - Math.min(...xs))).toBeGreaterThan(3);
    expect(column.glow.length).toBeGreaterThan(0);
    expect(mushroom(0, 0, 40, r, 'dome').glow.length).toBeGreaterThan(0);
  });

  it('draws fronds in three forms, lanterns with glowing fruit of a sane size, pitchers with a glowing lip', () => {
    const r = seededRandom(2, 2);
    const pen = frond(0, 0, 200, r, 0, 1, 'pen');
    const tuft = frond(0, 0, 200, r, 0, 1, 'tuft');
    expect(tuft.body.match(/M/g)!.length).toBeGreaterThan(pen.body.match(/M/g)!.length);
    expect(pen.polyps.length).toBeGreaterThan(0);
    // A fruit never grows with a giant stalk past a hand or two.
    const tall = lanternStalk(0, 0, 1200, seededRandom(3, 3));
    for (const drop of tall.shade.split('M').filter(Boolean)) expect(heightOf(`M${drop}`)).toBeLessThan(60);
    expect(pitcher(0, 0, 100, r).glow.match(/M/g)).toHaveLength(2); // a ring: outer and inner edge
  });
});

describe('when glowing flora lights up', () => {
  it('each plant at a step of its own, the glows of a step merged into one path', () => {
    const shapes = glowSteps(Array.from({ length: 40 }, (_, i) => `M${i},0h1`), { fill: 'foxfire' }, seededRandom(3, 3));
    expect(new Set(shapes.map((s) => s.className)).size).toBeGreaterThan(5);
    for (const s of shapes) expect(s.className).toMatch(/^scene-lum scene-lum-[0-7]$/);
    expect(shapes.reduce((n, s) => n + s.d.split('M').length - 1, 0)).toBe(40);
    // In the scene: several steps, and the layout itself unchanged by them (their own random stream).
    const fungal = scene({ ...base, biome: 'fungal', detail: 1 });
    expect(new Set(fungal.details.filter((s) => s.className?.startsWith('scene-lum')).map((s) => s.className)).size).toBeGreaterThan(4);
    expect(fungal.details.filter((s) => !s.className?.startsWith('scene-lum')).length).toBeGreaterThan(5);
  });
});

describe('fireflies', () => {
  const area = { horizon: 400, groundDepth: 500, visible: 1920, k: 1, extra: 10 };
  const placed = (n: number): Particle[] => Array.from({ length: n }, (_, i) => ({ kind: 'firefly', x: i * 50, y: 400 + (i % 10) * 40, size: 2.5, duration: 8, delay: -i, drift: 10 }));

  it('many planets have none; the others one to three species of their own, alien worlds kinds of their own', () => {
    const none = (biome: 'jungle' | 'mediterranean') => Array.from({ length: 400 }, (_, seed) => speciesOf(seed, biome).length === 0).filter(Boolean).length / 400;
    expect(none('jungle')).toBeGreaterThan(0.1);
    expect(none('mediterranean')).toBeGreaterThan(0.5);
    expect(none('jungle')).toBeLessThan(none('mediterranean'));
    expect(fireflies(Array.from({ length: 400 }, (_, s) => s).find((s) => speciesOf(s, 'forest').length === 0)!, 'forest', placed(20), area)).toEqual([]);
    const kinds = new Set<string>();
    for (let seed = 1; seed < 200; seed++) {
      const species = speciesOf(seed, 'forest');
      if (species.length === 0) continue;
      expect(species.length).toBeGreaterThanOrEqual(1);
      expect(species.length).toBeLessThanOrEqual(3);
      species.forEach((s) => kinds.add(s.name));
    }
    expect(kinds.size).toBeGreaterThanOrEqual(5);
    expect(kinds.has('teal')).toBe(false);
    const alien = new Set(Array.from({ length: 80 }, (_, seed) => speciesOf(seed, 'lantern').map((s) => s.name)).flat());
    expect(alien.has('teal') || alien.has('violet') || alien.has('azure') || alien.has('glow-worm')).toBe(true);
  });

  it('each flies and blinks as its species does; a synchronous swarm flashes together; ghosts keep low', () => {
    const seed = Array.from({ length: 800 }, (_, s) => s).find((s) => speciesOf(s, 'forest').some((x) => x.sync))!;
    const flies = fireflies(seed, 'forest', placed(20), area);
    expect(flies.length).toBeGreaterThan(20); // the swarm comes on top
    const swarm = flies.filter((p) => p.firefly!.blink === 'burst');
    const phases = swarm.map((p) => p.firefly!.phase);
    expect(Math.max(...phases) - Math.min(...phases)).toBeLessThanOrEqual(0.21);
    expect(new Set(swarm.map((p) => p.firefly!.period)).size).toBe(1);
    const ghostSeed = Array.from({ length: 2000 }, (_, s) => s).find((s) => speciesOf(s, 'forest').length === 1 && speciesOf(s, 'forest')[0]!.low)!;
    for (const p of fireflies(ghostSeed, 'forest', placed(20), area)) expect(p.y).toBeGreaterThanOrEqual(area.horizon + area.groundDepth * 0.45 - 0.01);
  });

  it('live only where the air and the climate let animals live', () => {
    const earth = { ...base, biome: 'forest' as const };
    expect(lifeFor(earth, 15)).toBeGreaterThan(0.9);
    // Martian air, too cold, too hot, no oxygen: none.
    expect(lifeFor({ ...earth, atmosphere: ATMOSPHERE_PRESETS.mars.atmosphere }, 15)).toBe(0);
    expect(lifeFor(earth, -10)).toBe(0);
    expect(lifeFor(earth, 60)).toBe(0);
    expect(lifeFor({ ...earth, atmosphere: { ...earth.atmosphere, gases: { ...earth.atmosphere.gases, o2: 0.001 } } }, 15)).toBe(0);
    for (let seed = 0; seed < 200; seed++) expect(speciesOf(seed, 'jungle', 0)).toEqual([]);
    const seed = Array.from({ length: 100 }, (_, s) => s).find((s) => speciesOf(s, 'forest').length > 0)!;
    const mars = { ...earth, atmosphere: ATMOSPHERE_PRESETS.mars.atmosphere };
    const onMars = buildScene({ seed, environment: mars, colors: { ...biomeColors(mars, seed), sky: 'blue' }, ...box, temperature: -60 });
    expect(onMars.particles.some((p) => p.kind === 'firefly')).toBe(false);
  });

  it('live where things grow, the alien worlds too', () => {
    const seed = Array.from({ length: 100 }, (_, s) => s).find((s) => speciesOf(s, 'frond').length > 0)!;
    expect(scene({ ...base, biome: 'frond' }, seed).particles.some((p) => p.kind === 'firefly')).toBe(true);
    expect(scene({ ...base, biome: 'ice' }).particles.some((p) => p.kind === 'firefly')).toBe(false);
  });
});

describe('shrubs and the grass along the gate', () => {
  it('no two shrubs alike, in four forms', () => {
    const r = seededRandom(5, 5);
    const all = (['round', 'cushion', 'sprawl', 'twiggy'] as const).flatMap((kind) => [shrub(0, 0, 20, r, kind), shrub(0, 0, 20, r, kind)]);
    expect(new Set(all).size).toBe(all.length);
    expect(all.join('')).not.toMatch(/NaN|Infinity/);
  });

  it("differs from planet to planet: its height, how thick it stands, its clumps, its wind; thinner on dry ground", () => {
    const lines = Array.from({ length: 20 }, (_, seed) => grassLine(seed + 1));
    expect(new Set(lines.map((l) => l.height.toFixed(2))).size).toBeGreaterThan(10);
    expect(lines.some((l) => l.clumps > 0)).toBe(true);
    expect(lines.some((l) => l.clumps === 0)).toBe(true);
    expect(lines.some((l) => l.wind !== 0)).toBe(true);
    expect(grassLine(9, 'desert').thick).toBeCloseTo(grassLine(9, 'plains').thick / 2, 6);
    const points: [number, number][] = Array.from({ length: 100 }, (_, i) => [i * 9, 500]);
    expect(grassLine(3).draw(points, 1, 14)).not.toBe(grassLine(4).draw(points, 1, 14));
  });
});
