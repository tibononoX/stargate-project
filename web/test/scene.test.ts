import { ATMOSPHERE_PRESETS, BIOMES, VARIANTS, climate, deriveEnvironment, isSeasonal, planetBody, surfaceTemperature, weatherAt, type Environment, type SkyClock } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { LOOKAHEAD, airMass, litBySky, nextWait, nightGlow, skyLook, skyOver, skySignature, starColor, sunAbove } from '../src/lib/atmosphere.ts';
import { skyClock } from '@stargate/shared';
import { ridgeAt } from '../src/lib/landscape.ts';
import { buildTerrain } from '../src/lib/terrain.ts';
import { CHEVRON_CENTERS, gateEmitters, gateLights, gateShade } from '../src/lib/gateLight.ts';
import { GROUND_LINE, PLATFORM, RING_BOTTOM, VIEW, buildMount, surroundOf } from '../src/lib/mount.ts';
import { buildScene, plantColor } from '../src/lib/scene.ts';
import { plantsIn } from '../src/lib/sway.ts';
import { weatherLook } from '../src/lib/weather.ts';

const COLORS = { front: 'rgb(60, 120, 50)', mid: 'rgb(80, 140, 70)', sky: '#87ceeb' };
const base: Environment = { ...deriveEnvironment(4242, COLORS), sky: 'atmosphere', moons: 0 };
const world = (preset: keyof typeof ATMOSPHERE_PRESETS, insolation = 1, temperature = 5778): Environment => ({
  ...base,
  atmosphere: { ...ATMOSPHERE_PRESETS[preset].atmosphere, clouds: 0 },
  star: { temperature, insolation },
});
const at = (altitude: number): SkyClock => ({ phase: 0.5, hour: 12, sun: { altitude, across: 0.5, ahead: Math.sqrt(Math.max(0, 1 - 0.25 - Math.sin((altitude * Math.PI) / 180) ** 2)) }, moons: [], starRotation: 0 });
const zenithOf = (look: { stops: { color: string }[] }) => rgb(look.stops[0]!.color);
const rgb = (css: string) => css.match(/\d+/g)!.slice(0, 3).map(Number) as [number, number, number];
const zenith = (env: Environment, altitude: number) => rgb(skyLook(env, at(altitude)).stops[0]!.color);
const horizon = (env: Environment, altitude: number) => rgb(skyLook(env, at(altitude)).stops.at(-1)!.color);

