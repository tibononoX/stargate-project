// The land's program in parts (src/tuner/camera/landParts.ts; the owner, 2026-12-15: "Can't you just split all our planets shaders to become modular?"): what a
// world has not written into its shader's text, by its kind alone; its near pieces' part and its far ones'.
import { readFileSync } from 'node:fs';
import { planetBody, seededPlanet, type Environment, type PlanetBody } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { AIR_FAR, AIR_NEAR, LIVING, PLANTS_ON, farFrom, forKind, kindKey, kindOf, type LandKind } from '../src/tuner/camera/landParts.ts';
import { airLayers } from '../src/tuner/camera/air.ts';
import { kitOf } from '../src/tuner/camera/kit.ts';
import { worldOfPlanet } from '../src/tuner/camera/otherWorld.ts';
import { BIG_FORMS } from '../src/tuner/camera/terrain.ts';

const source = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8');
const text = `uniform vec4 kit_;\n${PLANTS_ON}\n  a = kit_.x * kit_.y + kit_.z;\n${AIR_NEAR}\n  ${AIR_FAR}\n`;
const KINDS: LandKind[] = [LIVING, { dry: false, bare: true, airless: false }, { dry: true, bare: true, airless: false }, { dry: true, bare: true, airless: true }];

describe("the land's program by its kind of world", () => {
  it('has what a world has not written in, and nothing else changed', () => {
    expect(forKind(text, LIVING)).toBe(text);
    expect(forKind(text, KINDS[1]!)).toBe(text.replace('kit_.y', '1.0').replace('plantsOn_ = true', 'plantsOn_ = false'));
    expect(forKind(text, KINDS[2]!)).toContain('a = 1.0 * 1.0 + kit_.z;');
    expect(forKind(text, KINDS[2]!)).toContain(AIR_NEAR);
    // (Without air the eye's own glare is left, and nothing in the way.)
    const airless = forKind(text, KINDS[3]!);
    expect(airless).not.toContain('airAt(');
    expect(airless).not.toContain('airLight(');
    expect(airless).toContain('through_ = vec3(1.0);\n  vec4 v_air = vec4(glareAt(vec3(way.x, way.y, -way.z)), 0.0);');
    // (A line it stands for gone from the land's shader: said at once, not left in silence.)
    expect(() => forKind('void main() {}', KINDS[3]!)).toThrow('landParts.ts');
    expect(source('glTrial.ts')).toContain(AIR_NEAR.trim());
    // (Once a pixel from 3 km up, the same read in its picture first: airTable.ts.)
    expect(source('glTrial.ts')).toContain('${once ? AIR_ONCE : AIR_FAR}');
  });

  it('has nothing growing on a world without plants, nor any mist on one without air (the owner, 2026-12-15: "remove it from every world where nothing grows")', () => {
    for (const k of KINDS) expect(forKind(text, k).includes('const bool plantsOn_ = false;'), kindKey(k)).toBe(k.bare);
    // (An airless world, a Mars, a world of rain without plants: each is one; world 3000 is not.)
    const bareOf = (w: { env: Environment; body: PlanetBody }) => kindOf(kitOf(w.env, w.body), w.env.atmosphere.pressure);
    const gateOf = (seed: number) => ({ env: seededPlanet(seed), body: planetBody(seededPlanet(seed), seed) });
    expect(bareOf(worldOfPlanet(3000, 1)!)).toEqual({ dry: true, bare: true, airless: true });
    expect(bareOf(worldOfPlanet(3001, 3)!)).toEqual({ dry: true, bare: true, airless: false });
    expect(bareOf(gateOf(33))).toEqual({ dry: false, bare: true, airless: false });
    expect(bareOf(gateOf(3000))).toEqual(LIVING);
    // (Its ground near has its grass and its trees' litter by it alone: none, and neither the grass's texture nor its meadow's green.)
    const scene = source('glTrial.ts');
    expect(scene).toContain('${PLANTS_ON}\nvec3 nearGround(');
    expect(scene).toMatch(/vec4 turf = vec4\(0\.0\);\n {2}if \(plantsOn_\) \{\n {4}turf = turfAt\(q, p\);/);
    expect(scene).toContain('float grown = turf.x * ');
    expect(scene).toContain('mix(1.0 - soil_, grown_g * (1.0 - under_g * (1.0 - gOver)), gNear)');
    // (What stands on it the same: the valleys' mist is of its air, none of it where its gas takes nothing.)
    expect(source('glsl.ts')).toContain('float low = u_hazeGas.b > 0.0 ? mist * exp(-max(0.0, at.y + 110.0) / 120.0) : 0.0;');
    const { env, body } = worldOfPlanet(3000, 1)!;
    expect(env.atmosphere.pressure).toBe(0);
    expect(airLayers(env, body.scaleHeight * 1000, body.radiusKm * 1000).gasTakes).toEqual([0, 0, 0]);
    // (The thinnest there is, a Mars's, has some.)
    const thin = { ...env, atmosphere: { ...env.atmosphere, pressure: 0.003 } };
    expect(airLayers(thin, 8000, body.radiusKm * 1000).gasTakes[2]).toBeGreaterThan(0);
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
    expect(scene).toContain("finerGlsl(cover === 5, once, range !== 'near' && !once)");
    // (And the land's own for the view from 3 km up, one of the biggest, only once the first view is shown: docs/frame-rate-plan/05.)
    expect(source('CameraTrial.tsx')).toMatch(/setPreparing\(false\);\n\s+drawnAt = now;\n.*\n\s+r\.askOnce\(\);/);
    // (Its relief's step cut from the same source: glLandOnce.ts reliefPass.)
    expect(scene.match(/onceSource\(/g)!.length).toBe(4);
    expect(scene.match(/onceRelief\(/g)!.length).toBe(3);
    // (The old land gone, its programs, its mesh and its switch: the owner, 2026-12-15, "check if there's old settings not needed anymore".)
    for (const f of ['glTrial.ts', 'land.ts', 'detail.ts', 'CameraTrial.tsx', 'glSky360.ts', 'globeGlsl.ts']) expect(source(f), f).not.toMatch(/terrain=old|KIND\.ground|oldLand|u_flatLand/);
    expect(source('glTerrain.ts')).toContain('Number(a.depth <= deep) - Number(b.depth <= deep) || a.near - b.near');
    const held = source('heldWorlds.ts');
    expect(held).toContain('const [air, land] = [airAhead(asked), this.r.landAhead(kindAhead(asked))];');
    expect(held).toContain('ready: () => air() && land(),');
    expect(held).toContain('if (!h.world && h.ahead?.ready() && h.ready()) {');
  });
});
