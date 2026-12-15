// The ground's textures (tuner/camera/groundPaint.ts; docs/land-up-close-plan/10-one-ground-at-every-distance.md, phase 2): what they hold, how
// they are laid, and the unit they are read on.
import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { FADES, GROUND_GLSL, GROUND_PX, GROUND_UNIT, LAYERS, MATERIALS, PAINT_FS, PAINT_SIDE, PATCHES, REPEATS, SHOWN, variantAt, VARIANTS } from '../src/tuner/camera/groundPaint.ts';

// (Its line ends as they are written, though a checkout on Windows ends them in two characters.)
const source = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');

describe("the ground's textures", () => {
  it('hold every material in its variants, in one array a card can have', () => {
    expect(LAYERS).toBe(MATERIALS.length * VARIANTS);
    expect(LAYERS).toBeLessThanOrEqual(256);
    expect(Math.log2(PAINT_SIDE) % 1).toBe(0);
    for (const m of MATERIALS) {
      expect(SHOWN[m].tone.every((t) => t > 0 && t <= 1), m).toBe(true);
      expect(SHOWN[m].bump.every((b) => b > 0 && b <= 1.5), m).toBe(true);
    }
  });

  it('are laid at sizes whose repeats never fall together (none a near whole multiple of another)', () => {
    for (const a of REPEATS) for (const b of REPEATS) {
      if (b <= a) continue;
      const r = b / a;
      expect(Math.abs(r - Math.round(r)), `${a} and ${b}`).toBeGreaterThan(0.1);
    }
  });

  it('paint each texel through one call of its painting (Windows compiles each call apart)', () => {
    expect(PAINT_FS.split('paint(').length - 1).toBe(2);
    // (Every pattern wraps at the layer's edge: its lattices' cells taken modulo their period.)
    expect(PAINT_FS).toContain('c = ((c % period) + period) % period;');
  });

  it('are read with their own steps a pixel, so that a branch may skip them: a hexagon\'s three corners, written out once (Windows compiles each apart)', () => {
    expect(GROUND_GLSL.split('textureGrad(u_ground').length - 1).toBe(3);
    expect(GROUND_GLSL).not.toMatch(/\btexture\(u_ground/);
    // (Their loops kept loops: run to so many + u_zero, lib/glProgram.ts ZERO_GLSL.)
    expect(GROUND_GLSL).toContain('uniform highp int u_zero;');
    expect(GROUND_GLSL.split('+ u_zero;').length - 1).toBe(2);
    // (No array indexed as it runs, in their reading or their choosing: a GPU keeps none in its registers.)
    expect(GROUND_GLSL).not.toMatch(/\w\[(i|j|pl)\]/);
  });

  it('never repeat: each size laid in hexagons, each its own part of the texture, ripples shifted along their crests alone', () => {
    expect(GROUND_GLSL).toContain('vec2 gPart(ivec2 corner, int s, int m)');
    // (A ripple's phase over the layer, as PAINT_FS paints it: snow's uv.y × k + uv.x, sand's uv.y × k + 2 uv.x; a shift (1, -a / k) leaves it.)
    expect(PAINT_FS).toContain('sin(6.283 * (uv.y * 14.0 + 1.6 * w + uv.x))');
    expect(PAINT_FS).toContain('fract(uv.y * 18.0 + 1.4 * w + uv.x * 2.0)');
    expect(GROUND_GLSL).toContain('r.x * vec2(1.0, -1.0 / 14.0)');
    expect(GROUND_GLSL).toContain('r.x * vec2(1.0, -2.0 / 18.0)');
    for (const [a, k] of [[1, 14], [2, 18]] as const) expect(a * 1 + k * (-a / k)).toBeCloseTo(0, 12);
  });

  it('have ripples a hand apart alone, at the smallest size: metres apart, they showed from afar as a weave', () => {
    const [snow, sand] = [MATERIALS.indexOf('snow'), MATERIALS.indexOf('sand')];
    for (const [m] of MATERIALS.entries()) expect(REPEATS.map((_, s) => variantAt(m, s)), MATERIALS[m]).toEqual(m === snow || m === sand ? [0, 1, 1] : [0, 1, 0]);
    expect(GROUND_GLSL).toContain(`(m == ${snow} || m == ${sand} ? min(s, 1) : s & 1)`);
    // (Painted in the first variant alone, and no farther apart than a hand there.)
    expect(PAINT_FS).toMatch(/float ripple = u_variant > 0 \? fbm\([^;]+sin\(/);
    expect(PAINT_FS).toMatch(/float ripple = u_variant > 0 \? fbm\([^;]+x < 0\.7/);
    expect(REPEATS[0] / 14).toBeLessThan(0.15);
  });

  it("are shared out as the land's colours are laid, farLand's order (its rock line over the season's snow)", () => {
    const trial = source('glTrial.ts');
    const far = trial.slice(trial.indexOf('vec3 farLand('));
    const order = ['c = mix(c, stone, cw1_);', 'c = mix(c, u_snow, cw0_);', 'float lies_ = snowNow_', 'c = mix(c, u_snow * 0.97, lies_);', 'c = mix(c, stone, lines_.x);', 'mix(c, u_snow, lines_.y);'].map((l) => far.indexOf(l));
    expect(order.every((at, k) => at > 0 && (k === 0 || at > order[k - 1]!))).toBe(true);
    const shares = (cover: { ice: number; rock: number; now: number; bare: number; snowy: number }) => {
      const { ice, rock, now, bare, snowy } = cover;
      // (GROUND_LAY's two lines, and the colours' mixes in turn.)
      const snow = (1 - (1 - ice) * (1 - now)) * (1 - bare) * (1 - snowy) + snowy;
      const stone = (rock * (1 - ice) * (1 - now) * (1 - bare) + bare) * (1 - snowy);
      let [s, r] = [0, rock];
      for (const [k, to] of [[ice, 's'], [now, 's'], [bare, 'r'], [snowy, 's']] as const) [s, r] = [s * (1 - k) + (to === 's' ? k : 0), r * (1 - k) + (to === 'r' ? k : 0)];
      return [snow - s, stone - r];
    };
    for (let k = 0; k < 200; k++) for (const d of shares({ ice: (k % 3) / 2, rock: (k % 5) / 4, now: (k % 7) / 6, bare: (k % 4) / 3, snowy: (k % 11) / 10 })) expect(d).toBeCloseTo(0, 12);
    expect(trial).toContain('float gSnow = mix((1.0 - (1.0 - cw0_) * (1.0 - snowNow_)) * (1.0 - lines_.x), 1.0, lines_.y);');
    expect(trial).toContain('float gRock = mix(cw1_ * (1.0 - cw0_) * (1.0 - snowNow_), 1.0, lines_.x) * (1.0 - lines_.y);');
  });

  it("are laid on the planet terrain alone, by its materials' shares in their order", () => {
    const trial = source('glTrial.ts');
    expect(trial).toContain("${kind === KIND.far && !once && range !== 'far' ? GROUND_LAY : ''}");
    // (Each chosen in turn, in MATERIALS' order, mud last, on wet flat ground: docs/land-up-close-plan/16 phase 4.)
    expect(MATERIALS.indexOf('mud')).toBe(MATERIALS.length - 1);
    expect(trial).toContain(`for (int i = 0; i < \${MATERIALS.length}; i++) {
      float w = i == 0 ? gGround * gGrass : i == 1 ?`);
  });

  it('fade out size by size, the last read where its own shapes have faded: their detail never ends at a line', () => {
    expect(FADES[0]).toBeGreaterThan(FADES[1]);
    expect(GROUND_PX).toBeCloseTo(REPEATS[REPEATS.length - 1]! / FADES[1], 9);
    expect(GROUND_GLSL).toContain(`smoothstep(G_REPEAT[s] / ${FADES[0].toFixed(1)}, G_REPEAT[s] / ${FADES[1].toFixed(1)}, px)`);
    // (And the "?" of the near land says how far, the number itself: from the code, not a placeholder left in a string.)
    const page = source('CameraTrial.tsx');
    expect(page).toContain('${GROUND_PX.toFixed(1)} m wide');
    expect(page).not.toContain("some ${GROUND_PX} m");
  });

  it('are read on a texture unit nothing else of the scene uses', () => {
    const units = new Set<number>();
    for (const f of ['glSky360.ts', 'glTerrain.ts', 'glTrial.ts', 'glLandOnce.ts', 'gateWorld.ts']) {
      for (const m of source(f).matchAll(/_UNITS?\s*=\s*(\{[^}]*\}|\[[^\]]*\]|\d+)/g)) for (const n of m[1]!.matchAll(/\d+/g)) units.add(Number(n[0]));
    }
    // (The shadows' maps on 3 to 5, gateWorld.ts.)
    for (const n of [3, 4, 5]) units.add(n);
    expect(units.has(GROUND_UNIT)).toBe(false);
    expect(GROUND_UNIT).toBeLessThan(32);
  });

  it("free that unit: the map's water tiles in its land tiles' texture, SLOTS layers on", () => {
    const globe = source('globeGlsl.ts');
    expect(globe).not.toContain('u_waterTiles');
    expect(globe).toContain('textureLod(u_tiles, st3 + vec3(0.0, 0.0, ${f(SLOTS)}), 0.0)');
    // (Its land's, its water's, then its two rivers': docs/biomes-plan/12.)
    expect(source('glSky360.ts')).toContain('TILE_SIDE, TILE_SIDE, TILE_LAYERS * SLOTS');
    expect(source('glSky360.ts')).toContain('const TILE_LAYERS = 1 + (WET + NEAR) / WET;');
  });
});

describe("the bare ground's patches and the land's slope edges (the owner's video, 2026-12-14)", () => {
  it("cover on the whole the mean the land takes far off: measured over the noise they are cut from (turf.ts same: a lattice's values, smoothly mixed)", () => {
    let s = 12345;
    const random = () => (s = (s * 1103515245 + 12345) % 2147483648) / 2147483648;
    const step = (a: number, b: number, x: number) => {
      const t = Math.min(1, Math.max(0, (x - a) / (b - a)));
      return t * t * (3 - 2 * t);
    };
    const sums = [0, 0, 0];
    const n = 200_000;
    for (let i = 0; i < n; i++) {
      const [fx, fy] = [random(), random()].map((f) => f * f * (3 - 2 * f)) as [number, number];
      const [a, b, c, d] = [random(), random(), random(), random()];
      const v = (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy;
      PATCHES.edges.forEach(([lo, hi], k) => (sums[k]! += step(lo, hi, v)));
    }
    sums.forEach((sum, k) => expect(Math.abs(sum / n - PATCHES.mean[k]!)).toBeLessThan(0.006));
  });
  it('fade into that mean as a patch gets small on the screen, as the textures do (FADES): never whole down to a few pixels each, then cut off', () => {
    const trial = source('glTrial.ts');
    expect(trial).toContain("${PATCHES.size.map((size, i) => `    ${['gHum', 'gGrav', 'gCrust'][i]} *= mix(${PATCHES.mean[i]!.toFixed(3)}");
    expect(trial).toContain('1.0 - smoothstep(${(size / FADES[0]).toFixed(3)}, ${(size / FADES[1]).toFixed(3)}, px));');
    expect(trial).not.toContain('gHum *= smoothstep(0.42, 0.62, same(');
  });
  it("soften by the slope's units, not a pixel, the light's two steps and the bare rock of slopes too steep for soil: no straight line down a broad slope", () => {
    const trial = source('glTrial.ts');
    expect(trial).toMatch(/export const SLOPE_EDGE = \{ light: 0\.05, rock: 0\.035 \} as const;/);
    expect(trial.split('tone(big_ - 0.18, ${SLOPE_EDGE.light.toFixed(3)}) + 0.3 * tone(big_ - 0.5, ${SLOPE_EDGE.light.toFixed(3)})').length).toBe(3);
    expect(trial).toContain('tone(steepOver(n.y, high), ${SLOPE_EDGE.rock.toFixed(3)})');
    expect(trial).not.toMatch(/tone\(big_ - 0\.18, 0\.015\)|tone\(steepOver\(n\.y, high\), 0\.01\)/);
  });
});
