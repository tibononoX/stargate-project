// The ground's relief seen in depth near (docs/land-up-close-plan/16, phase 2): its textures' heights followed along the view (glTrial.ts GROUND_LAY),
// read as they are laid (groundPaint.ts groundHeight), so far round one as its setting says (detail.ts parallax).
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { DEPTH_SIZE, DEPTHS, GROUND_GLSL, MATERIALS, PARALLAX } from '../src/tuner/camera/groundPaint.ts';
import { DETAIL_DEFAULTS, DETAIL_RANGES, PRESETS } from '../src/tuner/camera/detail.ts';

const trial = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8');

describe('the ground in depth', () => {
  it("each material as deep as its relief goes, a decimetre or so at most, scree and rock the deepest, sand's ripples and grass the least", () => {
    for (const m of MATERIALS) expect(DEPTHS[m]).toBeGreaterThan(0);
    for (const m of MATERIALS) expect(DEPTHS[m]).toBeLessThanOrEqual(0.15);
    expect(DEPTHS.scree).toBe(Math.max(...MATERIALS.map((m) => DEPTHS[m])));
    // (Sand's ripples, at the smallest size, the least; grass's hidden by its blades.)
    expect(DEPTHS.sand).toBe(Math.min(...MATERIALS.map((m) => DEPTHS[m])));
    expect(DEPTHS.grass).toBeLessThanOrEqual(0.02);
  });

  it('reads its heights where its textures are laid: its hexagons, the higher over the lower, as groundRead', () => {
    const height = GROUND_GLSL.slice(GROUND_GLSL.indexOf('float groundHeight('), GROUND_GLSL.indexOf('// A place\'s two materials'));
    const read = GROUND_GLSL.slice(GROUND_GLSL.indexOf('vec3 groundRead('), GROUND_GLSL.indexOf('float groundHeight('));
    for (const same of ['vec2 sk = G_HEX * vec2(uv.x - 0.57735027 * uv.y, 1.15470054 * uv.y);', 'sharp *= sharp * w;', 'gPart(base + ivec2(up, up)', 'gPart(base + ivec2(1 - up, up)'])
      for (const s of [height, read]) expect(s, same).toContain(same);
    expect(height).toContain('sharp.x * (0.5 + hx)');
    expect(read).toContain('sharp.x * (0.5 + tx.g)');
    // (At the middle size, its stones a hand to a stride across; sand's ripples at the smallest.)
    expect(height).toContain('int s = m == ${SAND_INDEX} ? 0 : ${DEPTH_SIZE};'.replace('${SAND_INDEX}', String(MATERIALS.indexOf('sand'))).replace('${DEPTH_SIZE}', String(DEPTH_SIZE)));
    expect(height).toContain('/ G_REPEAT[s]');
    expect(height).toContain('gPart(base + ivec2(up, up), s, m)');
  });

  it('follows the view under the surface in so many steps, within its reach alone, no farther sideways than so far, the materials the land chose', () => {
    expect(trial).toContain('float gDeep = u_parallax > 0.0 ? 1.0 - smoothstep(0.6 * u_parallax, u_parallax, off) : 0.0;');
    // (No more steps than pixels what is seen is moved by, and two: docs/frame-rate-plan/05.)
    expect(trial).toContain('int gSteps = min(int(mix(${PARALLAX.steps.toFixed(1)}, ${PARALLAX.fewest.toFixed(1)}, gDown)), 2 + int(length(gAlong) * (gAmp + gTop) / px));');
    expect(trial).toContain('int gSun = gSunUp > 0.05 ? min(${PARALLAX.sunSteps}, 1 + int(length(gSunAlong) * gLong / px)) : 0;');
    // (The view's steps and the sun's in one loop, one reading of the relief: the land's program compiled once at each load.)
    expect(trial).toContain('for (int j = 0; j <= gSteps + gSun + u_zero; j++)');
    // (And once where its materials meet with no parallax, Low's: their heights for the blend.)
    expect(trial.match(/groundHeight\(gA, /g)?.length).toBe(2);
    expect(trial).toContain('groundHeight(gA, o, px)');
    expect(trial).toContain('${PARALLAX.side.toFixed(2)} / max(length(gAlong), 1e-4)');
    // (Its textures read where the view meets them.)
    expect(trial).toMatch(/vec4 gT = groundOf\(ivec2\(gA, gB\), [^;]*, gAt, gdx, gdy, gPlanes, px\);/);
    expect(trial).toContain("if (u.u_parallax) gl.uniform1f(u.u_parallax, detail.parallax);");
    expect(PARALLAX.steps).toBeLessThanOrEqual(16);
  });

  it('shades itself: the sun followed back up through the relief from where the view met it, what stands between taking the sun, the sky\'s light left', () => {
    expect(trial).toContain('vec2 gSunAlong = u_sunTo.xz / max(gSunUp, 0.05);');
    expect(trial).toContain('gShadow = max(gShadow, clamp((surface - t) / max(');
    expect(trial).toContain('lit *= 1.0 - ${PARALLAX.dark.toFixed(2)} * gShadow;');
    expect(PARALLAX.dark).toBeLessThan(1);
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
