// The sun through what stands before it (src/tuner/camera/sunSeen.ts, sunShafts.ts; docs/render-tricks/04-the-sun-through-the-leaves.md): its glare held to the
// share of its disc seen, none through the gate's stone, the land, the leaves; its light spread from the bright sky round it, past the crowns.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { SUN_SEEN, SUN_SPOTS, inWindow, spotsOf } from '../src/tuner/camera/sunSeen.ts';
import { SHAFTS, sunIsUp, sunOnWindow } from '../src/tuner/camera/sunShafts.ts';
import { DETAIL_DEFAULTS, PRESETS } from '../src/tuner/camera/detail.ts';

const read = (name: string) => readFileSync(new URL(`../src/tuner/camera/${name}`, import.meta.url), 'utf8');
type V3 = [number, number, number];
const unit = (v: V3): V3 => {
  const l = Math.hypot(...v);
  return [v[0] / l, v[1] / l, v[2] / l];
};
// A view looking along -z, 60° high, 16:9 (column-major, as the frame's).
const f = 1 / Math.tan(Math.PI / 6);
const SEE = [f / (16 / 9), 0, 0, 0, 0, f, 0, 0, 0, 0, -1.0001, -1, 0, 0, -0.2, 0];

describe('how much of the sun is seen', () => {
  it('asks at points spread over its disc, all within it, none twice', () => {
    expect(SUN_SPOTS).toHaveLength(SUN_SEEN.points);
    for (const [a, b] of SUN_SPOTS) expect(Math.hypot(a, b)).toBeLessThanOrEqual(SUN_SEEN.out + 1e-9);
    expect(new Set(SUN_SPOTS.map(([a, b]) => `${a.toFixed(4)},${b.toFixed(4)}`)).size).toBe(SUN_SEEN.points);
    const sun = unit([0.5, 0.37, 0.78]);
    for (const w of spotsOf(sun, 0.0044)) {
      expect(Math.hypot(...w)).toBeCloseTo(1, 9);
      expect(Math.acos(Math.min(1, w[0] * sun[0] + w[1] * sun[1] + w[2] * sun[2]))).toBeLessThanOrEqual(0.0044 * SUN_SEEN.out + 1e-6);
    }
  });

  it('only while the sun is in the window', () => {
    expect(inWindow(SEE, [0, 0.2, -1])).toBe(true);
    expect(inWindow(SEE, [0, 0, 1])).toBe(false);
    expect(inWindow(SEE, unit([3, 0, -1]))).toBe(false);
  });

  it('just before the sky, so that the sky does not hide it and all else does', () => {
    const point = Number(/gl_Position = vec4\(c\.xy, ([\d.]+) \* c\.w, c\.w\)/.exec(read('sunSeen.ts'))![1]);
    // (The sky's depth one constant, the land kept before it too: glTrial.ts LAND_DEEPEST.)
    expect(read('glSky360.ts')).toContain('gl_Position = vec4(a_at, ${SKY_DEPTH}, 1.0);');
    const sky = Number(/export const SKY_DEPTH = ([\d.]+);/.exec(read('glSky360.ts'))![1]);
    expect(point).toBeLessThan(sky);
    expect(sky - point).toBeLessThan(1e-4);
  });

  it("its glare in the eye held to it, read after all that stands is drawn, before the gate's lights", () => {
    expect(read('glSky360.ts')).toMatch(/\(1 - look\.overcast\.opacity\) \* \(1 - 0\.98 \* eclipsed\) \* veiled\(sun\[1\]\) \* this\.sunSeen \* this\.glareInView\(sun\)\);/);
    const trial = read('glTrial.ts');
    expect(trial).toContain('this.sky.sunSeen = this.sunSeen.seen;');
    const [far, measured, bare] = ['this.all(far!', 'this.sunSeen.measure(seeSun', '    if (bare) return;'].map((s) => trial.indexOf(s)) as [number, number, number];
    expect(far).toBeGreaterThan(0);
    expect(measured).toBeGreaterThan(far);
    expect(bare).toBeGreaterThan(measured);
  });
});

describe('its light through the gaps of the crowns', () => {
  it('where the sun falls on the window, and how many pixels a radian is there; none behind the eye or far out of it', () => {
    const at = sunOnWindow(SEE, [0, 0, -1], 720)!;
    expect(at.x).toBeCloseTo(0.5, 9);
    expect(at.y).toBeCloseTo(0.5, 9);
    expect(at.perRad).toBeCloseTo(f * 360, 6);
    const a = 0.05;
    expect(sunOnWindow(SEE, [0, Math.sin(a), -Math.cos(a)], 720)!.y).toBeCloseTo(0.5 + (Math.tan(a) * f) / 2, 9);
    expect(sunOnWindow(SEE, [0, 0, 1], 720)).toBeNull();
    expect(sunOnWindow(SEE, unit([20, 0, -1]), 720)).toBeNull();
    expect(sunOnWindow(SEE, unit([(1 + SHAFTS.out) * (16 / 9) / f, 0, -1]), 720)).not.toBeNull();
  });
  it('are drawn while the sun is over the planet\'s edge: over the horizon from the ground, anywhere but behind it from out in space', () => {
    expect([0.5, 0, -0.019, -0.021, -0.5].map((sine) => sunIsUp(sine))).toEqual([true, true, true, false, false]);
    // (Some 15 radii out, the planet under one 4 degrees from its middle to its edge: the sun by that edge, its height's sine -0.994, in plain view.)
    expect(sunIsUp(-0.9938, 14.6)).toBe(true);
    // (400 km over an Earth its edge is 20 degrees under the level.)
    expect([-0.3, -0.4].map((sine) => sunIsUp(sine, 400 / 6371))).toEqual([true, false]);
  });

  it('a setting: none on Low, full from Medium up', () => {
    expect(PRESETS.Low.shafts).toBe(0);
    for (const p of ['Medium', 'High', 'Ultra'] as const) expect(PRESETS[p].shafts).toBe(100);
    expect(DETAIL_DEFAULTS.shafts).toBe(100);
    expect(SHAFTS.bright[0]).toBeLessThan(SHAFTS.bright[1]);
  });

  it("the canvas's frame read once and resolved at its own size, the card asked about its format once alone", () => {
    const shafts = read('sunShafts.ts');
    expect(shafts).toContain('if (!this.checked) while (gl.getError() !== gl.NO_ERROR);');
    expect(shafts.match(/gl\.getError\(\)/g)).toHaveLength(2);
    expect(shafts).toContain('this.samples ??= gl.getParameter(gl.SAMPLES)');
    // (The format tried first by the canvas's own settings: no error logged where the canvas has no alpha, as in Chrome and Edge.)
    expect(shafts).toContain('this.rgb ??= gl.getContextAttributes()?.alpha === false;');
  });
});