describe('the atmosphere', () => {
  it('makes an Earth sky blue by day, orange at the horizon at sunset, dark at night', () => {
    const [r, g, b] = zenith(world('earth'), 60);
    expect(b).toBeGreaterThan(g);
    expect(g).toBeGreaterThan(r);
    const [hr, hg, hb] = horizon(world('earth'), 0);
    expect(hr).toBeGreaterThan(hg);
    expect(hg).toBeGreaterThan(hb);
    expect(Math.max(...zenith(world('earth'), -25))).toBeLessThan(40);
  });

  it('draws the sun as a light: brighter than the sky round it at noon, at sunset and through dust, white-hot inside', () => {
    const lum = ([r, g, b]: number[]) => 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
    const dusty = { ...world('mars'), atmosphere: { ...world('mars').atmosphere, dust: 0.9 } };
    for (const [name, env] of [['earth', world('earth')], ['mars', world('mars')], ['dusty', dusty]] as const) {
      for (const altitude of [60, 8, 1]) {
        const look = skyLook(env, at(altitude));
        // Its middle clearly brighter than the glow round it (or as white as a screen shows).
        expect(lum(rgb(look.sun.core)), `${name} at ${altitude}°`).toBeGreaterThan(Math.min(245, lum(rgb(look.glow.inner)) * Number(look.glow.inner.split(',')[3]!.replace(')', '')) + 40));
        expect(lum(rgb(look.sun.core)), `${name} at ${altitude}°`).toBeGreaterThanOrEqual(lum(rgb(look.sun.color)));
        // Low in clear air, still a whole light (not faded with the sunset).
        if (name === 'earth') expect(look.sun.opacity, `earth at ${altitude}°`).toBeGreaterThan(0.9);
      }
    }
    // Down to the horizon, even through thick air (only red gets through, but the disc is there).
    const thick = { ...world('earth'), atmosphere: { ...world('earth').atmosphere, pressure: 1.9, dust: 0.16, haze: 0.1 } };
    // A star: in view, always whole and bright, however low and through however thick an air (the land hides it).
    const thicker = { ...thick, atmosphere: { ...thick.atmosphere, pressure: 5, dust: 0.6 } };
    for (const env of [thick, thicker]) {
      for (const altitude of [2, 0.5, 0, -2, -6, -10]) {
        const sun = skyLook(env, at(altitude)).sun;
        expect(sun.opacity, `${altitude}°`).toBe(1);
        expect(lum(rgb(sun.core)), `${altitude}°`).toBeGreaterThan(180);
        expect(lum(rgb(sun.color)), `${altitude}°`).toBeGreaterThan(135);
      }
    }
    expect(skyLook(world('earth'), at(-13)).sun.opacity).toBe(0);
    // It keeps its star's colour, as the light on the land does: a red dwarf's sun is peach, not white.
    const dwarf = { ...world('airless'), star: { temperature: 3260, insolation: 1 } };
    const [dr, , db] = rgb(skyLook(dwarf, at(40)).sun.core);
    expect(dr - db).toBeGreaterThan(40);
    const hot = { ...world('airless'), star: { temperature: 11000, insolation: 1 } };
    const [hr, , hb] = rgb(skyLook(hot, at(40)).sun.core);
    expect(hb).toBeGreaterThan(hr);
    // Orange at sunset, white at noon.
    const [r, , b] = rgb(skyLook(world('earth'), at(1)).sun.color);
    expect(r - b).toBeGreaterThan(60);
    expect(Math.min(...rgb(skyLook(world('earth'), at(60)).sun.core))).toBeGreaterThan(230);
  });

  it('lights an airless world by the sun alone: full while its disc is up, as much as shows as it sets, then night', () => {
    const lum = (l: { r: number; g: number; b: number }) => 0.2126 * l.r + 0.7152 * l.g + 0.0722 * l.b;
    const airless = world('airless');
    const noon = lum(skyLook(airless, at(60)).light);
    // No air: a low sun lights the land (and the gate, the stones facing us) as fully as a high one.
    expect(lum(skyLook(airless, at(4)).light)).toBeCloseTo(noon, 0);
    const half = lum(skyLook(airless, at(0)).light);
    const night = lum(skyLook(airless, at(-3)).light);
    expect(half).toBeLessThan(noon * 0.9); // half the light, which the eye sees as more than half
    expect(half).toBeGreaterThan(night + (noon - night) * 0.3);
    expect(skyLook(airless, at(-3)).night).toBe(1);
    expect(skyLook(airless, at(4)).night).toBe(0);
    // In the star's own colour: a red dwarf's light is orange, unreddened by any air.
    const red = skyLook({ ...airless, star: { ...airless.star, temperature: 3300 } }, at(30)).light;
    expect(red.r).toBeGreaterThan(red.b * 1.3);
    expect(sunAbove(airless, 0)).toBeCloseTo(0.5, 6);
    // With air, the low sun is dimmer than the high one, and dusk is long.
    expect(lum(skyLook(world('earth'), at(4)).light)).toBeLessThan(lum(skyLook(world('earth'), at(60)).light) * 0.9);
    expect(skyLook(world('earth'), at(-3)).night).toBeLessThan(1);
  });

  it("lights the night with a gas giant's light, in its colour, more when it is fuller and bigger", () => {
    const night = at(-30);
    const env = world('earth');
    const dark = skyLook(env, night).light;
    const blue = { r: 70, g: 120, b: 220 };
    const full = skyLook(env, night, { lit: 1, radius: 450, altitude: 30, color: blue }).light;
    const thin = skyLook(env, night, { lit: 0.2, radius: 450, altitude: 30, color: blue }).light;
    const small = skyLook(env, night, { lit: 1, radius: 60, altitude: 30, color: blue }).light;
    expect(full.b).toBeGreaterThan(dark.b);
    expect(full.b - dark.b).toBeGreaterThan(full.r - dark.r);
    expect(full.b).toBeGreaterThan(thin.b);
    expect(full.b).toBeGreaterThan(small.b);
    // A night, not a day: well below the noon light (its colour a little stronger than the giant's own).
    const bright = (l: { r: number; g: number; b: number }) => 0.2126 * l.r + 0.7152 * l.g + 0.0722 * l.b;
    expect(bright(full)).toBeLessThan(bright(skyLook(env, at(60)).light) * 0.5);
    // The land only: the sky keeps its colours.
    expect(skyLook(env, night, { lit: 1, radius: 450, altitude: 30, color: blue }).stops).toEqual(skyLook(env, night).stops);
    // Nothing from a new (unlit) giant.
    expect(skyLook(env, night, { lit: 0, radius: 450, altitude: 30, color: blue }).light).toEqual(dark);
  });

  it('darkens the day by the share of the sun a gas giant or a moon covers, to almost night at totality', () => {
    const env = world('earth');
    const noon = skyLook(env, at(50));
    const half = skyLook(env, at(50), null, 0.5);
    const total = skyLook(env, at(50), null, 1);
    const bright = (l: { r: number; g: number; b: number }) => 0.2126 * l.r + 0.7152 * l.g + 0.0722 * l.b;
    expect(bright(half.light)).toBeLessThan(bright(noon.light));
    expect(bright(total.light)).toBeLessThan(bright(half.light) * 0.5);
    // Night all but in name: a trace of light stays (scattered in from beyond the shadow).
    expect(total.night).toBeGreaterThan(0.97);
    expect(total.stars).toBeGreaterThan(noon.stars);
    // No glow round a hidden sun: the air around is in the shadow.
    const alphaOf = (css: string) => Number(css.match(/[\d.]+(?=\))/)![0]);
    expect(alphaOf(total.glow.inner)).toBeLessThan(0.01);
    expect(alphaOf(half.glow.inner)).toBeLessThan(alphaOf(noon.glow.inner));
    expect(Math.max(...zenithOf(total))).toBeLessThan(Math.max(...zenithOf(noon)));
  });

  it("colours the night by the air's own glow: green over oxygen, ruddy over CO₂, orange under haze", () => {
    const tint = (preset: keyof typeof ATMOSPHERE_PRESETS) => nightGlow(world(preset).atmosphere);
    const [er, eg, eb] = tint('earth');
    expect(eg).toBeGreaterThan(er);
    expect(eg).toBeGreaterThan(eb);
    const [mr, mg, mb] = tint('mars');
    expect(mr).toBeGreaterThan(mg);
    expect(mr).toBeGreaterThan(mb);
    const [tr, , tb] = tint('titan');
    expect(tr).toBeGreaterThan(tb);
    // As dark as ever: only its hue changes (luminance 1, scaled by the same airglow everywhere).
    for (const p of ['earth', 'mars', 'titan'] as const) expect(0.2126 * tint(p)[0] + 0.7152 * tint(p)[1] + 0.0722 * tint(p)[2]).toBeCloseTo(1, 6);
    const [r, g, b] = zenith(world('earth'), -40);
    expect(g).toBeGreaterThanOrEqual(r);
    expect(Math.max(r, g, b)).toBeLessThan(40);
  });

  it('turns a dusty CO₂ sky butterscotch and an airless one black', () => {
    const [r, g, b] = zenith(world('mars', 0.43), 50);
    expect(r).toBeGreaterThan(g);
    expect(g).toBeGreaterThan(b);
    expect(zenith(world('airless'), 60)).toEqual([0, 0, 0]);
    expect(skyLook(world('airless'), at(60)).stars).toBe(1);
  });

  it('tints a Titan-like haze orange, a red dwarf\'s sunlight orange', () => {
    const [r, , b] = zenith(world('titan', 0.011), 60);
    expect(r).toBeGreaterThan(b);
    const [sr, sg, sb] = starColor(3200);
    expect(sr).toBeGreaterThan(sg);
    expect(sg).toBeGreaterThan(sb);
  });

  it('lights the land (and the gate) warm in the golden hour, orange under a red dwarf, ochre under Titan haze', () => {
    const golden = skyLook(world('earth'), at(4)).light;
    expect(golden.r).toBeGreaterThan(golden.b);
    const dwarf = skyLook(world('earth', 1, 3200), at(30)).light;
    expect(dwarf.r - dwarf.b).toBeGreaterThan(60);
    const titan = skyLook(world('titan', 0.011), at(60)).light;
    expect(titan.r).toBeGreaterThan(titan.b * 1.5);
    expect(gateShade(dwarf)![0]).toBeGreaterThan(gateShade(dwarf)![2]);
  });

  it('lights the land by the sky it stands under at the golden hours: as bright as that sky, in its colour and its clouds’', () => {
    const cloudy = { ...world('earth'), atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0.4 } };
    const mean = (c: { r: number; g: number; b: number }) => (c.r + c.g + c.b) / 3;
    const dawn = skyLook(cloudy, at(-0.5)).light;
    // (It was near black, under a bright orange sky: the owner's screenshot.)
    expect(mean(dawn)).toBeGreaterThan(80);
    expect(dawn.r).toBeGreaterThan(1.4 * dawn.b);
    // Warmer under clouds the low sun lights than under a clear sky.
    const clear = skyLook(world('earth'), at(-0.5)).light;
    expect(dawn.r / dawn.b).toBeGreaterThan(clear.r / clear.b);
    // Nights and days as ever: the sun outshines the sky, and the night's own sky counts for nothing more.
    const own: [number, number, number] = [0.2, 0.22, 0.24];
    for (const altitude of [-30, -10, 24, 60]) expect(litBySky(own, [0.5, 0.4, 0.3], altitude, 1)).toEqual(own);
    expect(litBySky(own, [0.5, 0.4, 0.3], 0, 0)).toEqual(own);
    // The whole sky together: its own colour when it is all one, the clouds' by their share.
    skyOver(() => [0.2, 0.4, 0.6], { color: [1, 0, 0], cover: 0 }).forEach((v, i) => expect(v).toBeCloseTo([0.2, 0.4, 0.6][i]!, 6));
    expect(skyOver(() => [0.2, 0.4, 0.6], { color: [1, 0.5, 0.1], cover: 0.5 })[0]).toBeGreaterThan(0.6);
  });

  it('lays the sky’s own colour over the land at the golden hours: none by day, at night, without air or under a black storm', () => {
    const cloudy = { ...world('earth'), atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0.4 } };
    const wash = skyLook(cloudy, at(0)).wash!;
    expect(wash.amount).toBeGreaterThan(0.1);
    expect(wash.amount).toBeLessThan(0.2);
    expect(wash.color.r).toBeGreaterThan(1.5 * wash.color.b);
    for (const altitude of [-20, 20, 60]) expect(skyLook(cloudy, at(altitude)).wash, String(altitude)).toBeNull();
    expect(skyLook(world('airless'), at(0)).wash).toBeNull();
    const storm = weatherLook(skyLook(cloudy, at(0)), weatherAt(base, 1, 0, 'storm'));
    expect(storm.wash!.amount).toBeLessThan(0.6 * wash.amount);
  });

  it('never dims the land as the sun climbs, whatever the air', () => {
    for (const preset of ['earth', 'mars', 'titan'] as const)
      for (const clouds of [0, 0.4, 0.8]) {
        const env = { ...world(preset), atmosphere: { ...ATMOSPHERE_PRESETS[preset].atmosphere, clouds } };
        let most = 0;
        for (let altitude = -12; altitude <= 40; altitude++) {
          const { r, g, b } = skyLook(env, at(altitude)).light;
          const bright = 0.2126 * r + 0.7152 * g + 0.0722 * b;
          expect(bright, `${preset} ${clouds} ${altitude}`).toBeGreaterThan(most - 7);
          most = Math.max(most, bright);
        }
      }
  });

  it('lights the land white at an Earth noon, darker and warmer near sunset', () => {
    expect(skyLook(world('earth'), at(60)).light).toEqual({ r: 255, g: 255, b: 255 });
    const dusk = skyLook(world('earth'), at(1)).light;
    expect(dusk.r).toBeLessThan(200);
    expect(skyLook(world('earth'), at(-30)).night).toBe(1);
  });

  it('shows the painted sky by day and the computed one at night', () => {
    const painted = { ...world('earth'), sky: 'painted' as const };
    expect(skyLook(painted, at(50)).computedOpacity).toBe(0);
    expect(skyLook(painted, at(-20)).computedOpacity).toBe(1);
    expect(skyLook(world('earth'), at(50)).computedOpacity).toBe(1);
  });

  it('changes smoothly through a sunset: no jump between moments 100 ms apart', () => {
    const env: Environment = { ...world('earth'), day: { minutes: 30, offset: 0, latitude: 20 } };
    const sig = (t: number) => skySignature(skyLook(env, skyClock(env, 1, t)), []);
    // Hour 17 to 19 of a 30-minute day, in steps of 100 ms.
    const day = 30 * 60_000;
    let worst = 0;
    let prev = sig((17 / 24) * day);
    for (let t = (17 / 24) * day; t < (19 / 24) * day; t += 100) {
      const next = sig(t + 100);
      next.forEach((v, i) => (worst = Math.max(worst, Math.abs(v - prev[i]!))));
      prev = next;
    }
    expect(worst).toBeLessThanOrEqual(2);
  });

  it('updates as soon as the sky would visibly change, rarely when it does not', () => {
    expect(nextWait([0, 0], [0, 0])).toBe(LOOKAHEAD);
    expect(nextWait([0, 0], [0, 10])).toBe(100);
    expect(nextWait([0], [1000])).toBe(50);
  });

  it('uses real air masses', () => {
    expect(airMass(90)).toBeCloseTo(1, 2);
    expect(airMass(0)).toBeGreaterThan(35);
  });
});

