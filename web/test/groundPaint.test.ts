// The ground's textures (tuner/camera/groundPaint.ts; docs/land-up-close-plan/10-one-ground-at-every-distance.md, phase 2): what they hold, how
// they are laid, and the unit they are read on.
import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { FADES, GROUND_GLSL, GROUND_PX, GROUND_UNIT, LAYERS, MATERIALS, PAINT_FS, PAINT_SIDE, REPEATS, SHOWN, VARIANTS } from '../src/tuner/camera/groundPaint.ts';

const source = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8');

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
    expect(PAINT_FS).toContain('sin(6.283 * (uv.y * float(14 + 4 * u_variant) + 1.6 * w + uv.x))');
    expect(PAINT_FS).toContain('fract(uv.y * float(18 + 6 * u_variant) + 1.4 * w + uv.x * 2.0)');
    expect(GROUND_GLSL).toContain('r.x * vec2(1.0, -1.0 / float(14 + 4 * (s & 1)))');
    expect(GROUND_GLSL).toContain('r.x * vec2(1.0, -2.0 / float(18 + 6 * (s & 1)))');
    for (const [a, k] of [[1, 14], [1, 18], [2, 18], [2, 24]] as const) expect(a * 1 + k * (-a / k)).toBeCloseTo(0, 12);
  });

  it("are laid on the planet terrain alone, by its materials' shares in their order", () => {
    const trial = source('glTrial.ts');
    expect(trial).toContain("${kind === KIND.far && !once ? GROUND_LAY : ''}");
    // (All but mud, last, laid by none of today's covers: each chosen in turn, in MATERIALS' order.)
    expect(MATERIALS.indexOf('mud')).toBe(MATERIALS.length - 1);
    expect(trial).toContain(`for (int i = 0; i < ${MATERIALS.length - 1}; i++) {
      float w = i == 0 ? gGround * gGrass : i == 1 ?`);
  });

  it('fade out size by size, the last read where its own shapes have faded: their detail never ends at a line', () => {
    expect(FADES[0]).toBeGreaterThan(FADES[1]);
    expect(GROUND_PX).toBeCloseTo(REPEATS[REPEATS.length - 1]! / FADES[1], 9);
    expect(GROUND_GLSL).toContain(`smoothstep(G_REPEAT[s] / ${FADES[0].toFixed(1)}, G_REPEAT[s] / ${FADES[1].toFixed(1)}, px)`);
    // (And the "?" of the near land says how far, the number itself: from the code, not a placeholder left in a string.)
    const page = source('CameraTrial.tsx');
    expect(page).toContain("' + GROUND_PX.toFixed(1) + ' m wide'");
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
    expect(source('glSky360.ts')).toContain('TILE_SIDE, TILE_SIDE, 2 * SLOTS');
  });
});
