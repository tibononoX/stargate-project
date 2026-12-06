// The bloom (lib/glBloom.ts, the owner's choice of 2026-12-05: from the lights alone): its numbers, and which parts of
// the scene give their light to it. No WebGL in the tests: the sources are read, as hooks.test.ts does.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { BLOOM_LEVELS, bloomStrength } from '../src/lib/glBloom.ts';
import { CHEVRON_BLOOM } from '../src/lib/glGate.ts';
import { HORIZON_BLOOM } from '../src/features/gate/EventHorizon.tsx';

const src = (path: string) => readFileSync(new URL(`../src/${path}`, import.meta.url), 'utf8');

describe('the bloom', () => {
  it('spreads at four sizes, the finest strongest', () => {
    expect(BLOOM_LEVELS).toHaveLength(4);
    for (let i = 1; i < BLOOM_LEVELS.length; i++) expect(BLOOM_LEVELS[i]).toBeLessThanOrEqual(BLOOM_LEVELS[i - 1]!);
  });

  it('grows in thick air, from clear to the thickest fog, and no further', () => {
    expect(bloomStrength(0)).toBe(1);
    expect(bloomStrength(0.5)).toBeGreaterThan(1);
    expect(bloomStrength(1)).toBeGreaterThan(bloomStrength(0.5));
    expect(bloomStrength(3)).toBe(bloomStrength(1));
    expect(bloomStrength(-1)).toBe(1);
  });

  it('makes the lit chevrons bloom more than the event horizon (the owner: the horizon was too bloomy, the chevrons too little)', () => {
    expect(CHEVRON_BLOOM).toBeGreaterThan(HORIZON_BLOOM * 3);
    expect(HORIZON_BLOOM).toBeLessThan(0.5);
  });

  it('takes its light from the lights alone: the gate, the sun, the land, a cave', () => {
    expect(src('features/gate/EventHorizon.tsx')).toMatch(/emits: HORIZON_BLOOM/);
    expect(src('lib/glGate.ts')).toMatch(/weight: CHEVRON_BLOOM/);
    expect(src('lib/glSky.ts')).toMatch(/disc\.opacity \* sun\.light/);
    expect(src('lib/glLand.ts')).toMatch(/lights\.weight = LAND_BLOOM/);
    expect(src('features/GlBeam.tsx')).toMatch(/emits: BEAM_BLOOM/);
    expect(src('features/PlanetScene.tsx')).toMatch(/emits=\{realm === 'cavern' \? CAVE_SKY_BLOOM : 0\}/);
  });

  it('hides a light behind what lies in front of it (each layer laid over the lights behind, by its own cover)', () => {
    const compositor = src('lib/glCompositor.ts');
    expect(compositor).toMatch(/o = vec4\(e, u_add > 0\.5 \? 0\.0 : c\.a\)/);
    expect(compositor).toMatch(/gl\.blendFunc\(gl\.ONE, gl\.ONE_MINUS_SRC_ALPHA\);\s*this\.place\(l, this\.ul\)/);
  });

  it('replaces the halos drawn by hand, in the one canvas, and keeps the glows in the air (the air lit by them)', () => {
    const land = src('lib/glLand.ts');
    // Pass 1 (with the bloom) leaves out the halos (mode 4); pass 2 (the lights) also the glows in the air (mode 2).
    expect(land).toContain('if ((u_pass > 0 && mode == 4) || (u_pass == 2 && mode == 2)) discard;');
    expect(src('features/PlanetScene.tsx')).toMatch(/const glows: SceneItem\[\] = oneCanvas \? \[\] :/);
    expect(src('lib/glBeam.ts')).toMatch(/this\.surface\.lights \? 0 : b\.hole\.glare/);
  });
});