describe('the biome scene', () => {
  const scene = (biome: Environment['biome'], over: Partial<Parameters<typeof buildScene>[0]> = {}) =>
    buildScene({ seed: 4242, environment: { ...base, biome }, colors: COLORS, width: 1920, height: 1080, viewportWidth: 1920, viewportHeight: 1080, temperature: 15, ...over });

  it('is the same for the same planet, different for another seed', () => {
    expect(scene('forest')).toEqual(scene('forest'));
    expect(scene('forest', { seed: 4243 }).details).not.toEqual(scene('forest').details);
  });

  it('draws something for every biome', () => {
    for (const biome of BIOMES) {
      const s = scene(biome);
      expect(s.details.length + s.far.length + s.hills.length, biome).toBeGreaterThan(0);
      for (const shape of [...s.details, ...s.far, ...s.hills, ...s.glow]) expect(shape.d, biome).not.toMatch(/NaN|undefined/);
    }
  });

  it('is the same land all year in a seasonal biome: its ranges, its ground, its stars, every tree in its place', () => {
    // (So that one season's look can fade into the next one's: PlanetScene.)
    for (const biome of BIOMES.filter(isSeasonal)) {
      const looks = VARIANTS[biome]!.map((variant) => scene(biome, { environment: { ...base, biome, variant } }));
      const trees = (s: (typeof looks)[number]) => new Set([...s.hills, ...s.details].flatMap((shape) => plantsIn(shape.d)).flatMap(({ plant }) => (plant && ['tree', 'conifer', 'palm', 'bare'].includes(plant.kind) ? [`${plant.x} ${plant.y}`] : [])));
      const [first, ...others] = looks;
      for (const look of others) {
        expect(look.ranges.map((r) => r.skyline), biome).toEqual(first!.ranges.map((r) => r.skyline));
        expect([look.ground, look.stars, look.horizon], biome).toEqual([first!.ground, first!.stars, first!.horizon]);
        for (const tree of trees(first!)) expect(trees(look).has(tree), `${biome} ${tree}`).toBe(true);
      }
      if (biome !== 'tundra') expect(trees(first!).size, biome).toBeGreaterThan(0);
    }
  });

  it('sits boulders on the near hills under their whole width, even on a slope', () => {
    for (const seed of [1, 7, 42, 4242, 12487]) {
      // The scene's own land: its ranges by the planet's gravity too.
      const ridge = buildTerrain({ seed, environment: { ...base, biome: 'rocky' }, width: 1920, height: 1080, viewportWidth: 1920, temperature: 15, gravity: planetBody({ ...base, biome: 'rocky' }, seed).gravity }).nearRidge;
      const ground = (x: number) => (ridgeAt(ridge, (x / 1920) * 100) / 100) * 1080;
      const rocks = scene('rocky', { seed }).hills.find((d) => d.fill === 'm0')!;
      for (const sub of rocks.d.split('Z').filter(Boolean)) {
        const pts = [...sub.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((m) => [Number(m[1]), Number(m[2])] as const);
        const xs = pts.map(([x]) => x);
        for (const x of [Math.min(...xs), Math.max(...xs)]) {
          const lowest = Math.max(...pts.filter(([px]) => Math.abs(px - x) < 0.5).map(([, y]) => y));
          expect(lowest, `seed ${seed}`).toBeGreaterThanOrEqual(ground(x));
        }
      }
    }
  });

  it('draws less with less detail, and no aurora over an airless world', () => {
    const count = (s: ReturnType<typeof scene>) => s.details.reduce((n, d) => n + d.d.split('Z').length, 0);
    expect(count(scene('forest', { environment: { ...base, biome: 'forest', detail: 0.2 } }))).toBeLessThan(count(scene('forest')));
    const airless = scene('rocky', { environment: { ...base, biome: 'rocky', atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere } });
    expect(airless.aurora).toBeNull();
  });

  it('leaves rain and snow to the weather, which snows on ice worlds and rains on warm wet ones', () => {
    expect(scene('ice').particles.some((p) => p.kind === 'snow' || p.kind === 'rain')).toBe(false);
    const ice = { ...base, biome: 'ice' as const, atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere }, star: { temperature: 5778, insolation: 0.6 } };
    expect((climate(ice).snow ?? 0) + (climate(ice).blizzard ?? 0)).toBeGreaterThan(0.2);
    const wet = { ...base, biome: 'jungle' as const, atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0.6 }, star: { temperature: 5778, insolation: 1.2 } };
    expect(surfaceTemperature(wet)).toBeGreaterThan(5);
    expect(climate(wet).rain ?? 0).toBeGreaterThan(0.2);
  });

  it('greens plants under the Sun, darkens them under red dwarfs', () => {
    const sun = plantColor(5800);
    expect(sun.g).toBeGreaterThan(sun.r);
    const dwarf = plantColor(3000);
    expect(dwarf.r + dwarf.g + dwarf.b).toBeLessThan(sun.r + sun.g + sun.b);
  });
});

