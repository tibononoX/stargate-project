// What covers the land at a spot (src/tuner/camera/cover.ts; docs/LAND_UP_CLOSE_PLAN.md phase 3): one cover a spot, chosen as the quick biomes
// are, its borders as wide as the climate changes slowly, the tree line by the growing season's warmth, each cover's tones in its seasons.
import { seededPlanet, yearOf } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { BARE_UNDER, biomeAt } from '../src/tuner/camera/biomes.ts';
import { CANOPY, CHANGING, CHOICE, COVER_GLSL, COVERS, coverClimate, coverGround, coverWeights, growingWarmth, N_COVERS, SAVANNA, southLater, tonesNow, TONES_EACH, turnedNow } from '../src/tuner/camera/cover.ts';
import { groundKind } from '../src/lib/character/surfaces.ts';

const W = new Float32Array(N_COVERS);
const pick = (c: Parameters<typeof coverWeights>[0], field = 0, above = Infinity) => COVERS[coverWeights(c, field, 0, W, undefined, above).indexOf(1)];

describe('what covers the land at a spot', () => {
  it("takes the growing season's warmth as a sine's mean over the part of the year over 0.9 °C", () => {
    expect(growingWarmth(10, 0)).toBeCloseTo(10, 6);
    expect(growingWarmth(-20, 5)).toBeLessThan(CHOICE.grows);
    // (Numerically: the mean of m + a cos t where it is over 0.9.)
    for (const [m, a] of [[0, 12], [3, 9], [-4, 15]] as const) {
      let [sum, n] = [0, 0];
      for (let k = 0; k < 100_000; k++) {
        const v = m + a * Math.cos((k / 100_000) * 2 * Math.PI);
        if (v > CHOICE.grows) [sum, n] = [sum + v, n + 1];
      }
      expect(growingWarmth(m, a)).toBeCloseTo(sum / n, 2);
    }
  });

  it('gives every spot one cover, crisp, its shares summing to one', () => {
    for (let k = 0; k < 2000; k++) {
      const c = coverClimate(-15 + (k % 50), 0.05 + (k % 37) * 0.08, 2 + (k % 13), 0.05 + (k % 7) * 0.03, (k % 11) / 10, 0);
      coverWeights(c, ((k * 0.37) % 2) - 1, 0, W);
      expect(W.reduce((a, b) => a + b, 0)).toBeCloseTo(1, 6);
      expect(W.filter((w) => w === 1)).toHaveLength(1);
    }
  });

  it("chooses as the quick biomes do, where the field is even and the summer warm enough for trees anyway", () => {
    let [same, n] = [0, 0];
    const names: Record<string, string> = { ice: 'ice', 'bare rock': 'bare rock', tundra: 'tundra', taiga: 'taiga', woods: 'woods', meadows: 'meadows', steppe: 'steppe', savanna: 'savanna', jungle: 'jungle', desert: 'desert', 'evergreen forest': 'evergreen forest', mediterranean: 'mediterranean', 'heath and moor': 'heath and moor', 'temperate rainforest': 'temperate rainforest' };
    for (let k = 0; k < 4000; k++) {
      const [warm, rain, half, term, driest] = [-8 + (k % 41), 0.05 + ((k * 7) % 53) * 0.06, 1 + (k % 9), 0.02 + ((k * 3) % 11) * 0.02, ((k * 13) % 17) / 20];
      const summer = warm + half;
      const c = coverClimate(summer, rain, half, term, driest, 0);
      // (Away from the tree line, which goes by the growing season now, and from every threshold by more than the field moves it.)
      if (c.growing < CHOICE.treeLine + 3 && summer < 14) continue;
      const quick = biomeAt(100, warm, rain, [half, term, driest]);
      if (quick === 'sea' || quick === 'sea ice') continue;
      n++;
      if (names[pick(c, 0, 100)!] === quick) same++;
    }
    expect(n).toBeGreaterThan(500);
    expect(same / n).toBeGreaterThan(0.9);
  });

  it('is bare ground where no season reaches 3 °C, tundra over it: on foot and on the maps, by one number', () => {
    expect(BARE_UNDER).toBe(3);
    // (On the low land, polar desert; on the mountains, bare rock: phase 6.)
    expect(biomeAt(2500, BARE_UNDER - 0.1 - 8, 0.6, [8, 0.1, 0.5])).toBe('bare rock');
    for (const [summer, cover] of [[BARE_UNDER - 0.1, 'polar desert'], [BARE_UNDER + 0.1, 'tundra']] as const) {
      // (A cold place, gentle and wet enough: 16 °C between its winter and its summer.)
      expect(biomeAt(100, summer - 8, 0.6, [8, 0.1, 0.5])).toBe(cover);
      expect(pick(coverClimate(summer, 0.6, 8, 0.1, 0.5, 0), 0, 100)).toBe(cover);
    }
    expect(COVER_GLSL).toContain(`(${BARE_UNDER.toFixed(1)} - summer)`);
  });

  it('draws a border as wide as its tolerance over the climate\'s change: twice as gentle a change, twice as wide', () => {
    // (Summer warmth falling along a line by g °C a km: where the field, from -1 to 1, puts the edge of the ice.)
    const band = (g: number) => {
      const edges: number[] = [];
      for (const field of [-1, -0.5, 0, 0.5, 1]) {
        for (let x = 0; x < 100; x += 0.01) {
          const summer = 5 - g * x;
          if (pick(coverClimate(summer, 1, 5, 0.1, 0.1, 0), field) === 'ice') {
            edges.push(x);
            break;
          }
        }
      }
      return Math.max(...edges) - Math.min(...edges);
    };
    expect(band(1) / band(2)).toBeCloseTo(2, 1);
    expect(band(1)).toBeCloseTo((2 * CHOICE.warmth) / 1, 1);
  });

  it("puts the tree line where the growing season's warmth is 6.4 °C, higher on a great mass of mountains", () => {
    // (A wet place: its summer falling with height; where it turns from woods to the open.)
    const line = (belts: number) => {
      for (let y = 0; y < 5000; y += 5) {
        const summer = 18 - 0.0065 * y;
        const c = coverClimate(summer, 2, 6, 0.1, 0.1, belts);
        if (!['woods', 'taiga', 'evergreen forest', 'heath and moor', 'temperate rainforest'].includes(pick(c)!)) return y;
      }
      return Infinity;
    };
    const plain = line(0);
    const grown = growingWarmth(18 - 0.0065 * plain - 6, 6);
    expect(grown).toBeGreaterThan(CHOICE.treeLine - 0.7);
    expect(grown).toBeLessThan(CHOICE.treeLine + 0.7);
    expect(line(1) - plain).toBeGreaterThan(200);
    // (Hundreds of metres, TERRAIN_RULES 5.4: its growing season cools more slowly with height than its summer does.)
    expect(line(1) - plain).toBeLessThan(700);
  });

  it("paints each cover in its seasons, the south half a year after the north", () => {
    const env = seededPlanet(3000);
    const now = tonesNow(env, 3000, 0);
    const half = tonesNow(env, 3000, 0.5);
    expect(now.every(Number.isFinite)).toBe(true);
    const n = N_COVERS * TONES_EACH * 3;
    for (let i = 0; i < n; i++) expect(now[n + i]).toBeCloseTo(half[i]!, 5);
    // (The woods' canopy in summer and in winter: not the same.)
    const woods = COVERS.indexOf('woods') * TONES_EACH * 3 + 3;
    expect(Math.abs(now[woods]! - half[woods]!) + Math.abs(now[woods + 1]! - half[woods + 1]!)).toBeGreaterThan(0.02);
    // (A world without seasons, its axis upright or one face for ever to its sun: in its summer everywhere, its south too.)
    for (const still of [{ ...env, year: { ...yearOf(env, 3000), tilt: 0 } }, { ...env, day: { ...env.day, locked: 30 } }]) {
      expect(southLater(still, 3000)).toBe(0);
      const all = tonesNow(still, 3000, 0);
      for (let i = 0; i < n; i++) expect(all[n + i]).toBe(all[i]);
    }
    expect(southLater(env, 3000)).toBe(0.5);
  });

  it('tells the planet painted from afar how its plants have turned since their summer, in each half (globeGlsl.ts groundAt: no disc of another season)', () => {
    const env = seededPlanet(3000);
    const summer = tonesNow(env, 3000, 0);
    const n = N_COVERS * TONES_EACH * 3;
    const toneOf = (i: number) => (COVERS.indexOf(CHANGING[i]!) * TONES_EACH + (CANOPY[i] ? 1 : 0)) * 3;
    const painted = (i: number, c: number) => (CHANGING[i] === 'savanna' ? SAVANNA[c]! : summer[toneOf(i) + c]!);
    // (In its north's summer: its north's plants as painted but its savanna's, its south's in their winter; each half's season.)
    const now = turnedNow(summer, summer, 1);
    for (let i = 0; i < CHANGING.length; i++) {
      for (let c = 0; c < 3; c++) {
        expect(now[i * 8 + c]).toBeCloseTo(summer[toneOf(i) + c]! - painted(i, c), 6);
        expect(now[i * 8 + 4 + c]).toBeCloseTo(summer[n + toneOf(i) + c]! - painted(i, c), 6);
      }
      expect([now[i * 8 + 3], now[i * 8 + 7]]).toEqual([1, -1]);
    }
    expect([0, 1, 2].map((c) => now[c])).toEqual([0, 0, 0]);
    // (Half a year on, the other way round: its south's woods as painted.)
    const later = turnedNow(tonesNow(env, 3000, 0.5), summer, -1);
    for (let c = 0; c < 3; c++) expect(later[4 + c]).toBeCloseTo(0, 5);
    expect(Math.abs(later[0]!) + Math.abs(later[1]!)).toBeGreaterThan(0.02);
  });
});

