// One ground at every distance (docs/land-up-close-plan/10-one-ground-at-every-distance.md, phase 1): the ground at one's feet built over the far
// land's own colours, its grass and blades averaging to the far land's meadow (their strewn shapes worked out here as the card draws them), the land
// lit in its big forms' bands at every distance, and its patch maker reading every height at one call (its compile). No WebGL: the sources are read.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { SLOPES_AT_GLSL, SLOPES_NORMAL_GLSL } from '../src/tuner/camera/glLandOnce.ts';
import { BLADE_MEAN, GRASS_BLADE, GRASS_UNDER, STREWN_COVER } from '../src/tuner/camera/glTrial.ts';
import { BIG_FORMS } from '../src/tuner/camera/terrain.ts';
import { MAKER_FS } from '../src/tuner/camera/terrainGlsl.ts';

const trial = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8').replace(/\r\n/g, '\n');

// turf.ts's hash (mix_, one), as the card has it: 32-bit unsigned arithmetic.
function one(x: number, y: number, n: number): number {
  let h = (Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(n, 1274126177)) >>> 0;
  h = Math.imul(h ^ (h >>> 13), 1103515245) >>> 0;
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
/** glTrial.ts strewn, its pixel far smaller than its shapes: whether one is drawn at p (its chance over a quarter), its chance, its half. */
function strewn(px: number, py: number, size: number, narrow: number, n: number): { drawn: boolean; y: number; z: number } {
  const t = n;
  const x = (px * Math.cos(t) - py * Math.sin(t)) / size;
  const y = (px * Math.sin(t) + py * Math.cos(t)) / size;
  const [ix, iy] = [Math.floor(x), Math.floor(y)];
  const r = [one(ix, iy, n), one(ix, iy, n + 50), one(ix, iy, n + 90)];
  let qx = x - ix - 0.5 - 0.34 * (r[0]! - 0.5);
  let qy = y - iy - 0.5 - 0.34 * (r[1]! - 0.5);
  const a = r[2]! * 6.283;
  [qx, qy] = [qx * Math.cos(a) + qy * Math.sin(a), qy * Math.cos(a) - qx * Math.sin(a)];
  const w = narrow * (1 - Math.pow(Math.abs(qx) / (0.2 + 0.12 * r[0]!), 1.6));
  const sy = r[0]! * 0.5 + r[1]! * 0.5;
  return { drawn: w - Math.abs(qy) > 0 && sy >= 0.25, y: sy, z: qy >= 0 ? 1 : 0 };
}

describe('one ground at every distance', () => {
  it("has its grass and its blades together the far land's meadow on the whole, by how much its strewn shapes cover", () => {
    // (A meadow in full: every shape a blade. Its three sizes over the same place, one over another, as nearGround lays them.)
    let random = 7;
    const next = () => ((random = (Math.imul(random, 1103515245) + 12345) >>> 0) / 4294967296);
    let covered = 0;
    let shade = 0;
    let blades = 0;
    let bladeShade = 0;
    const N = 200_000;
    for (let i = 0; i < N; i++) {
      const [x, y] = [next() * 400 - 200, next() * 400 - 200];
      let c = GRASS_UNDER;
      let any = false;
      for (const s of [strewn(x, y, 0.25, 0.1, 61), strewn(x, y, 0.16, 0.11, 62), strewn(x + 3.1, y + 3.1, 0.1, 0.13, 63)]) {
        if (!s.drawn) continue;
        any = true;
        const f = 0.74 + 0.36 * s.y + 0.07 * s.z;
        c = GRASS_BLADE * f;
        blades++;
        bladeShade += f;
      }
      if (any) covered++;
      shade += c;
    }
    expect(covered / N).toBeCloseTo(STREWN_COVER, 2);
    expect(bladeShade / blades).toBeCloseTo(BLADE_MEAN, 2);
    // (Its mean the meadow's within half a percent: no step where it fades into the far land.)
    expect(Math.abs(shade / N - 1)).toBeLessThan(0.005);
  });

  it("builds the ground at one's feet over the far land's own covers, snow, rock and woods", () => {
    for (const d of ['#define COVER_SNOW cw0_', '#define COVER_ROCK cw1_', '#define WOODED_ woodedC_', '#define SNOW_NOW snowNow_']) expect(trial).toContain(d);
    const near = trial.slice(trial.indexOf('vec3 nearGround('), trial.indexOf('// Whoever walks'));
    for (const step of ['turf.y = woodAt(q, p, STAND_) * WOODED_;', 'mix(c, rock, COVER_ROCK)', 'mix(c, snow, COVER_SNOW)', 'SNOW_NOW * mix(1.0, 0.55, wood)', 'meadow_', 'stone_', 'soil_'])
      expect(near, step).toContain(step);
    // (Its tones and lines worked out once a pixel for both, out of their branches: basesAt.)
    expect(trial).toContain('basesAt(q_, nrm);');
    expect(trial).not.toContain('max((l).y, snowNow_)');
  });

  it('lights the land in the bands of its big forms at every distance, what is finer softly over them', () => {
    expect(trial).toContain('float big_ = dot(mesh, u_sunTo);');
    // (No plain light of its own for the ground near the eye any more, crossfaded into the far land's.)
    expect(trial).not.toContain('lit = mix(lit, min(1.7, max(0.0, facing) / level), ground_)');
    expect(trial).not.toContain("mix(1.0, 0.45, ground_)");
    // Its big forms' slopes kept beside its own, by the patch maker's second height and slope: as a mesh BIG_FORMS apart holds them.
    expect(BIG_FORMS).toBeGreaterThan(0);
    expect(SLOPES_AT_GLSL).toContain('.rg');
    expect(SLOPES_NORMAL_GLSL).toContain('mesh = normalize(');
    expect(MAKER_FS).toContain('o = uvec4(slopeAt(t, false), slopeAt(t, true), 0u, 0u);');
  });

  it('reads every height of its patch maker at one call of landAt, its relief compiled once', () => {
    // (Five calls had been five copies of the relief on Windows' compiler, 11 s; one, under 2 s: 2026-12-11.)
    expect(MAKER_FS.split('landAt(').length - 1).toBe(2);
    expect(MAKER_FS).toContain('for (int i = 0; i < 3 + u_zero; i++)');
  });
});
