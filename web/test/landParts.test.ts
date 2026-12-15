// The land's program in parts (src/tuner/camera/landParts.ts; the owner, 2026-12-15: "Can't you just split all our planets shaders to become modular?"): what a
// world has not written into its shader's text, by its kind alone; its near pieces' part and its far ones'.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { AIR_FAR, AIR_NEAR, LIVING, farFrom, forKind, kindKey, kindOf, type LandKind } from '../src/tuner/camera/landParts.ts';
import { BIG_FORMS } from '../src/tuner/camera/terrain.ts';

const source = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8');
const text = `uniform vec4 kit_;\n  a = kit_.x * kit_.y + kit_.z;\n${AIR_NEAR}\n  ${AIR_FAR}\n`;
const KINDS: LandKind[] = [LIVING, { dry: false, bare: true, airless: false }, { dry: true, bare: true, airless: false }, { dry: true, bare: true, airless: true }];

describe("the land's program by its kind of world", () => {
  it('has what a world has not written in, and nothing else changed', () => {
    expect(forKind(text, LIVING)).toBe(text);
    expect(forKind(text, KINDS[1]!)).toBe(text.replace('kit_.y', '1.0'));
    expect(forKind(text, KINDS[2]!)).toContain('a = 1.0 * 1.0 + kit_.z;');
    expect(forKind(text, KINDS[2]!)).toContain(AIR_NEAR);
    // (Without air the eye's own glare is left, and nothing in the way.)
    const airless = forKind(text, KINDS[3]!);
    expect(airless).not.toContain('airAt(');
    expect(airless).not.toContain('airLight(');
    expect(airless).toContain('vec4 v_air = vec4(glareAt(vec3(way.x, way.y, -way.z)), 1.0 - through_.x);');
    // (And the mist of the valleys as airAt has it, where there is nothing else in the way: the same picture.)
    expect(source('glsl.ts')).toContain('float low = mist * exp(-max(0.0, at.y + 110.0) / 120.0);');
    expect(source('glsl.ts')).toContain('max(0.0, off - 220.0) * low / 4200.0');
    expect(airless).toContain('exp(-max(0.0, off - 220.0) * home * exp(-max(0.0, v_at.y + 110.0) / 120.0) / 4200.0)');
    // (A line it stands for gone from the land's shader: said at once, not left in silence.)
    expect(() => forKind('void main() {}', KINDS[3]!)).toThrow('landParts.ts');
    expect(source('glTrial.ts')).toContain(AIR_NEAR.trim());
    expect(source('glTrial.ts')).toContain(AIR_FAR);
  });

  it('is told by its kind alone: a handful of texts, however many worlds', () => {
    expect(new Set(KINDS.map(kindKey)).size).toBe(KINDS.length);
    expect(kindKey(LIVING)).toBe('living');
    expect(kindOf({ water: true, plants: true }, 1)).toEqual(LIVING);
    expect(kindOf({ water: false, plants: false }, 0)).toEqual(KINDS[3]);
    // (The thinnest air is air.)
    expect(kindOf({ water: false, plants: false }, 1e-6)).toEqual(KINDS[2]);
  });

  it('gives its far part the pieces that may show relief finer than their mesh, and those alone', () => {
    for (const radius of [8_410_000, 6_371_000, 1_737_000, 350_000]) {
      const spacing = (d: number) => (2 * radius) / 3 / 32 / 2 ** d;
      const deep = farFrom(spacing, BIG_FORMS);
      expect(spacing(deep), `${radius}`).toBeGreaterThan(BIG_FORMS);
      expect(spacing(deep + 1), `${radius}`).toBeLessThanOrEqual(BIG_FORMS);
    }
  });

  it('so in the scene: both parts drawn, the next kind of world asked for as the ship heads there, gone over to only once there', () => {
    const scene = source('glTrial.ts');
    expect(scene).toContain("([[this.nearLandBy, 'near'], [this.main.far, 'far']] as const)");
    expect(scene).toContain("${range === 'far' ? '' : '    if (off < u_nearGround.y) c = nearGround(");
    expect(scene).toContain("finerGlsl(cover === 5, once, range !== 'near')");
    // (And the land's own for the view from 3 km up, one of the biggest, only once the first view is shown: docs/frame-rate-plan/05.)
    expect(source('CameraTrial.tsx')).toMatch(/setPreparing\(false\);\n\s+drawnAt = now;\n.*\n\s+r\.askOnce\(\);/);
    expect(scene.match(/onceSource\(/g)!.length).toBe(3);
    // (The old land gone, its programs, its mesh and its switch: the owner, 2026-12-15, "check if there's old settings not needed anymore".)
    for (const f of ['glTrial.ts', 'land.ts', 'detail.ts', 'CameraTrial.tsx', 'glSky360.ts', 'globeGlsl.ts']) expect(source(f), f).not.toMatch(/terrain=old|KIND\.ground|oldLand|u_flatLand/);
    expect(source('glTerrain.ts')).toContain('Number(a.depth <= deep) - Number(b.depth <= deep) || a.near - b.near');
    const page = source('CameraTrial.tsx');
    expect(page).toContain('land: r?.landAhead(kindAhead(w)) ?? (() => true)');
    expect(page).toContain('madeAhead.air() && madeAhead.land() && held.near < held.over');
  });
});
