// The sky's light on the land (docs/real-sky-plan/05, phase 1; src/tuner/camera/skyLight.ts): from the world's own air, blue under the Earth's, reddish
// under Mars's by day, the twilight's once the star has set, none without air; and its table made on the graphics card as its twin has it.
import { ATMOSPHERE_PRESETS, seededPlanet, type Environment } from '@stargate/shared';
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { airLayers, MIST, mistAtEye, mistOf, mistVeil, sunLeft } from '../src/tuner/camera/air.ts';
import { manyTable, SKY_LIGHT, SKY_LIGHT_FS, SKY_LIGHT_GLSL, skyLightAt, skyLightHigh, skyLightSun } from '../src/tuner/camera/skyLight.ts';
import { atLeast, COVERS, N_COVERS, SAND_ALBEDO, TONES_EACH, tonesNow } from '../src/tuner/camera/cover.ts';
import { groundLight, reflects, starLight } from '../src/tuner/camera/light.ts';
import { albedoOf, dustPhase, heavensAt, lambertPhase, lawOf, MOON_ALBEDO, MOON_LAW, moonPhase, planetAlbedo, planetshine } from '../src/tuner/camera/heavens.ts';

const world = (preset: keyof typeof ATMOSPHERE_PRESETS, more: Partial<Environment['atmosphere']> = {}): Environment => ({
  ...seededPlanet(1),
  atmosphere: { ...ATMOSPHERE_PRESETS[preset].atmosphere, ...more },
});
const Y = (c: readonly number[]) => 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;
const earth = airLayers(world('earth'), 8000, 6_371_000);
const earthMany = manyTable(earth);
const source = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');

describe("the sky's light on the land", () => {
  it("is some 10 to 20 % of the light on level ground under the Earth's clear sky with the sun high (Iqbal 1983), and blue", () => {
    const sun = Math.sin((60 * Math.PI) / 180);
    const sky = skyLightAt(earth, 0, sun, earthMany);
    const direct = sunLeft(earth, 0, sun).map((v) => v * sun);
    const share = Y(sky) / (Y(sky) + Y(direct));
    expect(share).toBeGreaterThan(0.07);
    expect(share).toBeLessThan(0.22);
    expect(sky[2]).toBeGreaterThan(sky[1]);
    expect(sky[1]).toBeGreaterThan(sky[0]);
  });

  it('is all the light left once the star has set, and fades through the twilight', () => {
    const noon = Y(skyLightAt(earth, 0, 0.9, earthMany));
    const set = Math.sin((-3 * Math.PI) / 180);
    expect(Y(sunLeft(earth, 0, set))).toBe(0);
    const dusk = Y(skyLightAt(earth, 0, set, earthMany));
    expect(dusk).toBeGreaterThan(1e-4 * noon);
    expect(dusk).toBeLessThan(0.1 * noon);
    const night = Y(skyLightAt(earth, 0, Math.sin((-20 * Math.PI) / 180), earthMany));
    expect(night).toBeLessThan(0.01 * dusk);
  });

  it("is reddish by day under Mars's dusty air, where the Earth's is blue", () => {
    const mars = airLayers(world('mars'), 11_100, 3_389_500);
    const sky = skyLightAt(mars, 0, 0.7, manyTable(mars));
    expect(Y(sky)).toBeGreaterThan(0);
    expect(sky[0]).toBeGreaterThan(sky[2]);
  });

  it('is none at all without air', () => {
    const none = airLayers(world('earth', { pressure: 0 }), 0, 3_000_000);
    const sky = skyLightAt(none, 0, 0.8, manyTable(none));
    for (const c of sky) expect(c).toBeLessThan(1e-9);
  });

  it('is less high up, where less of the air is over the place', () => {
    expect(Y(skyLightAt(earth, 4000 / 6_371_000, 0.8, earthMany))).toBeLessThan(Y(skyLightAt(earth, 0, 0.8, earthMany)));
  });
});

describe('its table on the graphics card', () => {
  it('is read where it is written: the star’s height and the height laid as the air’s own table has them', () => {
    expect(skyLightSun(0)).toBe(-1);
    expect(skyLightSun(SKY_LIGHT.sun - 1)).toBe(1);
    expect(skyLightHigh(SKY_LIGHT.high - 1, earth.top)).toBeCloseTo(earth.top, 12);
    const fs = SKY_LIGHT_FS('');
    expect(fs).toContain('float mu = sign(u) * u * u;');
    expect(fs).toContain('float high = max(1e-7, at.y * at.y * u_airs.z);');
    expect(SKY_LIGHT_GLSL).toContain('vec2 at = vec2(0.5 + 0.5 * sign(sun) * sqrt(min(1.0, abs(sun))), sqrt(clamp(high / max(u_airs.z, 1e-9), 0.0, 1.0)));');
    // (Each way's light along it to the air's top, the ways spread as their cosine, each as much: pi over their count.)
    expect(fs).toContain(`airLight(from, d, 0.0, end, ${SKY_LIGHT.steps}, 1.7, through, light);`);
    expect(fs).toContain(`o = vec4(sum * 3.1415927 / ${SKY_LIGHT.ways * SKY_LIGHT.ways}.0, 1.0);`);
  });

  it('is made once an air, after the light scattered many times, with the star as 1, no moon and no glow of its own', () => {
    const sky = source('glSky360.ts');
    const made = sky.indexOf('// The sky\'s light on the land, once for each air');
    expect(made).toBeGreaterThan(sky.indexOf('// The light scattered many times, once for each air'));
    const pass = sky.slice(made, made + 1400);
    for (const set of ['gl.uniform3f(u.u_sunAt, 0, 1, 0)', 'gl.uniform3f(u.u_star, 1, 1, 1)', 'gl.uniform4f(u.u_bodyLight, 0, 0, 0, 0)', 'gl.uniform3f(u.u_airglow, 0, 0, 0)', 'gl.uniform1f(u.u_manyOn, 1)'])
      expect(pass).toContain(set);
    expect(pass).toContain('table.of = air.globe.air;');
  });
});