describe('trees towards their limit', () => {
  it('stand fewer and smaller the nearer the tree line, the woods\' kind their cover\'s', async () => {
    const { planetLand, TREE, woodedAt } = await import('../src/tuner/camera/land.ts');
    planetLand(null, -1000, { summer: 18, rain: 2, lapse: 0.0065, edge: 0.3, half: 6, term: 0.1, driest: 0.2 });
    const at = (y: number) => {
      let [wooded, size, n] = [0, 0, 0];
      for (let k = 0; k < 600; k++) {
        woodedAt(1000 + 37.3 * k, -500 + 91.7 * (k % 29), y);
        wooded += TREE.wooded;
        if (TREE.wooded > 0) [size, n] = [size + TREE.size, n + 1];
      }
      return { wooded: wooded / 600, size: n ? size / n : 0 };
    };
    const levels = [0, 600, 900, 1100, 1300].map(at);
    for (let i = 1; i < levels.length; i++) {
      expect(levels[i]!.wooded).toBeLessThanOrEqual(levels[i - 1]!.wooded + 0.02);
      if (levels[i]!.size > 0) expect(levels[i]!.size).toBeLessThanOrEqual(levels[i - 1]!.size + 0.02);
    }
    expect(levels[0]!.wooded).toBeGreaterThan(0.9);
    expect(levels[0]!.size).toBeGreaterThan(0.9);
    expect(levels.at(-1)!.wooded).toBeLessThan(levels[0]!.wooded / 2);
  });
});

