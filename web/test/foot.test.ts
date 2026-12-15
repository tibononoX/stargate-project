// What stands on the ground takes its ground at its foot, and a rock lies sunk in it (src/tuner/camera/foot.ts; the owner's requests, 2026-12-13).
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { COVERS } from '../src/tuner/camera/cover.ts';
import { CONTACT_STONE, FOOT, FOOT_GLSL, FOOT_PLAIN_GLSL, footMaterial, footShare, landsGround, SINK, sunkOf } from '../src/tuner/camera/foot.ts';
import { MATERIALS } from '../src/tuner/camera/groundPaint.ts';

const read = (path: string) => readFileSync(new URL(`../src/${path}`, import.meta.url), 'utf8');

describe("a thing's foot in its ground", () => {
  it('its ground the most at its foot, none past how high it climbs, never all of it', () => {
    expect(footShare(0, 1, 0, 0)).toBeCloseTo(FOOT.much, 5);
    expect(footShare(0.01, 1, 0, 0)).toBeGreaterThan(footShare(0.15, 1, 0, 0));
    expect(footShare(FOOT.most + 0.01, 10, 0, 0)).toBe(0);
    for (const over of [0, 0.05, 0.1, 0.2]) expect(footShare(over, 1, 0, 0)).toBeLessThan(1);
  });

  it('climbing higher on a bigger thing, within its least and most, and where it faces up', () => {
    expect(footShare(0.1, 2, 0, 0)).toBeGreaterThan(footShare(0.1, 0.4, 0, 0));
    expect(footShare(0.035, 0.2, 0, 0)).toBeGreaterThan(0);
    // (A pebble's no higher than a third of it, or it would be its ground's colour whole: FOOT.pebble.)
    expect(footShare(0.02, 0.04, 0, 0)).toBe(0);
    expect(footShare(0.002, 0.04, 0, 0)).toBeGreaterThan(0);
    expect(footShare(0.3, 1, 1, 0)).toBeGreaterThan(footShare(0.3, 1, 0, 0));
  });

  it('its edge ragged, never a line: the same height covered or not by its noise', () => {
    expect(footShare(0.15, 1, 0, -0.5)).toBeGreaterThan(footShare(0.15, 1, 0, 0.5));
  });

  it('its ground the one its cover lays most, of the painted materials', () => {
    for (const c of COVERS) expect(MATERIALS).toContain(footMaterial(c));
    expect(footMaterial('meadows')).toBe('grass');
    expect(footMaterial('woods')).toBe('litter');
    expect(footMaterial('desert')).toBe('sand');
    expect(footMaterial('ice')).toBe('snow');
    expect(FOOT_GLSL).toContain(`if (cover == ${COVERS.indexOf('desert')}) return ${MATERIALS.indexOf('sand')};`);
  });

  it("drawn so in Play in 3D's things, its gate and DHD, and the model viewer's rocks", () => {
    const trial = read('tuner/camera/glTrial.ts');
    expect(trial).toMatch(/kind === KIND\.thing \? ROCK_HERE \+ FOOT_HERE/);
    expect(trial).toMatch(/c = mix\(c, v_ground\.rgb \* grain_, foot_\);/);
    expect(read('tuner/camera/thingsGlsl.ts')).toMatch(/v_over = vec2\(at\.y - a_place\.y/);
    const gate = read('tuner/camera/gateWorld.ts');
    expect(gate.match(/c = footed\(aged\(c, v_world,/g)).toHaveLength(2);
    // (The gate's weathering follows its corners: the feet of its walls, its steps (gateWorld.ts gateHollow).)
    expect(gate).toMatch(/float hollow_ = gateHollow\(v_at, n\);/);
    expect(gate).toMatch(/if \(u\.u_foot\) gl\.uniform4f\(u\.u_foot, \.\.\.this\.foot, high\);/);
    expect(gate.match(/this\.footOn\(u, /g)).toHaveLength(2);
    expect(FOOT_PLAIN_GLSL).toContain('vec3 aged(');
    expect(FOOT_PLAIN_GLSL).toContain('vec3 footed(');
    // (Its colour the land's own there: its covers' tones, as the land draws them.)
    expect(trial).toMatch(/this\.gate\.foot = this\.groundAtGate\(v\.colors\.floor, rock, grass\);/);
    expect(trial).toMatch(/coversAt\(0, 0, 0, 0\)/);
    expect(read('tuner/rocks/glRocks.ts')).toMatch(/col = mix\(col, groundHere\(flat_\)/);
  });
});

describe('a rock sunk in its ground', () => {
  it('the worn ones the deepest, the broken ones a little, a low one less than a boulder', () => {
    expect(sunkOf('worn', SINK.high, 1)).toBeCloseTo(SINK.worn[1], 5);
    expect(sunkOf('worn', SINK.high, 1)).toBeGreaterThan(sunkOf('broken', SINK.high, 1));
    expect(sunkOf('worn', 0.17, 1)).toBeLessThan(sunkOf('worn', SINK.high, 1));
    expect(sunkOf('broken', SINK.high, 0)).toBe(0);
  });

  it('in Play in 3D as in the viewer, its shadow too, and no shadow of what lies under', () => {
    const vs = read('tuner/camera/thingsGlsl.ts');
    expect(vs).toMatch(/at\.y -= sunkOf\(kind, a_place\.xz\) \* a_place\.w;/);
    // (Not in a branch the shadows' vertex shader leaves out.)
    expect(vs.indexOf('at.y -= sunkOf')).toBeLessThan(vs.indexOf("${depth ? '' : `  v_spot"));
    const viewer = read('tuner/rocks/glRocks.ts');
    expect(viewer).toMatch(/-sunkHere\(r\) \* r\.size/);
    expect(viewer).toMatch(/if \(v_world\.y < 0\.0\) discard;/);
  });
  it("gives the gate's and the DHD's feet the ground the land draws there, not a rock's foot's: a cold desert's soil, not its rocks' scree", () => {
    expect(landsGround('cold desert')).toBe('soil');
    expect(footMaterial('cold desert')).toBe('scree');
    expect(landsGround('ice')).toBe('snow');
    expect(landsGround('bare rock')).toBe('rock');
    expect(landsGround('woods')).toBe('litter');
    expect(landsGround('meadows')).toBe('grass');
    expect(landsGround('desert')).toBe('soil');
    expect(read('tuner/camera/glTrial.ts')).toContain('const lays = landsGround(COVERS[i]!);');
  });

  it('darkens their stone where it meets the ground, gone a few centimetres up', () => {
    expect(FOOT_PLAIN_GLSL).toContain('* (1.0 - ' + CONTACT_STONE.dark + ' * (1.0 - smoothstep(0.0, ' + CONTACT_STONE.high + ', over)));');
    expect(CONTACT_STONE.high).toBeLessThanOrEqual(0.1);
  });
});