describe('the land lit by its star and seen as the sky is (docs/real-sky-plan/05 phase 2)', () => {
  it("takes what each colour reflects, lights it, and shows it through the eye's curve, the screen's encoding at its end", () => {
    const trial = source('glTrial.ts');
    expect(trial).toContain("  else c = ${isThing(kind) ? 'as_ ? grown_ : reflects(c) * light' : 'reflects(c) * light'};\n");
    expect(trial).toContain('  c = asSeen(c * v_shine.rgb + v_air.rgb);');
    expect(trial).toContain('  if (v_kind == 3) c = stone(v_at, u_eyeAt, reflects(c), n, open_, 1.0);');
    expect(trial).toContain('  vec3 own = reflects(mix(v_paint.rgb, v_color, tone(v_paint.w - 0.5, 0.002)));');
    const forest = source('forest.ts');
    expect(forest.split('aired(litTree(reflects(').length).toBe(3);
    expect(forest).toContain('  v_tone = 1.0 / bright_;');
    // (The far trees' dots: the curve linear once a dot, at what their pictures reflect on the whole times their tint; the screen's encoding at each
    // pixel, colour by colour: one gain had overstated a saturated crown's strongest colour, and a dark guess at their reflectance had made them glow.)
    expect(forest).toContain("reflects(mix(vec3(${BARE_CROWN.join(', ')}), u_crowns[(CONIFER_OF[treeKind(a_tree)] ? 0 : ${CROWN_VIEWS}) + 1].rgb * leaf * look_.rgb, look_.a))");
    expect(forest).toContain('  float seenAs_ = bright_ * curve_;');
    expect(forest).toContain('  vec3 r_ = richer(col) + from30(v_light.z);');
    const gate = source('gateWorld.ts');
    expect(gate).toContain('  vec3 lit = stone(v_world, u_eyeAt, reflects(c), out_, openAt(v_world, out_) * v_shine.w, sky)\n    + reflects(c) * lampsOn(v_world - u_eyeAt, out_, 0.0,');
    expect(gate).toContain("  o = ${THROUGH('seen', 'glow')};`,");
    // (The screen's sRGB at the end of the eye's curve: its fit of three roots within 0.007 of the exact one.)
    const tone = source('globeGlsl.ts');
    expect(tone).toContain('  return clamp(0.662002687 * s1 + 0.68412206 * s2 - 0.323583601 * sqrt(s2) - 0.022541147 * t, 0.0, 1.0);');
    const exact = (t: number) => (t <= 0.0031308 ? 12.92 * t : 1.055 * t ** (1 / 2.4) - 0.055);
    const fit = (t: number) => 0.662002687 * Math.sqrt(t) + 0.68412206 * t ** 0.25 - 0.323583601 * t ** 0.125 - 0.022541147 * t;
    for (let i = 0; i <= 1000; i++) expect(Math.abs(fit(i / 1000) - exact(i / 1000))).toBeLessThan(0.007);
  });

  it("keeps none of the 2D's light: no low sun's wash, level ground lit as it faces the light, the shade the sky's alone", () => {
    for (const f of ['glTrial.ts', 'forest.ts', 'gateWorld.ts']) expect(source(f), f).not.toMatch(/mix\([^;]*u_wash\.rgb/);
    expect(source('glTrial.ts')).toContain('  float level = 1.0;');
    expect(source('canopy.ts')).toContain('  float boost = 0.8;');
    const stone = source('glsl.ts');
    expect(stone).toContain('  vec3 shaded = LIGHT_AMBIENT * shade * sky_ + LIGHT_GROUND * (0.5 - 0.5 * n.y);');
    expect(stone).not.toContain('vec3(0.77, 0.79, 0.84)');
  });

  it('meters the land round the eye with the sky, lit as it is, times what it reflects', () => {
    const sky = source('glSky360.ts');
    expect(sky).toContain('      const land = (g.exposure * this.landReflects * lum(landLit)) / Math.PI;');
    // (And a moon big in view as bright as it is: docs/real-sky-plan/11 phase 1.)
    expect(sky).toContain('want = eyeFor({ sky: row(METER_SIDE[1] - 1) + giant + aurora, below: row(0), ground: Math.max(ground, ...(sky.planets ?? []).filter((p) => p.moon !== undefined).map(disc)), land, sun }, air.high, SUN_CD / g.exposure);');
    // (By what the land round the eye reflects, not by the world's palette on the whole: a desert's sand had been metered as a meadow.)
    const trial = source('glTrial.ts');
    expect(trial).toContain('    this.sky.landReflects = 0.2126 * this.around[0] + 0.7152 * this.around[1] + 0.0722 * this.around[2];');
    expect(trial).toContain('    this.around = this.landAround(view.eye.x, view.eye.z, view.colors.floor, view.colors.rock);');
    expect(trial).toContain('    const { shares, north } = coversAt(x, z, y, 0);\n    const wooded = Math.min(1, Math.max(0, woodedAt(x, z, y)));');
    expect(trial).not.toContain('this.sky.landReflects = [view.colors');
  });
});

describe('what the land reflects, as measured (docs/real-sky-plan/05 phase 2)', () => {
  const bright = (c: readonly number[]) => 0.2126 * reflects(c[0]!) + 0.7152 * reflects(c[1]!) + 0.0722 * reflects(c[2]!);
  it('has every sandy ground at least as bright as measured sand ([S249]), its hue kept; every other ground as its tones are', () => {
    for (let seed = 1; seed <= 40; seed++) {
      const t = tonesNow(seededPlanet(seed), seed, 0.25);
      for (const [cover, albedo] of Object.entries(SAND_ALBEDO)) {
        const i = (COVERS.indexOf(cover as (typeof COVERS)[number]) * TONES_EACH + 2) * 3;
        expect(bright([t[i]!, t[i + 1]!, t[i + 2]!]), `${seed} ${cover}`).toBeGreaterThan(albedo! - 0.01);
      }
    }
    expect(N_COVERS).toBe(COVERS.length);
    // (Its hue: what it reflects of each colour in the same proportions; a brighter tone as it was.)
    const dark = [0.5, 0.4, 0.25];
    const made = atLeast(dark, 0.35);
    expect(bright(made)).toBeCloseTo(0.35, 2);
    expect(reflects(made[0]!) / reflects(made[2]!)).toBeCloseTo(reflects(0.5) / reflects(0.25), 3);
    expect(atLeast([0.9, 0.85, 0.8], 0.35)).toEqual([0.9, 0.85, 0.8]);
  });
});

describe('the far land and the planet from high up lit as the near land (docs/real-sky-plan/05 phase 3)', () => {
  it('lights every place by its own height and its own star\'s height there, the terrain near pixel by pixel, nothing switched between two lights', () => {
    const globe = source('globeGlsl.ts');
    // (One light: the star's through the air, the sky's from its table, the brightest moon's, the stronger's straight down its way, as starLight.)
    expect(globe).toContain('void starLitAt(vec3 d, float high, out vec3 direct, out vec3 ambient, out vec3 from) {');
    expect(globe).toContain('  vec3 sunDirect = star * u_sunShows * sunOnLand(up, sun.y);');
    expect(globe).toContain('  ambient = star * u_sunShows * skyLightAt(up, sun.y);');
    expect(globe).toContain('    vec3 bodyDirect = bodyLight * sunOnLand(up, body.y);');
    // (Its woods' floor in their shade, their crowns in the trees' own light: docs/DETAIL_PLAN.md phase 3.)
    expect(globe).toContain('  vec3 light = ambient + direct * lit * open_ * (1.0 - shadeOnFloor(woodsFar_, facing)) + direct * g.rgb * 0.5 * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * open_);');
    expect(globe).toContain('light = mix(light, crownLit_, canopyFar_);');
    expect(globe).toContain('  vec3 c = reflects(g.rgb) * light;');
    // (The 2D's rows of light, its eye used to the land, the air seen through greyed over it: gone.)
    for (const gone of ['dayAt', 'u_day', 'landSeen', 'DAY.wide']) expect(globe, gone).not.toContain(gone);
    expect(globe).not.toMatch(/airLight\(o, d, t0, t1, steps[^\n]*\n  through = mix/);
    const trial = source('glTrial.ts');
    expect(trial).toContain('  starLitAt(normalize(v_way), v_at.y, landDirect_, landAmbient_, from_);');
    expect(trial).toContain('#define LIGHT_DIRECT landDirect_');
    expect(trial).toContain('  vec3 light = LIGHT_AMBIENT * sky + LIGHT_DIRECT * lit * open_;');
    // (The planet's land mixed in before the eye's curve, both as they are lit: only its colours and relief chosen, no disc.)
    expect(trial).toContain('    c = mix(c, litGround(d_, v_q, h, n, px, home, m_, w_, -way, open_), planet);\n  }\n');
    expect(trial).toContain('    c = mix(c, asSeen(lin_ * through + u_globe.z * inAir), u_globe.x);');
    expect(trial).not.toContain('landSeen');
    // (The woods and stones of the terrain read the same light: canopy.ts and glsl.ts by LIGHT_DIRECT, the eye's u_direct elsewhere.)
    for (const f of ['canopy.ts', 'glsl.ts']) expect(source(f), f).toContain('#ifndef LIGHT_DIRECT\n#define LIGHT_DIRECT u_direct\n#define LIGHT_AMBIENT u_ambient\n#define LIGHT_GROUND u_groundLight\n#endif');
    expect(source('canopy.ts')).not.toMatch(/[^_]u_direct \*/);
    // (The sky's light on the unit the 2D's day table had; the eye and an eclipse for the land; on foot too.)
    const sky = source('glSky360.ts');
    expect(sky).toContain('if (u.u_skyLight) gl.uniform1i(u.u_skyLight, GLOBE_UNITS[1]);');
    expect(sky).toContain('    if (u.u_eye) gl.uniform1f(u.u_eye, globe.exposure * adapt);');
    expect(sky).toContain('        this.airAndLight(u, now.globe, now.high, this.adapt);');
    expect(sky).not.toContain('SKY_LIGHT_UNIT');
    const world = source('world.ts');
    for (const gone of ['dayTable', 'TWILIGHT', 'day:']) expect(world, gone).not.toContain(gone);
    // (The far trees' dots take the eye's night sight at their mean light, as all else does at each pixel.)
    expect(source('forest.ts')).toContain('  v_rods = cd_ < 3.1623 ? 0.85 * (1.0 - smoothstep(-2.5, 0.5, log(max(cd_, 1e-9)) * 0.4342945)) : 0.0;');
  });

  it('ends the star\'s light as its disc sets and leaves the sky\'s: the twilight band is the air\'s, an airless world\'s terminator sharp', () => {
    // (Under the Earth's air: past sunset no direct light, the sky's still there, fading by -6°; nothing at all by night.)
    const at = (deg: number) => Math.sin((deg * Math.PI) / 180);
    const lum = (c: readonly number[]) => 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;
    expect(lum(sunLeft(earth, 0, at(10)))).toBeGreaterThan(0.4);
    expect(lum(sunLeft(earth, 0, at(-1)))).toBeLessThan(1e-3);
    const dusk = lum(skyLightAt(earth, 0, at(-2), earthMany));
    expect(dusk).toBeGreaterThan(1e-5);
    expect(lum(skyLightAt(earth, 0, at(-6), earthMany))).toBeLessThan(dusk);
    expect(lum(skyLightAt(earth, 0, at(-20), earthMany))).toBeLessThan(1e-6);
    // (Without air: the whole disc's light while it shows, none once it has set, and no sky's light ever: no band past the terminator.)
    const none = airLayers(world('earth', { pressure: 0 }), 0, 3_000_000);
    expect(lum(sunLeft(none, 0, at(2)))).toBeCloseTo(1, 3);
    expect(lum(sunLeft(none, 0, at(-1)))).toBeLessThan(1e-6);
    for (const deg of [30, 2, -3]) expect(lum(skyLightAt(none, 0, at(deg)))).toBe(0);
  });
});

describe('the sunlit ground round the eye, lighting the shade (docs/real-sky-plan/05)', () => {
  it('sends up what it reflects of its own light on level ground, the only light an airless world\'s shade has', () => {
    // (Level ground's light: the stronger's as high as it stands, and the sky's; times what the ground reflects, colour by colour.)
    const sand: [number, number, number] = [0.45, 0.35, 0.2];
    const day = { from: [0, 0.5, 0.866] as [number, number, number], direct: [1, 1, 1] as [number, number, number], ambient: [0.1, 0.12, 0.2] as [number, number, number], wash: { color: [0, 0, 0] as [number, number, number], amount: 0 } };
    const up = groundLight(day, sand);
    for (let c = 0; c < 3; c++) expect(up[c]).toBeCloseTo(sand[c]! * (0.5 + day.ambient[c]!), 9);
    // (No air: no sky's light, the sunlit ground's alone; by night, none.)
    const airless = groundLight({ ...day, ambient: [0, 0, 0] }, sand);
    expect(airless[0]).toBeCloseTo(0.225, 9);
    expect(groundLight({ ...day, direct: [0, 0, 0], ambient: [0, 0, 0] }, sand)).toEqual([0, 0, 0]);
  });

  it('lights every face by it as much as it faces the ground: the gate and the DHD, the character, the leaves, the slopes', () => {
    expect(source('glsl.ts')).toContain('uniform vec3 u_groundLight;');
    expect(source('canopy.ts')).toContain('  return c + col * LIGHT_GROUND * (0.5 - 0.5 * up) * (0.4 + 0.6 * open_);');
    expect(source('canopy.ts')).not.toContain('u_grass');
    expect(source('forest.ts')).toContain('uniform vec3 u_groundLight;');
    const trial = source('glTrial.ts');
    expect(trial).toContain('u_ambient + u_groundLight * (0.5 - 0.5 * n.y), strong)');
    expect(trial).toContain('      u_groundLight: v.light.ground ?? [0, 0, 0],');
    expect(trial).toContain('  landGround_ = u_around * (landDirect_ * max(from_.y, 0.0) + landAmbient_);');
    // (The terrain and the grass by their own colour round them, as what it reflects: before, the colour as shown, some three times as much.)
    expect(trial).toContain("'reflects(c) * (landDirect_ * max(from_.y, 0.0) + landAmbient_)'");
    expect(trial).not.toMatch(/LIGHT_DIRECT \* \$\{kind === KIND.far \|\| isGrass\(kind\) \? 'c' : 'u_grass'\}/);
    expect(source('gateWorld.ts')).toContain('(c + 0.5 * (light.ground?.[i] ?? 0)) * 1.2');
  });
});

describe('every moon lighting the air and the land (docs/real-sky-plan/05 phase 4)', () => {
  it('scatters each moon in the sky, lights the land near and far by each, meters the land by them all: not the brightest alone', () => {
    const globe = source('globeGlsl.ts');
    expect(globe).toContain('uniform vec3 u_bodyAt[${BODIES_LIT}];\nuniform vec4 u_bodyLight[${BODIES_LIT}];');
    // (In the sky: each moon's phases once along a way, its light at every step.)
    expect(globe).toContain('      S += u_bodyLight[m].rgb * (sunThrough(h0, mu) * (sg * gasPhaseM[m] + sd * dustPhaseM[m] + sh * hazePhaseM[m]) + manyTimes(h0, mu) * scatter);');
    // (On the land: each through the air its own way, the strongest of all down its way, the rest as level ground has them.)
    expect(globe).toContain('    vec3 body = carried(u_bodyAt[m], d, u_chart[1]) * u_chart;');
    expect(globe).toContain('      ambient += direct * max(0.0, from.y);');
    expect(globe).not.toMatch(/u_moonAt|u_moonLight/);
    const sky = source('glSky360.ts');
    expect(sky).toContain('gl.uniform4fv(u.u_bodyLight, Array.from({ length: BODIES_LIT }, (_, i) => globe.bodyLights[i])');
    expect(sky).toContain('      for (const m of g.bodyLights) {');
    const world = source('world.ts');
    expect(world).toContain('  return all.sort((a, b) => b.k - a.k).slice(0, MOONS_LIT).map(({ at, light, which }) => ({ at, light, which }));');
    expect(world).not.toContain('moonLightOf(');
    expect(source('glTrial.ts')).toContain("    const bodies = globe.bodyLights.map((b) => ({ at: (b.kind === 'moon' ? sky_.moons[b.which]?.at : b.kind === 'giant' ? sky_.giant?.at : b.kind === 'sun' ? sky_.suns?.[b.which]?.at : null) ?? ([b.at[0], b.at[1], -b.at[2]] as V3), light: b.light }));");
  });
});

describe("each moon's light by its phase, as the Moon's is (docs/real-sky-plan/05 phase 4)", () => {
  it("darkens away from full as the Moon does, far more than a smooth ball: a quarter 0.09 of its full, a Lambert ball's 0.32", () => {
    const deg = (d: number) => (d * Math.PI) / 180;
    expect(moonPhase(0)).toBe(1);
    expect(moonPhase(deg(90))).toBeCloseTo(0.091, 3);
    expect(moonPhase(deg(120))).toBeCloseTo(0.0263, 3);
    for (let d = 0; d < 175; d += 5) expect(moonPhase(deg(d + 5))).toBeLessThan(moonPhase(deg(d)));
  });

  it("knows how bright the sky draws a moon of Lommel and Seeliger's dust by its phase: its disc's light, summed over its face", () => {
    // (The sky's disc: 2 mu0 / (mu0 + mu) where lit, summed over the face the eye sees, as a share of its full's.)
    const summed = (a: number) => {
      const s = [Math.sin(a), 0, Math.cos(a)];
      const N = 200;
      let sum = 0;
      for (let i = 0; i < N; i++) {
        const th = ((i + 0.5) / N) * (Math.PI / 2);
        for (let j = 0; j < 2 * N; j++) {
          const ph = ((j + 0.5) / (2 * N)) * 2 * Math.PI;
          const n = [Math.sin(th) * Math.cos(ph), Math.sin(th) * Math.sin(ph), Math.cos(th)];
          const [mu, mu0] = [n[2]!, n[0]! * s[0]! + n[2]! * s[2]!];
          if (mu0 > 0) sum += ((2 * mu0 * mu) / (mu0 + mu)) * Math.sin(th) * (Math.PI / 2 / N) * (Math.PI / N);
        }
      }
      return sum / Math.PI;
    };
    for (const d of [10, 45, 90, 135]) expect(dustPhase((d * Math.PI) / 180)).toBeCloseTo(summed((d * Math.PI) / 180), 3);
  });

  it('draws each disc and lights the land by the same: its light on the whole by the Moon\'s law, its full as bright as its albedo makes it', () => {
    const sky = source('glSky360.ts');
    expect(sky).toContain('    lit *= pow(10.0, -0.4 * (u_laws[i].x * deg_ + u_laws[i].y * deg_ * deg_ * deg_ * deg_)) / max(dust_, 1e-4);');
    expect(sky).toContain('    float dust_ = 1.0 - sin(0.5 * phase_) * tan(0.5 * phase_) * log(1.0 / tan(0.25 * phase_));');
    const world = source('world.ts');
    expect(world).toContain('    const k = m.albedo * (m.radius / far) ** 2 * moonPhase(alpha, m.law) * sunOnMoon(m.at, m.radius, h.sun, h.sunRadius, RADIUS);');
    expect(world).not.toContain('(2 / 3) * 0.15');
    expect(source('heavens.ts')).toContain('export const MOON_ALBEDO = 0.15;');
  });
});

describe("the night's own light on the land (docs/real-sky-plan/05 phase 5)", () => {
  it('lights the land by the airglow and the starlight as the sky\'s light is: some 0.001 lux on a moonless Earth night, the stars\' alone without air', () => {
    // (starLight: the night's own light on level ground, counted as the sky's, over pi, times the eye.)
    const at = (night: [number, number, number]) => starLight({ sun: [0, -0.8, 0.6], bodies: [], star: [1, 1, 1], eclipsed: 0, through: () => [0, 0, 0], sky: () => [0, 0, 0], eye: Math.PI, night });
    const lit = at([2e-9, 3e-9, 1e-9]);
    lit.ambient.forEach((a, i) => expect(a).toBeCloseTo([2e-9, 3e-9, 1e-9][i]!, 18));
    expect(at([0, 0, 0]).ambient).toEqual([0, 0, 0]);
    // (Earth's: the airglow's radiance straight up some 1e-4 cd/m², 2 pi of it on level ground, with 5e-4 lux of starlight: 0.001 to 0.002 lux, Kyba's.)
    const world = source('world.ts');
    expect(world).toContain('export const STARLIGHT = 5e-4 / 127_000;');
    expect(world).toContain('  const up = 2 * Math.PI * Math.sqrt(Math.PI) * glow.at[1];');
    const lux = (2 * Math.PI * 8e-10 + 5e-4 / 127_000) * 127_000;
    expect(lux).toBeGreaterThan(0.001);
    expect(lux).toBeLessThan(0.002);
    // (Everywhere: the near land and the far, per place, and the eye's meter.)
    expect(source('globeGlsl.ts')).toContain('  ambient += u_night * (u_eye / 3.1415927);');
    expect(source('glSky360.ts')).toContain('      for (let i = 0; i < 3; i++) landLit[i]! += g.night[i]! + this.lampLight[i]!;');
    expect(source('glTrial.ts')).toContain('sky, eye, night: globe.night });');
  });
});

describe("the gate's own light, as bright as it is (docs/real-sky-plan/05 phase 5, 09)", () => {
  it("is lamps of so many cd/m² and candela in the scene's units, as the sun's and the flashlight's: the event horizon a disc, the kawoosh a ball, each chevron a lamp", async () => {
    // (The owner, 2026-12-14: "redo the gate light with our latest light engine". Before, the 2D game's spill made as bright by a factor.)
    const { CHEVRON_CD, HORIZON_CD, gateLightAt, gateNumbers } = await import('../src/tuner/camera/lamps.ts');
    const lum = (c: readonly number[]) => 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;
    const centre = 2.6;
    const open = { centre, low: 0, horizon: { level: 1, color: [0.3, 0.6, 1] }, plume: null, chevrons: [] as [number, number, number][], waves: 1 };
    // (In lux: the scene's light times the Sun's, times pi, over the eye.)
    const lux = gateNumbers(open, Math.PI * 127_000);
    const toward = (z: number) => lum(gateLightAt(lux, [0, centre, z], [0, 0, -Math.sign(z)]).blue);
    // Facing it straight before it: pi L R²/(R²+d²), some 6,700 lux 5 m off, 520 at 20 m; as much behind it; none past its reach, none shut.
    const { HORIZON_RADIUS: R } = await import('../src/lib/gateShine.ts');
    for (const d of [5, 20]) expect(toward(d) / ((Math.PI * HORIZON_CD * R * R) / (R * R + d * d))).toBeGreaterThan(0.9);
    for (const d of [5, 20]) expect(toward(d) / ((Math.PI * HORIZON_CD * R * R) / (R * R + d * d))).toBeLessThan(1.02);
    expect(toward(-5)).toBeCloseTo(toward(5), 6);
    expect(toward(101)).toBe(0);
    expect(lum(gateLightAt(gateNumbers(null, Math.PI * 127_000), [0, centre, 5], [0, 0, -1]).blue)).toBe(0);
    // (In its own plane, beside it, none: a face of light gives nothing along itself.)
    expect(lum(gateLightAt(lux, [6, centre, 0], [-1, 0, 0]).blue)).toBe(0);
    // By day (the eye 5.44 at noon: 5.44 / pi of the scene's light a Sun's lux) 5 m before it, on level ground, a few % of the Sun's light: a blue cast.
    const ground = lum(gateLightAt(gateNumbers(open, 5.44), [0, 0, 5], [0, 1, 0]).blue) / (5.44 / Math.PI);
    expect(ground).toBeGreaterThan(0.005);
    expect(ground).toBeLessThan(0.04);
    // A lit chevron: its candela over the square of the distance, orange, on what faces it.
    const chevron = gateNumbers({ ...open, horizon: null, chevrons: [[0, 4, 0.12]] }, Math.PI * 127_000);
    const lamp = gateLightAt(chevron, [0, 4, 2.12], [0, 0, -1]).orange;
    expect(lum(lamp)).toBeCloseTo(CHEVRON_CD / (4 + 0.05), 1);
    expect(lamp[0]).toBeGreaterThan(lamp[2]);
    // The kawoosh: a ball of the event horizon's light coming out of it.
    const kawoosh = gateNumbers({ ...open, plume: { z: 3, r: 1, power: 1 } }, Math.PI * 127_000);
    expect(lum(gateLightAt(kawoosh, [0, centre, 6], [0, 0, -1]).blue)).toBeGreaterThan(toward(6));
    // (In every program of the scene, before the eye's curve, on what it reflects: lamps.ts lampsOn; written once a frame, the eye as open as it is.)
    const trial = source('glTrial.ts');
    expect(trial).toContain('this.gateLamps.set(gateHere() ? this.gate.lampsNow() : null, this.eyeOpen, this.lavaNow);');
    expect(trial).not.toContain('spillExposure');
    expect(source('gateWorld.ts')).toContain('+ reflects(c) * lampsOn(v_world - u_eyeAt, out_, 0.0, part < ${PART.lamp} ? gateLight(v_world, out_) : vec3(0.0));');
    for (const file of ['glTrial.ts', 'gateWorld.ts', 'forest.ts']) expect(source(file), file).not.toMatch(/setSpill|SPILL_GAIN|SPILL_TINT|shineOn/);
    expect(source('CameraTrial.tsx')).not.toContain('0.2 + 0.8 * sky.look.night');
    // The eye meters it where one stands, with his flashlight's pool: a lit gate's light closes it.
    // (His flashlight's pool, or the jumper's headlight's where its beam meets the land: torch.ts beamPool.)
    expect(trial).toContain('this.sky.lampLight = pool.map((c, i) => c + gatePool[i]! + lava[i]!);');
    expect(source('glSky360.ts')).toContain('landLit[i]! += g.night[i]! + this.lampLight[i]!;');
  });
});

describe("each moon's ground: an icy one as bright as icy moons are (docs/real-sky-plan/05 phase 4)", () => {
  const deg = (d: number) => (d * Math.PI) / 180;
  it('reflects by its ground as measured: rock as the Moon, ice three to five times that, dark rubble less', () => {
    expect(albedoOf('rock')).toBe(MOON_ALBEDO);
    const icy = albedoOf('ice') / albedoOf('rock');
    expect(icy).toBeGreaterThan(3);
    expect(icy).toBeLessThan(5);
    expect(albedoOf('dark')).toBeLessThan(albedoOf('rock'));
    expect(lawOf('rock')).toBe(MOON_LAW);
  });

  it("darkens away from full as Europa and Ganymede do, ice: about half the Moon's fall at 30° to 60°, as much near 120°", () => {
    const fall = (d: number) => -2.5 * Math.log10(moonPhase(deg(d), lawOf('ice')));
    // (Cassini's, Mayorga, Charbonneau and Thorngren 2020: Europa 0.39, 1.01, 1.96, 3.53 magnitudes at 30°, 60°, 90°, 120°; Ganymede 0.52, 1.17, 2.05, 3.61.)
    for (const [d, europa, ganymede] of [[30, 0.39, 0.52], [60, 1.01, 1.17], [90, 1.96, 2.05], [120, 3.53, 3.61]] as const) {
      expect(fall(d)).toBeGreaterThan(europa - 0.1);
      expect(fall(d)).toBeLessThan(ganymede + 0.1);
    }
    // (Its phase integral near Europa's 0.98 and Ganymede's 0.87; the Moon's 0.63.)
    const q = (law: ReturnType<typeof lawOf>) => {
      let sum = 0;
      for (let i = 0; i < 2000; i++) sum += 2 * moonPhase(((i + 0.5) / 2000) * Math.PI, law) * Math.sin(((i + 0.5) / 2000) * Math.PI) * (Math.PI / 2000);
      return sum;
    };
    expect(q(lawOf('ice'))).toBeGreaterThan(0.87);
    expect(q(lawOf('ice'))).toBeLessThan(0.98);
    expect(q(MOON_LAW)).toBeCloseTo(0.63, 1);
  });

  it("knows each moon's ground from the star system map: world 181's first moon icy, its second rock", () => {
    const env = seededPlanet(181);
    const h = heavensAt(env, 181, 1_765_000_000_000, env.day.latitude, 0);
    expect(h.moons.map((m) => m.surface).sort()).toEqual(['ice', 'rock']);
    for (const m of h.moons) {
      expect(m.albedo).toBe(albedoOf(m.surface));
      expect(m.law).toBe(lawOf(m.surface));
    }
  });

  it('draws each disc by its own albedo and its own phase law, no number of a world in the shader (a uniform each)', () => {
    const sky = source('glSky360.ts');
    expect(sky).toContain('uniform vec4 u_tints[${MOONS}];\nuniform vec2 u_laws[${MOONS}];\nuniform vec3 u_shine[${MOONS}];');
    expect(sky).toContain('    vec3 own = ground * u_tints[i].a / 3.1415927 * (u_sun.rgb * (lit * u_moonLit[i] + u_umbra * (1.0 - u_moonLit[i]) * smoothstep(-0.2, 0.3, facing + 0.3) * 1e-3) + u_shine[i]);');
    expect(sky).toContain('      gl.uniform4fv(u.u_tints!, moons.flatMap((m) => [0.87, 0.863 - 0.118 * m.tint, 0.839 - 0.29 * m.tint, m.albedo]));');
    expect(sky).not.toContain('MOON_ALBEDO');
  });
});

describe("the planet's light on its moons' dark side (planetshine; docs/real-sky-plan/05 phase 4)", () => {
  const deg = (d: number) => (d * Math.PI) / 180;
  it("lights each moon as a Lambert sphere of the planet's albedo would, by its phase from the moon and its size there", () => {
    expect(lambertPhase(0)).toBe(1);
    expect(lambertPhase(Math.PI / 2)).toBeCloseTo(1 / Math.PI, 6);
    expect(lambertPhase(Math.PI)).toBeCloseTo(0, 6);
    // (A new moon sees its planet full: at 384,400 km the Earth's radius is 1/60.3 of the way; its geometric albedo 2/3 of what it reflects.)
    expect(planetshine([0, 0, 384_400_000], [0, 0, 1], 6_371_000)).toBeCloseTo((2 / 3) * (6371 / 384_400) ** 2, 9);
    // (A full moon sees it new: none.)
    expect(planetshine([0, 0, -384_400_000], [0, 0, 1], 6_371_000)).toBeCloseTo(0, 12);
    // (The complement of the moon's phase: a quarter moon sees its planet half lit.)
    expect(planetshine([384_400_000, 0, 0], [0, 0, 1], 6_371_000)).toBeCloseTo((2 / 3) * (1 / Math.PI) * (6371 / 384_400) ** 2, 9);
  });

  it("reflects as the Earth does on the whole with the Earth's sea, land, clouds and air; an airless world its ground; a Venus its clouds", () => {
    // (The Earth: 71 % sea, 3 % ice, its land some 0.2, two thirds of it under clouds (ISCCP: 0.675): its Bond albedo 0.297, Goode et al. 2001; 0.291, CERES.)
    const a = planetAlbedo({ sea: 0.71, ice: 0.03, land: [0.2, 0.2, 0.15], clouds: 0.67, air: earth });
    expect(Y(a)).toBeGreaterThan(0.25);
    expect(Y(a)).toBeLessThan(0.34);
    // (Its air bluer than its ground: the earthshine is bluish.)
    expect(a[2]).toBeGreaterThan(a[0]);
    const none = airLayers(world('airless'), 8000, 6_371_000);
    for (const c of planetAlbedo({ sea: 0, ice: 0, land: [0.12, 0.1, 0.08], clouds: 0, air: none })) expect([0.12, 0.1, 0.08]).toContainEqual(Number(c.toFixed(6)));
    const venus = airLayers(world('venus'), 15_900, 6_051_800);
    expect(Y(planetAlbedo({ sea: 0, ice: 0, land: [0.1, 0.1, 0.1], clouds: 1, air: venus }))).toBeGreaterThan(0.7);
  });

  it("glows on the Moon's dark side a few ten-thousandths of its sunlit crescent's light, as the earthshine is measured", () => {
    const A = Y(planetAlbedo({ sea: 0.71, ice: 0.03, land: [0.2, 0.2, 0.15], clouds: 0.67, air: earth }));
    const shineAt = (d: number) => {
      const beta = Math.PI - deg(d);
      return A * planetshine([Math.sin(beta) * 384_400_000, 0, Math.cos(beta) * 384_400_000], [0, 0, 1], 6_371_000);
    };
    // (The Earth's light on the Moon a quarter lit (its phase from the Moon 60°) as the Earth's is measured: its geometric albedo 0.242 (V), 0.90 magnitudes
    // down at 60° (Robinson 2026, PSJ 7, 12): within a tenth.)
    expect(shineAt(120) / (0.242 * 10 ** (-0.4 * 0.9) * (6371 / 384_400) ** 2)).toBeCloseTo(1, 1);
    // (The dark side against the crescent's lit part on the whole (its light over its lit share), a quarter lit: 8.23 magnitudes darker, 1/1950, measured
    // mare against mare (Thejll et al. 2014, A&A 563, A38); the Moon's own surge at the tiny angle it is lit from there, not in Allen's law, is the rest.)
    const ratio = shineAt(120) / (moonPhase(deg(120)) / ((1 + Math.cos(deg(120))) / 2));
    expect(ratio).toBeGreaterThan(1 / 1950 / 2);
    expect(ratio).toBeLessThan(1 / 1950);
    // (And against the crescent's brightest, as the sky draws it (Lommel and Seeliger's across its middle, to the Moon's law): a few ten-thousandths.)
    let most = 0;
    for (let t = 0; t <= 2000; t++) {
      const th = (t / 2000) * Math.PI - Math.PI / 2;
      const [mu, mu0] = [Math.cos(th), Math.cos(th - deg(150))];
      if (mu0 > 0) most = Math.max(most, (2 * mu0) / (mu0 + Math.max(0.05, mu)));
    }
    const brightest = shineAt(150) / ((most * moonPhase(deg(150))) / dustPhase(deg(150)));
    expect(brightest).toBeGreaterThan(1e-4);
    expect(brightest).toBeLessThan(1e-3);
  });

  it("draws it on each disc through its uniform, the planet's albedo worked out from its map, its air and its clouds", () => {
    const world_ = source('world.ts');
    expect(world_).toContain('    const shine = planetshine(at, clock.heavens.sun, RADIUS);');
    expect(world_).toContain('export function planetReflects(): V3 {');
    expect(source('glSky360.ts')).toContain('      gl.uniform3fv(u.u_shine!, moons.flatMap((m) => m.shine.map((c, k) => c * star[k]!)));');
  });
});

describe('the air between the eye and the land, as it is (docs/real-sky-plan/05 phase 6)', () => {
  it("leaves the light from a place by colour and adds its own before the eye's curve: the land as far fades into the sky's light at the horizon", () => {
    // (Koschmieder's law by colour, its sources mixed by how much each takes: the clear air's own light the sky's at the horizon, the weather's its own.)
    const seen = (lit: number[], behind: number[], clear: number[], fog: number, fogLight: number[]) =>
      lit.map((c, i) => {
        const all = clear[i]! + fog;
        const through = Math.exp(-all);
        return c * through + ((behind[i]! * clear[i]! + fogLight[i]! * fog) / Math.max(all, 1e-7)) * (1 - through);
      });
    const behind = [0.6, 0.8, 1.2];
    // Near, the place as it is; far enough, the sky's light at the horizon, whatever the place; the blue taken more, given more.
    expect(seen([0.1, 0.2, 0.05], behind, [1e-4, 2e-4, 4e-4], 0, [0, 0, 0]).map((c) => +c.toFixed(3))).toEqual([0.1, 0.2, 0.05]);
    expect(seen([0.1, 0.2, 0.05], behind, [20, 30, 40], 0, [0, 0, 0]).map((c) => +c.toFixed(6))).toEqual(behind);
    const mid = seen([0.1, 0.1, 0.1], behind, [0.3, 0.5, 0.9], 0, [0, 0, 0]);
    expect(mid[2]! / mid[0]!).toBeGreaterThan(1.5);
    // A thick fog: the fog's own light, white.
    expect(seen([0.1, 0.2, 0.05], behind, [0.01, 0.02, 0.04], 30, [0.9, 0.9, 0.9]).every((c) => Math.abs(c - 0.9) < 0.01)).toBe(true);
    // As the shaders have it: the land, the trees, the gate, before the eye's curve, nothing laid over after it.
    const glsl = source('glsl.ts');
    expect(glsl).toContain('  vec3 own = (behind * clear + u_mistFog * weather.x + u_mistDust * weather.y) / max(all, vec3(1e-7));');
    expect(glsl).toContain('  return vec4(own * (1.0 - through) + glareAt(vec3(way.x, way.y, -way.z)), 1.0 - dot(through, vec3(0.2126, 0.7152, 0.0722)));');
    expect(glsl).not.toContain('shineAt');
    expect(source('glTrial.ts')).toContain('  c = asSeen(c * v_shine.rgb + v_air.rgb);');
    expect(source('glTrial.ts')).not.toContain('c = mix(c, v_air.rgb, v_air.a);');
    expect(source('forest.ts')).toContain('vec3 aired(vec3 c, vec4 air, vec4 shine) { return asSeen(c * shine.rgb + air.rgb); }');
    expect(source('gateWorld.ts')).toContain('`vec4(min(asSeen(${k} * v_shine.rgb + v_air.rgb) + ${glow} * (1.0 - 0.5 * v_air.a), vec3(1.0)), 1.0)`');
  });

  it("holds the weather's fog and blown dust low over the ground, as thick as one sees in them", () => {
    expect(mistOf({ fog: 0, dust: 0 })).toEqual([0, MIST.fogHigh, 0, MIST.dustHigh]);
    // (A thick fog: a dark thing lost at 200 m, 2 % of its contrast left (Koschmieder); a severe dust storm at 500 m.)
    const [fog, , dust] = mistOf({ fog: 1, dust: 1 });
    expect(Math.exp(-fog * 200)).toBeCloseTo(0.02, 3);
    expect(Math.exp(-dust * 500)).toBeCloseTo(0.02, 3);
    expect(Math.exp(-mistOf({ fog: 0.5, dust: 0 })[0] * 400)).toBeCloseTo(0.02, 3);
    // (Thinner the higher, by its own height; none more under 300 m below the gate's ground.)
    const at = mistAtEye(mistOf({ fog: 1, dust: 0 }), MIST.fogHigh);
    expect(at[0]).toBeCloseTo(fog / Math.E, 9);
    expect(mistAtEye(mistOf({ fog: 1, dust: 0 }), -1000)[0]).toBeCloseTo(mistAtEye(mistOf({ fog: 1, dust: 0 }), -300)[0], 12);
    // The sky through them too, and the light they give back the land's where the eye is.
    const sky = source('glSky360.ts');
    expect(sky).toContain('  if (u_skyHdr.x > 0.5) c = asSeen((u_skyHdr.y * textureLod(u_skyView, skyAt(normalize(up)), 0.0).rgb + u_globe.z * through * beyond) * veiled_ + mistLight_);');
    expect(sky).toContain('      gl.uniform4fv(u.u_mist, mist ? mistAtEye(mist, y) : [0, 1, 0, 1]);');
    expect(source('glTrial.ts')).toContain('    this.sky.mistLight = { fog: level, dust: level.map((c, i) => c * DUST_ALBEDO[i]!) };');
    expect(source('world.ts')).toContain('    mist: mistOf(w),');
  });

  it("veils the sun in them: its direct light dimmed, what they take of it given to the shade as much as goes on down, no light made", () => {
    const light = { direct: [1.6, 1.5, 1.4] as [number, number, number], ambient: [0.3, 0.35, 0.45] as [number, number, number], from: [0, 0.9, 0.44] as [number, number, number] };
    expect(mistVeil([0, 200, 0, 1500], light)).toEqual({ direct: light.direct, ambient: light.ambient });
    const level = (l: { direct: readonly number[]; ambient: readonly number[] }) => l.direct.map((d, i) => d * 0.9 + l.ambient[i]!);
    const fog = mistVeil(mistAtEye(mistOf({ fog: 1, dust: 0 }), 0), light);
    // (A thick fog over the eye, some 3.9 of it straight up: the sun's disc a few hundredths, the shadows gone, most of the light still come down.)
    expect(fog.direct[1] / light.direct[1]).toBeLessThan(0.05);
    level(fog).forEach((c, i) => {
      expect(c).toBeLessThanOrEqual(level(light)[i]! + 1e-12);
      expect(c).toBeGreaterThan(0.6 * level(light)[i]!);
    });
    // (A dust storm darker, its light the dust's colour: redder.)
    const dust = mistVeil(mistAtEye(mistOf({ fog: 0, dust: 1 }), 0), light);
    expect(level(dust)[1]!).toBeLessThan(level(fog)[1]!);
    expect(dust.ambient[0]! / dust.ambient[2]!).toBeGreaterThan(light.ambient[0]! / light.ambient[2]!);
    // The same on the far land and the planet (starLitAt), at the eye (glTrial.ts starLit), on the sun's glare.
    expect(source('globeGlsl.ts')).toContain('  mistVeil(high, direct, ambient, from.y);');
    expect(source('glTrial.ts')).toContain('    const out = { ...lit, ...mistVeil(mistAtEye(globe.mist, v.eye.y), lit) };');
    expect(source('glSky360.ts')).toContain('(1 - look.overcast.opacity) * (1 - 0.98 * eclipsed) * veiled(sun[1]) * this.sunSeen * this.glareInView(sun));');
  });
});
