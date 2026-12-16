// The air between an eye high up and the land, kept in a small picture (tuner/camera/airTable.ts): where its points lie, and how the scene draws and reads it.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { AIR_FAR_FROM, AIR_FAR_FS, AIR_FAR_GLSL, AIR_FAR_ROWS, AIR_FAR_TABLE, airReach } from '../src/tuner/camera/airTable.ts';
import { AIR_FAR, AIR_ONCE, LIVING, forKind } from '../src/tuner/camera/landParts.ts';

const read = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');

describe('the air between an eye high up and the land', () => {
  it('holds every land it may see: from straight down on the highest to the last peak over the horizon', () => {
    for (const radius of [370_000, 1_250_000, 6_371_000]) for (const y of [700, 3000, 12_000, 37_000, 400_000]) {
      const [near, far] = airReach(y, radius);
      const high = AIR_FAR_TABLE.low + AIR_FAR_TABLE.each * (AIR_FAR_TABLE.heights - 1);
      expect(high).toBeGreaterThan(9000);
      expect(near).toBeLessThanOrEqual(Math.max(300, y - 9000));
      expect(far).toBeGreaterThan(Math.sqrt(y * (2 * radius + y)) + Math.sqrt(9000 * (2 * radius + 9000)));
      // (Two of its distances in a row never more than a fifth apart: the air changes little between them.)
      expect((far / near) ** (1 / (AIR_FAR_TABLE.away - 1)), `${radius} ${y}`).toBeLessThan(1.2);
    }
  });

  it('takes the same steps as the land did at every pixel, which are kept for an eye that has none', () => {
    expect(AIR_FAR_FS('', '')).toContain(AIR_FAR.replace('inAir', 'light'));
    expect(AIR_ONCE).toContain(AIR_FAR);
    expect(AIR_FAR_ROWS).toBe(2 * AIR_FAR_TABLE.away * AIR_FAR_TABLE.heights);
    expect(AIR_FAR_GLSL).toContain('uniform highp sampler2D u_farAirs;');
    // (A world without air: none of it worked out.)
    const text = `const bool plantsOn_ = true;\nkit_.x kit_.y\n  vec4 v_air = airAt(v_at, way, off, home, through_);\n${AIR_ONCE}`;
    expect(forKind(text, { ...LIVING, airless: true })).not.toContain('airLight(');
  });

  it('is drawn each beat for the eye it is read by, as high as the land is coloured once a pixel, and by no other', () => {
    expect(Number(/const ONCE_FROM = (\d+);/.exec(read('glTrial.ts'))![1])).toBe(AIR_FAR_FROM);
    const sky = read('glSky360.ts');
    expect(sky).toContain('    this.drawFarAir(air);\n    gl.bindVertexArray(null);');
    expect(sky).toContain('t && aloft && t.of === aloft ? 1 : 0');
    expect(read('glTrial.ts')).toContain('${once ? AIR_ONCE : AIR_FAR}');
  });
});
