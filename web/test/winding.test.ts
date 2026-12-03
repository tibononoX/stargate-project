// Shapes merged into one SVG path must all turn the same way: with the nonzero fill rule, two parts turning
// opposite ways cancel where they overlap and leave holes (clouds with empty arcs at their base).
import { ATMOSPHERE_PRESETS, BIOMES, deriveEnvironment, seededRandom, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { buildClouds } from '../src/lib/clouds.ts';
import { broadleaf, circle, ellipse, leaf, nearBroadleaf, nearConifer, nearPalm, type BroadleafKind } from '../src/lib/shapes.ts';

/** The signed area of each subpath (y down: positive turns clockwise as seen). Arcs here are half-ellipses. */
function areas(d: string): number[] {
  const out: number[] = [];
  let pts: [number, number][] = [];
  let x = 0;
  let y = 0;
  const close = () => {
    if (pts.length > 2) {
      let a = 0;
      for (let i = 0; i < pts.length; i++) {
        const [x1, y1] = pts[i]!;
        const [x2, y2] = pts[(i + 1) % pts.length]!;
        a += x1 * y2 - x2 * y1;
      }
      out.push(a / 2);
    }
    pts = [];
  };
  for (const [, cmd, args] of d.matchAll(/([MLQCZahvl])([^MLQCZahvl]*)/g)) {
    const n = (args!.match(/-?[\d.]+(?:e-?\d+)?/g) ?? []).map(Number);
    switch (cmd) {
      case 'M':
        close();
        [x, y] = [n[0]!, n[1]!];
        pts.push([x, y]);
        for (let i = 2; i + 1 < n.length; i += 2) pts.push(([x, y] = [n[i]!, n[i + 1]!]));
        break;
      case 'L':
        for (let i = 0; i + 1 < n.length; i += 2) pts.push(([x, y] = [n[i]!, n[i + 1]!]));
        break;
      case 'l':
        for (let i = 0; i + 1 < n.length; i += 2) pts.push(([x, y] = [x + n[i]!, y + n[i + 1]!]));
        break;
      case 'h':
        for (const v of n) pts.push(([x, y] = [x + v, y]));
        break;
      case 'v':
        for (const v of n) pts.push(([x, y] = [x, y + v]));
        break;
      case 'Q':
        for (let i = 0; i + 3 < n.length; i += 4) {
          const [cx, cy, ex, ey] = [n[i]!, n[i + 1]!, n[i + 2]!, n[i + 3]!];
          for (let t = 0.25; t <= 1; t += 0.25) pts.push([(1 - t) ** 2 * x + 2 * (1 - t) * t * cx + t * t * ex, (1 - t) ** 2 * y + 2 * (1 - t) * t * cy + t * t * ey]);
          [x, y] = [ex, ey];
        }
        break;
      case 'C':
        for (let i = 0; i + 5 < n.length; i += 6) {
          const [c1x, c1y, c2x, c2y, ex, ey] = n.slice(i, i + 6) as [number, number, number, number, number, number];
          for (let t = 0.25; t <= 1; t += 0.25) {
            const u = 1 - t;
            pts.push([u ** 3 * x + 3 * u * u * t * c1x + 3 * u * t * t * c2x + t ** 3 * ex, u ** 3 * y + 3 * u * u * t * c1y + 3 * u * t * t * c2y + t ** 3 * ey]);
          }
          [x, y] = [ex, ey];
        }
        break;
      case 'a':
        for (let i = 0; i + 6 < n.length; i += 7) {
          const [rx, ry, , , sweep, dx, dy] = n.slice(i, i + 7) as [number, number, number, number, number, number, number];
          const [cx, cy] = [x + dx / 2, y + dy / 2];
          const start = Math.atan2((y - cy) / (ry || 1), (x - cx) / (rx || 1));
          for (let k = 1; k <= 8; k++) {
            const t = start + (sweep ? 1 : -1) * Math.PI * (k / 8);
            pts.push([cx + rx * Math.cos(t), cy + ry * Math.sin(t)]);
          }
          [x, y] = [x + dx, y + dy];
        }
        break;
      case 'Z':
        close();
        break;
    }
  }
  close();
  return out;
}

const clockwise = (d: string, what: string) => {
  for (const a of areas(d)) expect(a, what).toBeGreaterThanOrEqual(-0.5);
};

describe('shapes all turn the same way (no holes where they overlap)', () => {
  it('draws circles, ellipses and leaves clockwise', () => {
    expect(areas(circle(0, 0, 10))[0]).toBeGreaterThan(300);
    expect(areas(ellipse(0, 0, 10, 4))[0]).toBeGreaterThan(100);
    for (let a = 0; a < 6.3; a += 0.4) clockwise(leaf(0, 0, 20, a), `leaf at ${a}`);
  });

  it('draws every cloud of every biome clockwise', () => {
    const base = deriveEnvironment(5, { front: 'green', mid: 'green', sky: 'blue' });
    for (const biome of BIOMES) {
      for (const atmosphere of [{ ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0.6 }, ATMOSPHERE_PRESETS.titan.atmosphere]) {
        const env: Environment = { ...base, biome, atmosphere };
        for (const c of buildClouds({ env, random: seededRandom(3, 80), horizon: 520, visible: 1920, scale: 1, perScreen: (x) => Math.round(x) })) clockwise(c.body, `${biome} ${c.kind}`);
      }
    }
  });

  it('draws tree crowns clockwise', () => {
    for (const kind of ['oak', 'poplar', 'birch', 'bush', 'acacia', 'umbrella', 'olive', 'cypress', 'baobab'] as BroadleafKind[]) {
      for (const detailed of [true, false]) {
        const t = nearBroadleaf(500, 900, 600, seededRandom(2, 2), kind, detailed);
        clockwise(t.deep + t.shade + t.light, `${kind} ${detailed}`);
      }
    }
    const conifer = nearConifer(500, 900, 600, seededRandom(4, 4));
    clockwise(conifer.deep + conifer.shade + conifer.light, 'conifer');
    clockwise(broadleaf(100, 100, 80, seededRandom(1, 1)), 'far broadleaf');
    const palm = nearPalm(500, 900, 600, seededRandom(5, 5));
    clockwise(palm.shade + palm.light, 'palm');
  });
});
