// The ground's relief seen in depth near (docs/land-up-close-plan/16, phase 2): its textures' heights followed along the view (glTrial.ts GROUND_LAY),
// read as they are laid (groundPaint.ts groundHeight), so far round one as its setting says (detail.ts parallax).
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { DEPTHS, GROUND_GLSL, MATERIALS, PARALLAX } from '../src/tuner/camera/groundPaint.ts';
import { DETAIL_DEFAULTS, DETAIL_RANGES, PRESETS } from '../src/tuner/camera/detail.ts';

const trial = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8');

describe('the ground in depth', () => {
  it('each material as deep as its relief goes, a few centimetres at most, scree and rock the deepest, grass the least', () => {
    for (const m of MATERIALS) expect(DEPTHS[m]).toBeGreaterThan(0);
    for (const m of MATERIALS) expect(DEPTHS[m]).toBeLessThanOrEqual(0.05);
    expect(DEPTHS.scree).toBe(Math.max(...MATERIALS.map((m) => DEPTHS[m])));
    expect(DEPTHS.grass).toBe(Math.min(...MATERIALS.map((m) => DEPTHS[m])));
  });

  it('reads its heights where its textures are laid: its smallest size, its hexagons, the higher over the lower, as groundRead', () => {
    const height = GROUND_GLSL.slice(GROUND_GLSL.indexOf('float groundHeight('), GROUND_GLSL.indexOf('// A place\'s two materials'));
    const read = GROUND_GLSL.slice(GROUND_GLSL.indexOf('vec3 groundRead('), GROUND_GLSL.indexOf('float groundHeight('));
    for (const same of ['vec2 sk = G_HEX * vec2(uv.x - 0.57735027 * uv.y, 1.15470054 * uv.y);', 'sharp *= sharp * w;', 'gPart(base + ivec2(up, up)', 'gPart(base + ivec2(1 - up, up)'])
      for (const s of [height, read]) expect(s, same).toContain(same);
    expect(height).toContain('sharp.x * (0.5 + hx)');
    expect(read).toContain('sharp.x * (0.5 + tx.g)');
    expect(height).toContain('/ G_REPEAT[0]');
  });

  it('follows the view under the surface in so many steps, within its reach alone, no farther sideways than so far, the materials the land chose', () => {
    expect(trial).toContain('float gDeep = u_parallax > 0.0 ? 1.0 - smoothstep(0.6 * u_parallax, u_parallax, off) : 0.0;');
    expect(trial).toContain('for (int i = 0; i <= ${PARALLAX.steps} + u_zero; i++)');
    expect(trial).toContain('groundHeight(gA, o, gLod)');
    expect(trial).toContain('${PARALLAX.side.toFixed(2)} / max(length(gAlong), 1e-4)');
    // (Its textures read where the view meets them.)
    expect(trial).toMatch(/vec4 gT = groundOf\(ivec2\(gA, gB\), [^;]*, gAt, gdx, gdy, gPlanes, px\);/);
    expect(trial).toContain("if (u.u_parallax) gl.uniform1f(u.u_parallax, detail.parallax);");
    expect(PARALLAX.steps).toBeLessThanOrEqual(12);
  });

  it('its reach a setting: none in Low, farther with each preset', () => {
    expect(PRESETS.Low.parallax).toBe(0);
    expect(PRESETS.Low.parallax).toBeLessThan(PRESETS.Medium.parallax);
    expect(PRESETS.Medium.parallax).toBeLessThan(PRESETS.High.parallax);
    expect(PRESETS.High.parallax).toBeLessThan(PRESETS.Ultra.parallax);
    expect(DETAIL_DEFAULTS.parallax).toBe(PRESETS.High.parallax);
    expect(DETAIL_RANGES.parallax[1]).toBeGreaterThanOrEqual(PRESETS.Ultra.parallax);
  });
});
