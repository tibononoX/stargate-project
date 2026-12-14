// The system's other planets' air in Play in 3D's sky (docs/real-sky-plan/08 phase 3; src/tuner/camera/planetAir.ts, neighbours.ts airOf, glSky360.ts):
// each one's own air from its layers, a thick one's over its deck alone; its light laid over its disc and round its limb as its air lays it (its ground
// seen through it, its air's own light, its terminator soft, its limb lit), all of it on the whole; the shader the same as its twin here.
import { readFileSync } from 'node:fs';
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { airLayers } from '../src/tuner/camera/air.ts';
import { lambertPhase, type V3 } from '../src/tuner/camera/heavens.ts';
import { airOf, DECK_TOP, neighboursOf, THICK_CLOUDS, type Neighbour } from '../src/tuner/camera/neighbours.ts';
import { AIR_REACH, faceAir, faceLight, limbLight, reachOf, spreadOf, type PlanetAir } from '../src/tuner/camera/planetAir.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
const DEG = Math.PI / 180;

/** Every rocky other planet of the first 150 worlds' systems. */
const ROCKY: Neighbour[] = [];
for (let seed = 1; seed <= 150; seed++) {
  const env = seededPlanet(seed);
  for (const n of neighboursOf(starSystem(env, seed), env, seed)) if (n.own) ROCKY.push(n);
}
const kind = (air: string) => ROCKY.find((n) => n.map.air === air && n.air)!;
const [earthlike, thin, thick, hazy] = [kind('earthlike'), kind('thin'), kind('thick'), kind('hazy')];
const bare = ROCKY.find((n) => !n.air)!;
/** Its light at a place of its face, the eye looking straight down at it from `view` degrees off its middle, its sun `sun` degrees over it there. */
const at = (n: Neighbour, ground: V3, mu: number, mu0: number, c = -1) => faceLight(n.air, false, ground, mu, mu0, c);
const blueOverRed = (c: V3) => c[2] / c[0];