describe('what a step on each cover sounds of (hearing.ts underFoot)', () => {
  const under = (cover: (typeof COVERS)[number], phase: number) => {
    const { biome, variant } = coverGround(cover, phase);
    return groundKind(biome, variant);
  };

  it('is the ground of the 2D biome the cover is painted after, in its season', () => {
    // (tonesNow's season: 0 the north's summer, a quarter its autumn, a half its winter.)
    expect(under('meadows', 0)).toBe('grass');
    expect(under('steppe', 0)).toBe('grass');
    // (A stony desert's steps on its gravel, a sand sea's on sand: the biomes plan's phase 3.)
    expect(under('desert', 0)).toBe('gravel');
    expect(under('sand sea', 0)).toBe('sand');
    expect(under('bare rock', 0)).toBe('gravel');
    expect(under('woods', 0)).toBe('leaves');
    expect(under('taiga', 0)).toBe('leaves');
    expect(under('tundra', 0)).toBe('moss');
    expect(under('ice', 0)).toBe('ice');
    // The woods in winter: snow on their floor.
    expect(under('woods', 0.5)).toBe('snow');
    // Every cover has one, every season.
    for (const cover of COVERS) for (const phase of [0, 0.25, 0.5, 0.75]) expect(typeof under(cover, phase)).toBe('string');
  });

  it("has its seasons a half year on in the south", () => {
    expect(coverGround('woods', 0.5 + 0.5)).toEqual(coverGround('woods', 0));
    expect(coverGround('woods', -0.5)).toEqual(coverGround('woods', 0.5));
  });
});