describe('what the gate stands on', () => {
  const gate = { cx: 960, top: 54, size: 650 };
  const mount = (m: Environment['mount']) => buildMount({ seed: 7, environment: { ...base, mount: m }, gate, width: 1920, height: 1080 });
  const groundTop = (clip: string, x: number) => {
    const points = [...clip.matchAll(/([\d.]+)px ([\d.]+)px/g)].map((p) => [Number(p[1]), Number(p[2])] as const);
    return points.reduce((best, p) => (Math.abs(p[0] - x) < Math.abs(best[0] - x) ? p : best))[1];
  };
  const cut = gate.top + GROUND_LINE * gate.size;
  const radius = (378 / 800) * gate.size;

  it('cuts the ring where the owner put the ruler: 58 % of its radius below the centre', () => {
    expect(GROUND_LINE * 800).toBeCloseTo(398 + 0.58 * 378, 5);
    expect(RING_BOTTOM - GROUND_LINE).toBeGreaterThan(0.18);
  });

  it('sinks the ring in level ground, drawn in front of it, across its whole width', () => {
    const m = mount('buried');
    expect(m.inFront).toBe(true);
    for (const dx of [0, -0.4 * gate.size, 0.4 * gate.size, -radius, radius]) {
      expect(Math.abs(groundTop(m.ground, gate.cx + dx) - cut)).toBeLessThan(0.006 * gate.size);
    }
    expect(groundTop(m.ground, 0)).toBeGreaterThan(cut);
  });

  it('sets it into a solid stone platform built for people: a landing, then gentle stairs to the ground', () => {
    const m = mount('ramp');
    expect(m.inFront).toBe(true);
    const ys = (d: string) => [...d.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((p) => Number(p[2]));
    // The landing starts where the ring goes in; the platform's top continues behind it, behind the gate.
    expect(Math.min(...ys(m.shapes[0]!.d))).toBeCloseTo(cut, 0);
    expect(Math.max(...ys(m.behind[0]!.d))).toBeCloseTo(cut, 0);
    // Six risers of 17 cm and a 1.6 m landing: steps a person can walk, a landing to step out onto.
    expect(Math.round(PLATFORM.height / PLATFORM.rise)).toBe(6);
    expect(PLATFORM.rise).toBeLessThanOrEqual(0.18);
    expect(PLATFORM.tread).toBeGreaterThanOrEqual(0.28);
    expect(PLATFORM.landing).toBeGreaterThan(1.2);
    // The face is solid to the ground: the ground meets the platform's foot, below the landing.
    const face = m.shapes.find((sh) => sh.fill === 'stone')!;
    const foot = Math.max(...ys(face.d));
    expect(Math.abs(groundTop(m.ground, gate.cx) - foot)).toBeLessThan(0.006 * gate.size); // the edge has a little noise
    expect(foot - cut).toBeGreaterThan(0.1 * gate.size);
    // Seen from eye height (1.7 m), the 1.6 m landing, 0.7 m below the eyes, is only a thin strip.
    expect(VIEW.eye).toBeCloseTo(1.7);
    expect(Math.max(...ys(m.shapes[0]!.d)) - cut).toBeLessThan(0.03 * gate.size);
  });

  it('lines a bare buried foot with stones here and there, of their own sizes, never in a row or flat-bottomed', () => {
    for (const biome of ['crystal', 'ice', 'volcanic'] as const) {
      const m = buildMount({ seed: 7, environment: { ...base, biome, mount: 'buried' }, gate, width: 1920, height: 1080 });
      // Just after the dark rim where the ring goes in.
      const rimAt = m.shapes.findIndex((sh) => sh.stroke === 'f2' && sh.opacity === 0.8);
      const stones = [...m.shapes[rimAt + 1]!.d.matchAll(/M([^Z]+)Z/g)].map((sub) => [...sub[1]!.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((p) => [Number(p[1]), Number(p[2])] as const));
      expect(stones.length, biome).toBeGreaterThan(5);
      const widths = stones.map((pts) => Math.max(...pts.map((p) => p[0])) - Math.min(...pts.map((p) => p[0])));
      const centres = stones.map((pts) => pts.reduce((sum, p) => sum + p[0], 0) / pts.length).sort((a, b) => a - b);
      const gaps = centres.slice(1).map((c, i) => c - centres[i]!);
      expect(Math.max(...widths) / Math.min(...widths), biome).toBeGreaterThan(1.5);
      expect(Math.max(...gaps) / Math.min(...gaps), biome).toBeGreaterThan(1.5);
      // Their lowest two corners never level (a ruled bottom).
      for (const pts of stones) {
        const ys = pts.map((p) => p[1]).sort((a, b) => b - a);
        expect(ys[0]! - ys[1]!).toBeGreaterThan(0);
      }
    }
  });

  it('follows the gate and has no broken numbers', () => {
    for (const m of [mount('ramp'), mount('buried')]) {
      expect(m.ground).not.toMatch(/NaN/);
      for (const s of m.shapes) expect(s.d).not.toMatch(/NaN|undefined/);
    }
    const small = buildMount({ seed: 7, environment: { ...base, mount: 'buried' }, gate: { cx: 187, top: 49, size: 375 }, width: 1920, height: 1080 });
    expect(groundTop(small.ground, 187)).toBeCloseTo(49 + GROUND_LINE * 375, -1);
  });
});

describe('the night', () => {
  it('has no light that comes from nowhere: the sky as dark as it looks, the moon, nothing else (the owner, 2026-12-08)', () => {
    const lum = (c: { r: number; g: number; b: number }) => 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
    const night = { ...at(-40), moons: [] };
    const dark = skyLook(world('earth'), night);
    const [r, g, b] = horizon(world('earth'), -40);
    expect(lum(dark.light)).toBeLessThan(1.3 * lum({ r, g, b }));
    expect(lum(dark.cloud)).toBeLessThan(1.4 * lum({ r, g, b }));
    const moonlit = skyLook(world('earth'), { ...night, moons: [{ ...skyClock({ ...world('earth'), moons: 1 }, 1, 0).moons[0]!, altitude: 45, illumination: 1, size: 1 }] });
    expect(lum(moonlit.light)).toBeGreaterThan(2 * lum(dark.light));
    expect(lum(moonlit.cloud)).toBeLessThan(1.2 * lum(moonlit.light));
    // At dusk the clouds still catch the sun.
    const dusk = skyLook(world('earth'), at(-4));
    const sinking = skyLook(world('earth'), at(-12));
    expect(lum(dusk.cloud)).toBeGreaterThan(1.5 * lum(sinking.cloud));
  });
});

describe('the gate at night', () => {
  it('keeps full daylight unfiltered, darkens with the land, as dark as it is at night, warms at sunset', () => {
    expect(gateShade(null)).toBeNull();
    expect(gateShade({ r: 255, g: 255, b: 255 })).toBeNull();
    const night = gateShade(skyLook(world('earth'), at(-30)).light)!;
    expect(Math.max(...night)).toBeLessThan(0.08);
    expect(Math.min(...night)).toBeGreaterThan(0.02);
    expect(gateShade({ r: 0, g: 0, b: 0 })).toEqual([0, 0, 0]);
    const [r, , b] = gateShade({ r: 200, g: 120, b: 80 })!;
    expect(r).toBeGreaterThan(b);
  });
});

describe("the gate's own lights", () => {
  it('lights the chevrons in locking order, then the lock chevron', () => {
    expect(gateLights(0, false, false)).toEqual({ chevrons: [], horizon: false });
    expect(gateLights(3, false, false).chevrons).toEqual([0, 1, 2]);
    expect(gateLights(7, true, true)).toEqual({ chevrons: [0, 1, 2, 3, 4, 5, 6, 8], horizon: true });
    expect(CHEVRON_CENTERS[8]).toEqual([400, 36]);
    // Chevrons 3 and 4 are the low ones beside the ground; 7 and 8 are under it.
    expect(CHEVRON_CENTERS[2]![1]).toBeLessThan(GROUND_LINE * 800);
    expect(CHEVRON_CENTERS[6]![1]).toBeGreaterThan(GROUND_LINE * 800);
  });

  it('casts light that falls off with distance, from the event horizon and the low chevrons only', () => {
    const gate = { cx: 960, top: 54, size: 650 };
    const cut = gate.top + GROUND_LINE * gate.size;
    const none = gateEmitters(gate, gateLights(0, false, false), cut, 1);
    expect(none).toEqual([]);
    const high = gateEmitters(gate, gateLights(2, false, false), cut, 1);
    expect(high).toEqual([]); // chevrons 1 and 2 are too high to light the ground
    const open = gateEmitters(gate, gateLights(8, true, true), cut, 1); // an eight-chevron dial
    expect(open).toHaveLength(2);
    const [horizon, chevrons] = open;
    expect(horizon!.color[2]).toBeGreaterThan(horizon!.color[0]); // blue-white
    expect(chevrons!.color[0]).toBeGreaterThan(chevrons!.color[2]); // orange
    expect(chevrons!.mask.split('radial-gradient').length - 1).toBe(2); // chevrons 3 and 4: 7 and 8 are below the ground
    // A seventh chevron (buried) adds no light: the same pools as with six.
    expect(gateEmitters(gate, gateLights(7, false, false), cut, 1)).toEqual(gateEmitters(gate, gateLights(6, false, false), cut, 1));
    const alphas = [...horizon!.mask.matchAll(/rgba\(0, 0, 0, ([\d.]+)\)/g)].map((m) => Number(m[1]));
    expect(alphas).toEqual([...alphas].sort((a, b) => b - a)); // brightest at the gate's foot
    expect(gateEmitters(gate, gateLights(0, false, true), cut, 0.2)[0]!.color[2]).toBeLessThan(horizon!.color[2]); // dimmer by day
  });
});

describe('the ground the gate stands on', () => {
  const gate = { cx: 960, top: 54, size: 650 };
  const cut = gate.top + GROUND_LINE * gate.size;
  const build = (biome: Environment['biome'], mount: Environment['mount'], seed = 7) =>
    buildMount({ seed, environment: { ...base, biome, mount }, gate, width: 1920, height: 1080, viewportWidth: 1920, viewportHeight: 1080 });
  const points = (clip: string) => [...clip.matchAll(/([\d.]+)px ([\d.]+)px/g)].map((m) => [Number(m[1]), Number(m[2])] as const);

  it('rolls differently from seed to seed, but stays level under the gate', () => {
    const edge = (seed: number) => points(build('plains', 'buried', seed).ground).filter(([, y]) => y < 1080);
    const a = edge(1);
    const b = edge(2);
    expect(a.map(([, y]) => Math.round(y))).not.toEqual(b.map(([, y]) => Math.round(y)));
    for (const [x, y] of a) if (Math.abs(x - gate.cx) < 0.5 * gate.size) expect(Math.abs(y - cut)).toBeLessThan(0.006 * gate.size);
  });

  it("has the biome's things on it, and nothing on the platform or its stairs", () => {
    for (const biome of BIOMES) {
      for (const mount of ['ramp', 'buried'] as const) {
        const m = build(biome, mount);
        expect(m.shapes.length, `${biome} ${mount}`).toBeGreaterThan(3);
        for (const sh of m.shapes) expect(sh.d, `${biome} ${mount}`).not.toMatch(/NaN|undefined/);
      }
    }
    const grass = build('plains', 'ramp').shapes.filter((sh) => sh.fill === 'f1');
    const stairsBottom = cut + 0.25 * gate.size;
    for (const sh of grass) {
      for (const sub of sh.d.split('M').filter(Boolean)) {
        const [x, y] = (sub.match(/-?[\d.]+/g) ?? []).map(Number);
        if (Math.abs(x! - gate.cx) < 0.3 * gate.size) expect(y!).toBeGreaterThan(stairsBottom - 0.06 * gate.size);
      }
    }
  });

  it("stands a beach's gate on sand across the whole width, the sea flat behind it", () => {
    const shore = points(build('beach', 'buried').ground);
    const xs = shore.map(([x]) => x);
    expect(Math.min(...xs)).toBeLessThanOrEqual(0);
    expect(Math.max(...xs)).toBeGreaterThanOrEqual(1920);
    const env = { ...base, biome: 'beach' as const };
    const scene = buildScene({ seed: 5, environment: env, colors: COLORS, width: 1920, height: 1080, viewportWidth: 1920, viewportHeight: 1080, temperature: 20 });
    expect(scene.sea?.y).toBe(scene.horizon);
    expect(buildScene({ seed: 5, environment: { ...env, biome: 'forest' }, colors: { front: 'green', mid: 'green', sky: 'blue' }, width: 1920, height: 1080, viewportWidth: 1920, viewportHeight: 1080, temperature: 20 }).sea).toBeNull();
  });
});

describe('around the gate', () => {
  const gate = { cx: 960, top: 54, size: 650 };
  const build = (seed: number, biome: Environment['biome'] = 'forest') =>
    buildMount({ seed, environment: { ...base, biome, mount: 'buried' }, gate, width: 1920, height: 1080, viewportWidth: 1920, viewportHeight: 1080 });
  const isTree = (slot?: string) => !!slot && /^(tree|t\d[abc][sdl]$)/.test(slot);
  const trees = (m: ReturnType<typeof build>) => [...m.shapes, ...m.behind].filter((sh) => isTree(sh.fill) || isTree(sh.stroke));

  it('surrounds the gate with trees on some seeds and leaves it alone in the open on others', () => {
    const counts = Array.from({ length: 40 }, (_, seed) => trees(build(seed)).length);
    expect(counts.some((c) => c === 0)).toBe(true);
    expect(counts.some((c) => c > 10)).toBe(true);
  });

  it('walls some gates in with tall trees, far ones lighter than near ones, drawn far to near', () => {
    const walled = Array.from({ length: 60 }, (_, seed) => seed).filter((seed) => surroundOf(seed, 'forest') === 'wall');
    expect(walled.length).toBeGreaterThan(5);
    const m = build(walled[0]!);
    const tall = trees(m).filter((sh) => {
      const ys = [...sh.d.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((x) => Number(x[2]));
      return Math.min(...ys) < gate.top + 0.2 * gate.size;
    });
    expect(tall.length).toBeGreaterThan(5);
    // Behind the ring too: the view is closed.
    expect(m.behind.filter((sh) => isTree(sh.fill)).length).toBeGreaterThan(60);
    expect(Array.from({ length: 60 }, (_, seed) => surroundOf(seed, 'plains')).includes('wall')).toBe(false);
  });

  it('never puts a near tree in front of the ring', () => {
    for (let seed = 0; seed < 30; seed++) {
      for (const sh of build(seed).shapes.filter((x) => isTree(x.fill))) {
        const xs = [...sh.d.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((m) => Number(m[1]));
        const nearest = Math.min(...xs.map((x) => Math.abs(x - gate.cx)));
        expect(nearest, `seed ${seed}`).toBeGreaterThan(0.45 * gate.size);
      }
    }
  });
});