describe('the other planets\' air (phase 3)', () => {
  it('is each one\'s own, from its layers: none airless; a thick air\'s over its cloud deck alone; their decks as heavens.ts has their clouds', () => {
    expect(bare.air).toBeNull();
    for (const n of [earthlike, thin, thick, hazy]) {
      const a = n.air!;
      const own = n.own!;
      const layers = airLayers(own.env, own.body.scaleHeight * 1000, own.body.radiusKm * 1000);
      const over = own.env.atmosphere.pressure >= 8 ? DECK_TOP / own.env.atmosphere.pressure : 1;
      for (let c = 0; c < 3; c++) {
        expect(a.rayleigh[c]).toBeCloseTo(layers.gasScatters[c]! * layers.gas * over, 12);
        // (What it takes, all it scatters and more: what it swallows.)
        expect(a.takes[c]! + 1e-12).toBeGreaterThanOrEqual(a.rayleigh[c]! + a.mie[c]!);
      }
      // (As high as its layers that scatter: between the lowest and the highest of them.)
      expect(a.height).toBeGreaterThanOrEqual(Math.min(layers.gas, layers.dust, layers.haze) - 1e-12);
      expect(a.height).toBeLessThanOrEqual(Math.max(layers.gas, layers.dust, layers.haze) + 1e-12);
      expect(a.clouds).toBe(own.env.atmosphere.clouds);
      expect(reachOf(a)).toBeCloseTo(1 + AIR_REACH * a.height, 12);
    }
    // (A Venus's deck 40 deep, (1 - g) tau / (2 + (1 - g) tau): 0.75 alone; the Earth's 3.7 on the mean, 0.22.)
    expect(thick.air!.deck).toBeCloseTo((0.15 * THICK_CLOUDS) / (2 + 0.15 * THICK_CLOUDS), 9);
    expect(earthlike.air!.deck).toBeCloseTo((0.15 * 3.7) / (2 + 0.15 * 3.7), 9);
    expect(airOf(bare.own!.env, bare.own!.body)).toBeNull();
  });

  it('lays all of its light over its disc and round it, by its phase: a plain ball as Lambert\'s (as before), an airless one as the Moon\'s', () => {
    const g: V3 = [0.3, 0.2, 0.1];
    for (const deg of [0, 45, 90, 135]) {
      const s = spreadOf(null, true, g, deg * DEG);
      for (let c = 0; c < 3; c++) expect(s[c]! / ((g[c]! * (2 / 3) * lambertPhase(deg * DEG)) / Math.PI) - 1).toBeLessThan(0.01);
    }
    // Airless, as bright to its rim as it is full (Lommel and Seeliger's, as the sky draws its moons): its whole g / 8 pi.
    const full = [1, 0.5, 0.1].map((mu) => at(bare, g, mu, mu)[1]);
    expect(full[1]! / full[0]!).toBeCloseTo(1, 9);
    expect(full[2]! / full[0]!).toBeCloseTo(1, 9);
    expect(spreadOf(null, false, g, 0)[1] / (g[1] / (8 * Math.PI)) - 1).toBeLessThan(0.01);
  });

  it("shows its air: an Earth's blue over a dark sea and its bright limb, a Venus's deck white and nearly a Lambert ball's, a Mars's ground through its dust, a Titan's hidden", () => {
    const white: V3 = [0.8, 0.8, 0.8];
    const dark: V3 = [0.05, 0.05, 0.05];
    // (Full, over a dark sea: its air's own light blue, Rayleigh's; its middle bluer than its ground, under its clouds' veil (a share of white); near its
    // rim its air brighter than a Lambert ball's ground would be there, a tenth of its middle's.)
    expect(blueOverRed(faceAir(earthlike.air!, 1, 1, -1))).toBeGreaterThan(2);
    expect(blueOverRed(at(earthlike, dark, 1, 1))).toBeGreaterThan(1.15);
    expect(at(earthlike, dark, 0.1, 0.1)[2] / at(earthlike, dark, 1, 1)[2]).toBeGreaterThan(0.5);
    // (A white ground under an Earth's air stays near white seen straight down: what its air scatters goes on, bounced between them.)
    expect(blueOverRed(at(earthlike, white, 1, 1))).toBeGreaterThan(0.8);
    const venus = at(thick, white, 1, 1);
    expect(Math.abs(blueOverRed(venus) - 1)).toBeLessThan(0.1);
    expect(at(thick, white, 0.3, 0.3)[1] / venus[1]).toBeGreaterThan(0.2);
    expect(at(thick, white, 0.3, 0.3)[1] / venus[1]).toBeLessThan(0.45);
    // (How much its face changes from a dark ground to a white one: a Mars's most of it; under a Venus's deck little (its 40 deep, by two streams, lets a
    // quarter of the light down, so a white ground shows a little); under a Titan's haze less than a Mars's.)
    const shows = (n: Neighbour) => (at(n, white, 1, 1)[1] - at(n, dark, 1, 1)[1]) / at(n, white, 1, 1)[1];
    expect(shows(thin)).toBeGreaterThan(0.75);
    expect(shows(thick)).toBeLessThan(0.2);
    expect(shows(hazy)).toBeLessThan(shows(thin));
  });

  it('has a soft terminator, its high air lit a while past it; its limb lit from behind brighter than from the front where its haze sends light on', () => {
    const g: V3 = [0.2, 0.2, 0.2];
    for (const n of [earthlike, thin, thick, hazy]) {
      const [before, after] = [at(n, g, 0.6, 0.001, 0)[1], at(n, g, 0.6, -0.01, 0)[1]];
      expect(after).toBeGreaterThan(0);
      // (No step at its terminator: the air just past it as lit as just before it, within three times.)
      expect(after / before).toBeGreaterThan(1 / 3);
      expect(after / before).toBeLessThan(3);
    }
    expect(at(bare, g, 0.6, -0.01, 0)[1]).toBe(0);
    // (A Titan's limb some scale heights up: lit from behind, its haze's light sent on to the eye, far brighter than lit from the front.)
    const a = hazy.air!;
    const q = 1 + 5 * a.height;
    expect(limbLight(a, q, 0, 0.95)[0]).toBeGreaterThan(3 * limbLight(a, q, 0, -0.95)[0]);
    // (None past its reach.)
    expect(limbLight(a, reachOf(a) + 1e-6, 0, 0.95)).toEqual([0, 0, 0]);
  });

  it('is drawn by the sky as its twin here: its row of the planets\' airs, its whole over its disc, its limb past it', () => {
    const sky = source('glSky360.ts');
    const air = source('planetAir.ts');
    expect(sky).toContain('${PLANET_AIR_GLSL}');
    expect(sky).toContain('uniform highp sampler2D u_planetAirs;');
    expect(sky).toContain('face_ = whole_ * planetFace(a0_, a1_, a2_, a3_.w, g_ * lit_, mu_, dot(n_, s_), c_) * (1.0 - shade_);');
    expect(sky).toContain('beyond = beyond * (1.0 - disc_) + point_ * (1.0 - shown_) + face_ * disc_ + limb_ * (1.0 - disc_) * shown_;');
    // (Each planet's row: its gas and height (0 airless, -1 a plain ball), its dust and haze and g, what it takes and its clouds, its ground's mean and its
    // deck, its whole and its ground's place.)
    expect(sky).toContain("...(a?.rayleigh ?? none), a ? a.height : p.lambert ? -1 : 0,");
    expect(sky).toContain('...p.spread, p.ground && grounds ? p.ground.slot : -1,');
    // (The twin's lines as the shader's.)
    expect(air).toContain('return planetScattered(a0, a1, a2, c) * m / (m + m1) * (1.0 - exp(-t * w.y * (m + m1)));');
    expect(air).toContain('return ((s[k]! * m) / (m + m1)) * (1 - Math.exp(-t * top * (m + m1)));');
    expect(air).toContain('return exp(-max(a2.rgb - a0.rgb - a1.rgb, vec3(0.0)) * m) * 2.0 / (2.0 + (a0.rgb + (1.0 - a1.w) * a1.rgb) * m);');
    expect(source('world.ts')).toContain('spread: spreadAt(n, alpha), reach: reachOf(air), shine, ground, near, far }];');
  });

  it('works out how its light lies over its disc once a phase step, kept for its world (world.ts spreadAt), off the frame\'s way', () => {
    const world = source('world.ts');
    expect(world).toContain('const spreads = new WeakMap<AsDrawn, V3[]>();');
    expect(world).toContain('const step = (i: number) => (table[i] ??= spreadOf(n.air, n.lambert, n.mean, (i / SPREAD_STEPS) * Math.PI));');
    // (Some 1,900 places of its face and its limb a step: well under a frame's time even on a busy machine, its tests beside it.)
    const t0 = performance.now();
    for (let k = 0; k <= 48; k++) spreadOf(hazy.air as PlanetAir, false, hazy.mean, (k / 48) * Math.PI);
    expect((performance.now() - t0) / 49).toBeLessThan(50);
  });
});
