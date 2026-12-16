// The eye out in its star system and Supercruise (docs/real-sky-plan/10 phase 6; src/tuner/camera/space.ts), and what is drawn from where it is
// (world.ts skyFrom and planetsFrom, glSky360.ts, glTrial.ts, CameraTrial.tsx: read as text, they need a page).
import { readFileSync } from 'node:fs';
import { planetBody, seededPlanet } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { heavensAt, type V3 } from '../src/tuner/camera/heavens.ts';
import { homeAsDrawn, neighbourLight, neighbourLightsOf, neighboursOf } from '../src/tuner/camera/neighbours.ts';
import {
  AWAY,
  CRUISE_LEAST,
  CRUISE_TOP,
  FALL,
  FAR_FROM,
  FAR_TO,
  GROW,
  HOME_DISC,
  LIGHT,
  MASS_HOLD,
  bodiesOf,
  craftFrom,
  cruised,
  edgeOf,
  farFrom,
  frameOf,
  isFar,
  mostAt,
  outOfLand,
  reachOf,
  sunFrom,
  sunsFrom,
  withinEdge,
  withinReach,
  type Body,
} from '../src/tuner/camera/space.ts';
import { withinSphere } from '../src/tuner/camera/space.ts';
import { airLayers } from '../src/tuner/camera/air.ts';
import { starSystem } from '@stargate/shared';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
const T = 1.765e12;
const AU = 1.495978707e11;
const worldOf = (seed: number) => {
  const env = seededPlanet(seed);
  const radius = planetBody(env, seed).radiusKm * 1000;
  return { env, radius, at: (t: number) => heavensAt(env, seed, t, env.day.latitude, 0) };
};
const len = (v: readonly number[]) => Math.hypot(v[0]!, v[1]!, v[2]!);
const minus = (a: readonly number[], b: readonly number[]): V3 => [a[0]! - b[0]!, a[1]! - b[1]!, a[2]! - b[2]!];
const near = (a: readonly number[], b: readonly number[], digits = 9) => [0, 1, 2].forEach((i) => expect(a[i]).toBeCloseTo(b[i]!, digits));

describe('the eye out in space (phase 6)', () => {
  const { env, radius, at } = worldOf(3000);
  const h = at(T);
  const bodies = bodiesOf(h, radius);

  it('has every body where the sky has it, from the planet\'s middle in its land\'s frame, each one\'s pull as far as it holds', () => {
    expect(bodies[0]).toMatchObject({ key: 'home', at: [0, 0, 0], radius });
    const sun = bodies.find((b) => b.kind === 'sun')!;
    near(sun.at.map((c) => c / h.sunFar), h.sun);
    expect(sun.radius / h.sunFar).toBeCloseTo(h.sunRadius, 12);
    expect(sun.sphere).toBe(Infinity);
    for (const p of h.planets) near(bodies.find((b) => b.key === `planet${p.index}`)!.at.map((c) => c / p.far), p.way);
    // (An Earth-like world at 1.1 AU from a Sun-like star: its pull holds some 1.5 million km round it, the Earth's.)
    expect(h.home.sphere).toBeGreaterThan(0.8e9);
    expect(h.home.sphere).toBeLessThan(3e9);
    for (const p of h.planets) expect(p.sphere).toBeLessThan(p.far);
    expect(env.world).not.toBe('earth');
  });

  it('is held by the body of the smallest sphere it is in, else by the sun', () => {
    expect(frameOf(bodies, [0, 2 * radius, 0]).key).toBe('home');
    const p = bodies.find((b) => b.kind === 'planet')!;
    expect(frameOf(bodies, [p.at[0] + 4 * p.radius, p.at[1], p.at[2]]).key).toBe(p.key);
    // (Halfway to the sun: out of every planet's pull.)
    expect(frameOf(bodies, h.sun.map((c) => c * h.sunFar * 0.5) as unknown as V3).kind).toBe('sun');
  });

  it('goes from the planet\'s frame to the system\'s and back; out there still among the stars, the planet turning under it', () => {
    const craft = { at: [0, 50 * radius, 0] as V3, ahead: [0, 0, -1] as V3, up: [0, 1, 0] as V3 };
    const e = farFrom(h, bodies, craft);
    expect(e.of).toBe('home');
    const back = craftFrom(h, bodies, e);
    near(back.at.map((c) => c / radius), craft.at.map((c) => c / radius), 6);
    near(back.ahead, craft.ahead, 12);
    // (An hour on, the same eye: as far from the planet, its way the same among the stars, the planet turned under it.)
    const h2 = at(T + 3_600_000);
    const later = craftFrom(h2, bodiesOf(h2, radius), e);
    expect(len(later.at) / len(craft.at)).toBeCloseTo(1, 9);
    expect(len(minus(later.at, craft.at)) / len(craft.at)).toBeGreaterThan(1e-3);
    near(outOfLand(h2, later.ahead), outOfLand(h, craft.ahead), 12);
    // (Out past FAR_FROM radii, back in under FAR_TO: never in and out at its very edge.)
    const at29 = [0, 29.5 * radius, 0] as V3;
    expect([isFar([0, (FAR_FROM + 0.1) * radius, 0], radius, false), isFar(at29, radius, false), isFar(at29, radius, true), isFar([0, (FAR_TO - 0.1) * radius, 0], radius, true)]).toEqual([true, false, true, false]);
    // (Kept so each beat: CameraTrial.tsx.)
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain('if (far) craft = craftFrom(heavens, bodies, far);');
    expect(trial).toContain('far = isFar(craft.at, RADIUS, far !== null) ? farFrom(heavens, bodies, craft) : null;');
  });

  it('never goes out past the system\'s reach: as far again from the sun as its farthest body', () => {
    const sun = bodies.find((b) => b.kind === 'sun')!;
    const farthest = Math.max(...bodies.map((b) => len(minus(b.at, sun.at))));
    expect(reachOf(bodies)).toBeCloseTo(Math.max(AU, 2 * farthest), 0);
    const out = sun.at.map((c, i) => c + (i === 0 ? 10 * reachOf(bodies) : 0)) as unknown as V3;
    expect(len(minus(withinReach(bodies, out), sun.at)) / reachOf(bodies)).toBeCloseTo(1, 9);
    const inside: V3 = [0, 50 * radius, 0];
    expect(withinReach(bodies, inside)).toBe(inside);
    expect(source('CameraTrial.tsx')).toContain('const reached = withinReach(bodies, craft.at);');
  });

  it('sees the sun from where it is: as big and as bright as it is from there, its disc as bright', () => {
    const home = sunFrom(h, [0, 0, 0]);
    near(home.way, h.sun, 12);
    // (Its arc sine: the sky's own radius a small angle's.)
    expect(home.radius).toBeCloseTo(h.sunRadius, 6);
    expect(home.light).toBeCloseTo(1, 12);
    const halfway = sunFrom(h, h.sun.map((c) => c * h.sunFar * 0.5) as unknown as V3);
    near(halfway.way, h.sun, 12);
    expect(halfway.light).toBeCloseTo(4, 9);
    expect(halfway.radius / h.sunRadius).toBeCloseTo(2, 3);
    // (A pair's other sun as bright from where it is.)
    const pair = worldOf([...Array(400).keys()].find((s) => worldOf(s).at(T).suns.length > 0)!);
    const hp = pair.at(T);
    expect(sunsFrom(hp, [0, 0, 0]).map((s) => s.share)).toEqual(hp.suns.map((s) => expect.closeTo(s.share, 12)));
    // (Its disc's light, and its glare, as much as it is from there: glSky360.ts.)
    const sky = source('glSky360.ts');
    expect(sky).toContain('gl.uniform4f(u.u_sun!, ...((globe?.star ?? [1, 1, 1]) as [number, number, number]), sky.sunLight ?? 1);');
    expect(sky).toContain('c * through[i]! * k * sunLight');
    expect(source('world.ts')).toContain("return { sun: inSky(sun.way), glare: inSky(sun.way), sunRadius: sun.radius, sunLight: sun.light, suns, planets: planetsFrom(h, eye) };");
    // (The jumper's eye high up too: docs/jumper-plan/12 phase 1.)
    expect(source('CameraTrial.tsx')).toContain('if ((free && flyer && flyer.y > ORBIT_FROM) || (shipHigh && shipHigh.y > ORBIT_FROM)) {');
  });

  it('sees the other planets from where it is, the planet\'s own light on them as it is from anywhere', () => {
    const { env: e8, at: at8, radius: r8 } = worldOf(8);
    const h8 = at8(T);
    const all = neighboursOf(starSystem(e8, 8), e8, 8);
    const reflected: V3 = [0.3, 0.3, 0.3];
    const from = neighbourLightsOf(h8, all, reflected, r8);
    const p = h8.planets[0]!;
    // (Between it and its sun, six of its radii off: full, and big.)
    const pAt = p.way.map((c) => c * p.far);
    const eye = pAt.map((c, i) => c + p.sun[i]! * 6 * p.radius) as unknown as V3;
    const there = neighbourLightsOf(h8, all, reflected, r8, eye);
    const x = there.find((q) => q.p.index === p.index)!;
    expect(x.alpha).toBeLessThan(1e-6);
    expect(x.far / p.radius).toBeCloseTo(6, 6);
    expect(Math.asin(x.wide)).toBeCloseTo(Math.asin(1 / 6), 9);
    near(x.light, neighbourLight(x.n, x.alpha, p.light, x.wide), 15);
    near(x.shine, from.find((q) => q.p.index === p.index)!.shine, 15);
  });

  it('sees the planet itself far out as its system\'s other planets are drawn, and nothing of its land', () => {
    // (What it reflects as theirs: airless as the Moon's ground, with air as a Lambert ball's.)
    const air = seededPlanet(3000);
    const body = planetBody(air, 3000);
    const reflects: V3 = [0.3, 0.32, 0.35];
    expect(homeAsDrawn(air, body, reflects, reflects)).toMatchObject({ geometric: reflects.map((c) => expect.closeTo((2 / 3) * c, 12)), law: null, lambert: false });
    expect(homeAsDrawn(air, body, reflects, reflects).air).not.toBeNull();
    const airless = { ...air, atmosphere: { ...air.atmosphere, pressure: 0 } };
    expect(homeAsDrawn(airless, body, reflects, reflects)).toMatchObject({ geometric: reflects, air: null });
    expect(airLayers).toBeTypeOf('function');
    const world = source('world.ts');
    expect(world).toContain('if (far > HOME_DISC * RADIUS) {');
    // (Its ground turned by its prime meridian: the gate's, or so far west of the place on another planet, phase 8.)
    expect(world).toContain('const ground = g ? { slot: HOME_SLOT, of: g, turn: groundTurn(basis.axis, prime, g.frame) } : null;');
    expect(world).toContain('light: neighbourLight(n, alpha, 1, wide, airPhase(n, alpha))');
    // (Room for it among the sky's planets; its larger ground read from its level as large as theirs; its ball no longer drawn out there.)
    const sky = source('glSky360.ts');
    expect(sky).toContain('export const PLANET_SLOTS = 11;');
    expect(sky).toContain('export const HOME_SLOT = PLANET_SLOTS - 1;');
    expect(sky).toContain('mips.slice(from, from + GROUND_LEVELS)');
    expect(sky).toContain('if (u_globe.x > 0.0 && u_globe.y < ${HOME_DISC - 1}.0) c = mix(c, globeOver(');
    expect(HOME_DISC).toBeGreaterThan(FAR_FROM);
    // (Its ground read from the level as large as theirs, down to the smallest a ground has (8 texels: the gate's world's 512 has 7 levels, theirs 5);
    // the light from beyond the air not taken by an air the eye is not in: from out there every way under it was counted as into the ground, black.)
    expect(sky).toContain('const GROUND_LEVELS = Math.log2(NEIGHBOUR_SIDE / SMALLEST) + 1;');
    expect(sky).toContain('vec3 through = u_globe.y < ${HOME_DISC - 1}.0 ? sunThrough(max(0.0, u_globe.y), d.y) : vec3(1.0);');
    // (The eye out there metered by the brightest disc in view as much as it is big enough to look at, and the sun's light there: no longer by the planet
    // as if it filled the view, which left a near neighbour blown white.)
    expect(sky).toContain('const out = sky.sunLight !== undefined && RADIUS + air.y > FAR_FROM * RADIUS;');
    expect(sky).toContain('ground: Math.max(0, ...(sky.planets ?? []).map(disc)), land, sun: sun * (sky.sunLight ?? 1) }');
    // (Nor its land, nor its terrain, made or drawn: glTrial.ts.)
    const trial = source('glTrial.ts');
    expect(trial).toContain('const discOnly = !!aloft && GLOBE + aloft.y > HOME_DISC * GLOBE;');
    expect(trial).toContain('if (!discOnly) {');
    expect(trial.indexOf('if (!discOnly) {')).toBeLessThan(trial.indexOf('this.all(times(lenses[0]!, turn), planes, v, cut * corner, 0, lenses[0], [0, 0.5]);'));
  });

  it('bakes a planet\'s ground only once it is drawn some pixels across: most worlds bake nothing for their neighbours', () => {
    const world = source('world.ts');
    expect(world).toContain('if (p.ground || px < GROUND_FROM) continue;');
    expect(world).toContain('else neighbourGroundOf(SYSTEM_SEED, key, true);');
    expect(world).not.toContain('askNeighbourGrounds');
    const trial = source('CameraTrial.tsx');
    expect(trial).not.toContain('askNeighbourGrounds');
    expect(trial).toContain('if (mapReady) askShownGrounds(sky.planets ?? [], focal);');
  });
});

describe('Supercruise (phase 6)', () => {
  const earth = (at: V3 = [0, 0, 0], mass = 1): Body => ({ key: 'home', kind: 'home', at, radius: 6.371e6, mass, sphere: 1e9 });

  it('allows more heading away from a body than at it, less the nearer it is, less the heavier; its most out of reach of all', () => {
    const b = earth();
    const at: V3 = [0, 100 * b.radius, 0];
    const towards = mostAt([b], at, [0, -1, 0]);
    expect(towards.by).toBe(b);
    expect(towards.most).toBeCloseTo((99 * b.radius) / 7, 3);
    expect(mostAt([b], at, [0, 1, 0]).most / towards.most).toBeCloseTo(AWAY, 9);
    expect(mostAt([b], at, [1, 0, 0]).most / towards.most).toBeCloseTo((1 + AWAY) / 2, 9);
    expect(mostAt([b], [0, 10 * b.radius, 0], [0, -1, 0]).most / towards.most).toBeCloseTo(9 / 99, 9);
    expect(towards.most / mostAt([earth([0, 0, 0], 318)], at, [0, -1, 0]).most).toBeCloseTo(318 ** MASS_HOLD, 6);
    // (Far from all: Elite Dangerous's own most, 2,001 c.)
    expect(mostAt([b], [0, 1e20, 0], [0, 1, 0])).toEqual({ most: CRUISE_TOP, by: null });
    expect(CRUISE_TOP).toBe(2001 * LIGHT);
  });

  it('grows on its own as one goes, faster the faster one goes; falls to the most when over it', () => {
    expect(cruised(CRUISE_LEAST, 1e12, 1)).toBeCloseTo(2 * CRUISE_LEAST, 6);
    let v = 1e7;
    for (let t = 0; t < GROW * Math.LN2; t += 0.001) v = cruised(v, 1e12, 0.001);
    expect(v / 1e7).toBeCloseTo(2, 2);
    expect(cruised(5e8, 3e8, 0.5)).toBe(5e8 >= 3e8 ? 3e8 + 2e8 * Math.exp(-0.5 / FALL) : 0);
    expect(cruised(2e8, 3e8, 100)).toBe(3e8);
  });

  it('goes in only clear of every body\'s edge, and drops out at the one it comes to', () => {
    const b = earth();
    expect(withinEdge([b], [0, 2.9 * b.radius, 0])).toBe(b);
    expect(withinEdge([b], [0, 3.1 * b.radius, 0])).toBeNull();
    expect(edgeOf({ ...b, kind: 'sun' }) / b.radius).toBe(2);
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain('if (ask.cruise || (key.pressed && key.pad)) {');
    expect(trial).toContain('cruise = { speed: Math.max(CRUISE_LEAST, flies), throttle: CRUISE_THROTTLE };');
    expect(trial).toContain('cruise.speed = cruised(cruise.speed, cruise.throttle * cruiseNow.most, dt);');
    expect(trial).toContain('const k = (1.0001 * edgeOf(edge)) / Math.hypot(...off);');
    expect(source('hand.ts')).toContain("const CRUISE = 'KeyJ';");
  });

  it('takes one to a tight system\'s nearest neighbour in half a minute to a minute and a half, to a wide one\'s planets in a few minutes, at full throttle', () => {
    /** From the planet's edge, at full throttle, aimed at it all the way: how long to its edge (s), and what one came to first. */
    const trip = (seed: number, nearest: boolean) => {
      const { radius, at } = worldOf(seed);
      const h = at(T);
      const bodies = bodiesOf(h, radius);
      const p = [...h.planets].sort((a, b) => (nearest ? a.far - b.far : b.far - a.far))[0]!;
      const to = bodies.find((b) => b.key === `planet${p.index}`)!;
      let place = to.at.map((c) => (c / len(to.at)) * radius * 3.2) as unknown as V3;
      let [v, t] = [CRUISE_LEAST, 0];
      const dt = 0.05;
      while (t < 3600) {
        const off = minus(to.at, place);
        const ahead = off.map((c) => c / len(off)) as unknown as V3;
        v = cruised(v, mostAt(bodies, place, ahead).most, dt);
        place = place.map((c, i) => c + ahead[i]! * v * dt) as unknown as V3;
        t += dt;
        const e = withinEdge(bodies, place);
        if (e && e.key !== 'home') return { t, came: e.key === to.key, au: len(to.at) / AU };
      }
      return { t, came: false, au: len(to.at) / AU };
    };
    // (Red dwarfs' tight systems: seed 741's neighbour 0.004 AU off, 410's 0.007, 67's 0.03.)
    for (const seed of [741, 410, 67]) {
      const { t, came } = trip(seed, true);
      expect(came).toBe(true);
      expect(t).toBeGreaterThan(15);
      expect(t).toBeLessThan(90);
    }
    // (Sun-like stars': 3000's nearest 1.2 AU off, 18's 1.5; 3000's farthest 61 AU, 18's 10.6.)
    for (const [seed, nearest] of [[3000, true], [18, true], [3000, false], [18, false]] as const) {
      const { t, came } = trip(seed, nearest);
      expect(came).toBe(true);
      expect(t).toBeGreaterThan(60);
      expect(t).toBeLessThan(300);
    }
  });
});

describe('a neighbour near (phase 7)', () => {
  it('has its own moons where the system map has them, within its pull, each a body Supercruise drops out at', () => {
    const { radius, at } = worldOf(10);
    const h = at(T);
    const p = h.planets.find((q) => q.index === 6)!;
    expect(p.moons.length).toBe(2);
    const pAt = p.way.map((c) => c * p.far);
    for (const m of p.moons) {
      expect(len(minus(m.at, pAt))).toBeLessThan(p.sphere);
      expect(m.albedo).toBeGreaterThan(0.05);
      expect(m.law.length).toBe(2);
    }
    expect(Math.max(...p.moons.map((m) => m.radius))).toBeCloseTo(1_850_000, -4);
    const moons = bodiesOf(h, radius).filter((b) => b.of === 6);
    expect(moons.map((b) => [b.kind, b.index, b.sphere])).toEqual([['moon', 0, 0], ['moon', 1, 0]]);
    const big = moons.find((b) => b.radius > 1e6)!;
    expect(withinEdge(moons, big.at.map((c, i) => c + (i === 0 ? 2.5 * big.radius : 0)) as unknown as V3)).toBe(big);
    expect(source('CameraTrial.tsx')).toContain('b.of !== undefined ? (b.of < 0 ? `moon ${b.index! + 1} of the giant` : `moon ${b.index! + 1} of its planet ${b.of + 1}`)');
  });

  it("draws its finer ground once it shows some 250 pixels across, lets it go under 150; its moons round it; the nearer over the farther", () => {
    const world = source('world.ts');
    expect(world).toContain('export const FINE_FROM = 250;');
    expect(world).toContain('export const FINE_TO = 150;');
    expect(world).toContain('if (key !== null && p.index >= 0 && px >= FINE_FROM) fineGroundOf(SYSTEM_SEED, key);');
    expect(world).toContain('else if (key !== null && p.index >= 0 && px < FINE_TO) letGoFine(SYSTEM_SEED, key);');
    expect(world).toContain('const near = f ? { slot: 0, of: f, turn: groundTurn(p.axis, p.meridian, f.frame) } : null;');
    // (The moons of the planet whose pull holds the eye, as many as the sky draws, the biggest-looking first, its planet's light on their dark sides.)
    // (Or of the one it nears, as that planet's own page draws them: phase 8.)
    expect(world).toContain('const held = h.planets.filter((p) => off(p) < p.sphere).sort((a, b) => a.sphere - b.sphere)[0] ?? nearest;');
    expect(world).toContain('moons.sort((a, b) => b.wide - a.wide).splice(NEAR_MOONS);');
    expect(world).toContain('shine: of.reflects.map((c) => c * k) as unknown as V3,');
    expect(world).toContain('return list.sort((a, b) => b.far - a.far).map(({ far: _, ...p }) => p);');
    // (On the card: its finer ground on a unit of its own, read as fine as a pixel covers of it; grounds' places apart from the bodies drawn.)
    const sky = source('glSky360.ts');
    expect(sky).toContain('export const GROUND_SLOTS = PLANET_SLOTS + NEAR_MOONS;');
    expect(sky).toContain('export const PLANETS = GROUND_SLOTS;');
    expect(sky).toContain('const PLANET_NEAR_UNIT = 25;');
    expect(sky).toContain('vec4 f_ = textureLod(u_planetNear, at_, fine_);');
    expect(sky).toContain('...p.shine, p.near ? 1 : 0,');
    expect(sky).toContain('gl.texStorage3D(gl.TEXTURE_2D_ARRAY, NEAR_LEVELS, gl.SRGB8_ALPHA8, GROUND_SIDE, GROUND_SIDE, 6);');
    expect(sky).toContain('gl.texStorage3D(gl.TEXTURE_2D_ARRAY, GROUND_LEVELS, gl.SRGB8_ALPHA8, NEIGHBOUR_SIDE, NEIGHBOUR_SIDE, 6 * GROUND_SLOTS);');
  });
});

describe('a neighbour close (phase 7, finished)', () => {
  it('lights its relief by its heights, as steep as they are, from its finer ground read at its own scale', () => {
    const worker = source('maps/groundWorker.ts');
    expect(worker).toContain('if (relief) for (let k = 0; k < map.cells.length; k += CHANNELS) top = Math.max(top, map.cells[k]!);');
    expect(worker).toContain('if (heights) for (let t = 0; t < side * side; t++) texels[t * 4 + 3] = Math.round((255 * Math.min(top, Math.max(0, heights[t]!))) / top);');
    const sky = source('glSky360.ts');
    expect(sky).toContain('float fine_ = log2(max(1.0, px * ${GROUND_SIDE}.0 / (2.0 * r_ * sqrt(max(1.0 - q_ * q_, 0.01)))));');
    expect(sky).toContain('vec3 nr_ = normalize(m_ - u_nearClose.x * ((h1_ - f_.a) * e1_ + (h2_ - f_.a) * e2_) / step_);');
    expect(sky).toContain('if (level_ > 0.0) lit_ = clamp(max(0.0, dot(nr_, sm_)) / max(level_, 0.02), 0.0, 3.0);');
    expect(sky).toContain('face_ = whole_ * planetFace(a0_, a1_, a2_, a3_.w, g_ * lit_, mu_, dot(n_, s_), c_) * (1.0 - shade_);');
    expect(source('world.ts')).toContain('const fine = it.near?.of.top ?? 0;');
  });

  it('takes its moons\' shadows and their light, and its air\'s glow; puts its moons in its own shadow', () => {
    const sky = source('glSky360.ts');
    // (A disc hiding another as heavens.ts covered has it, for each moon before its sun from a place on it.)
    for (const line of ['if (apart >= a + b) return 0.0;', 'if (apart <= abs(b - a)) return b >= a ? 1.0 : (b * b) / (a * a);', 'float x = (apart * apart + a * a - b * b) / (2.0 * apart);'])
      expect(sky).toContain(line);
    expect(sky).toContain('shade_ = max(shade_, discCover(u_nearClose.y, asin(min(0.9999, u_nearMoons[k].w / far_)), atan(length(v_ - s_ * t), t)));');
    expect(sky).toContain('face_ += u_sun.rgb * u_nearMoonLight[k] * planetFace(a0_, a1_, a2_, a3_.w, g_, mu_, dot(n_, w_), dot(w_, way));');
    expect(sky).toContain('face_ += u_nearGlow * u_nearGlowAt.y * 1.7724539 / max(mu_, 0.05);');
    expect(sky).toContain('if (i == u_near && a0_.w > 0.0 && q_ > 1.0 - 2.0 * px / r_) limb_ += nearGlowPast(max(1.0, off_ / sin(r_)));');
    const world = source('world.ts');
    expect(world).toContain('const lit = 1 - covered(Math.asin(Math.min(0.9999, sunR / sunFarM)), Math.asin(Math.min(0.9999, of.radius / planetFar)), apart);');
    // (In its shadow, as the home planet's own moons are (glSky360.ts u_umbra * 1e-3): its world's sunsets' copper, if its world has air.)
    expect(world).toContain('const light = shadowed(neighbourLight(n, alpha, of.light, wide));');
    expect(world).toContain("const umbra = host.own && host.own.env.atmosphere.pressure > 0.003 ? UMBRA : ([0, 0, 0] as V3);");
    expect(world).toContain('const shadowed = (light: V3) => light.map((c, i) => c * (lit + (1 - lit) * of.umbra[i]! * UMBRA_SHARE)) as unknown as V3;');
    expect(world).toContain('const UMBRA_SHARE = 1e-3;');
    expect(source('glSky360.ts')).toContain('u_umbra * (1.0 - u_moonLit[i]) * smoothstep(-0.2, 0.3, facing + 0.3) * 1e-3');
    expect(world).toContain('const k = 8e-10 / (at[1] * Math.sqrt(Math.PI));');
    expect(source('CameraTrial.tsx')).toContain("const phase = (number('phase', 37) * Math.PI) / 180;");
  });
});

describe('the other worlds only by ship (docs/real-sky-plan/10 phase 9; the owner: "Start phase 9")', () => {
  it('in play the free camera kept within its own world\'s sphere, its way out kept', () => {
    const sphere = 1.5e9;
    expect(withinSphere([1e8, 2e8, 0], sphere)).toEqual([1e8, 2e8, 0]);
    const kept = withinSphere([3e9, 0, 4e9], sphere);
    expect(Math.hypot(...kept)).toBeCloseTo(sphere, 0);
    expect(kept[0] / kept[2]).toBeCloseTo(0.75, 12);
  });

  it('so in the page: no other world\'s page made for it; past its sphere and handed over as a tool\'s word only (&roam, &planet=)', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain("const ROAM = asked.has('roam') || asked.has('planet');");
    expect(trial).toContain('const kept = ROAM ? reached : withinSphere(reached, heavens.home.sphere);');
    expect(trial).toContain('nearing(craft.at, craft.ahead, heavens, bodies, { beat, weather }, ROAM, (to) => {');
    // (The ship still goes over: its nearing is not the free camera's.)
    expect(trial).toMatch(/nearing\(own\.p, waysIn\(own\.q\)\.nose, heavens, bodies, \{ beat, weather \}, true,/);
  });
});

describe('the planet seen from far, from the jumper too (the owner, 2026-12-15: "Also the planet isn\'t visible from far")', () => {
  it('its land never as deep as the sky: from the jumper\'s cockpit, its far half from 2,940 m, a planet 150,000 km off was the sky\'s depth, drawn over', () => {
    const trial = source('CameraTrial.tsx');
    const gl = source('glTrial.ts');
    const sky = source('glSky360.ts');
    const SKY = Number(sky.match(/export const SKY_DEPTH = ([\d.]+);/)![1]);
    // (A perspective lens's depth in the window, its range [r0, r1]: as GL has it.)
    const depth = (near: number, far: number, z: number, r1: number) => 0.5 + (r1 - 0.5) * (((far + near) / (far - near) - (2 * far * near) / ((far - near) * z)) * 0.5 + 0.5);
    // (Its far end far past the land: as far as the sky, its depth from 2,940 m alone, the switch at 147,000 km.)
    const [near, far] = [3000 * 0.98, 1e13];
    expect(depth(near, far, 1.5e8, 1)).toBeGreaterThanOrEqual(SKY - 1e-7);
    expect(depth(near, far, 1.3e8, 1)).toBeLessThan(SKY);
    for (const z of [1e5, 1.5e8, 3e8]) expect(depth(near, far, z, SKY - 1e-5)).toBeLessThan(SKY);
    expect(gl).toContain('const LAND_DEEPEST = SKY_DEPTH - 1e-5;');
    expect(gl).toContain('this.all(times(lenses[1]!, turn), planes, v, Infinity, cut * 0.98, lenses[1], [0.5, this.deepest]);');
    expect(gl).toContain('gl.depthRange(k / 2, k === halves.length - 1 ? this.deepest : (k + 1) / 2);');
    // (Nearer still with another world's land drawn behind it, in a slice of its own before the sky's.)
    expect(Number(gl.match(/const OTHERS_DEPTH = \[([\d.]+), ([\d.]+)\]/)![2])).toBeLessThan(SKY - 1e-5);
    expect(sky).toContain('gl_Position = vec4(a_at, ${SKY_DEPTH}, 1.0);');
    expect(trial).toContain('near: 0.08 }');
  });
});

describe('the sun out in space where the eye looks (the owner, 2026-12-15: "Rework the sun\'s look in space")', () => {
  it('its glare\'s veil over where the eye looks, Stiles and Holladay\'s: 10 E over the square of the degrees off it, no closer than one, none past some 60', async () => {
    const { sunVeil } = await import('../src/tuner/camera/glSky360.ts');
    const deg = Math.PI / 180;
    expect(sunVeil(2, 0)).toBeCloseTo(20, 9);
    expect(sunVeil(2, 0.5 * deg)).toBeCloseTo(20, 9);
    expect(sunVeil(2, 10 * deg)).toBeCloseTo(0.2, 9);
    expect(sunVeil(2, 30 * deg)).toBeCloseTo(20 / 900, 9);
    expect(sunVeil(2, 75 * deg)).toBe(0);
  });

  it('so in the sky: out in space the eye no more open than the veil where it looks lets it, the sun as much as is seen; from the ground as before', () => {
    const sky = source('glSky360.ts');
    expect(sky).toContain('if (meter.scale > 0 && sky.sunLight !== undefined && this.lookWay) {');
    expect(sky).toContain('const veil = sunVeil(sun * sky.sunLight * this.sunSeen, Math.acos(');
    expect(sky).toContain('if (veil > 0) want = Math.min(want, eyeFor({ sky: veil, below: veil, ground: 0, land: veil, sun: 0 }, air.high, SUN_CD / g.exposure));');
    expect(sky).toContain('this.lookWay = [way[6]! / ahead, way[7]! / ahead, way[8]! / ahead];');
    // (Looking away, as before: the sun as some of it always in view, till the owner chooses what holds the eye by a sunlit jumper, 2026-12-15.)
    expect(sky).toContain('land, sun: sun * (sky.sunLight ?? 1) }, air.high, SUN_CD / g.exposure);');
    // (Set only high up: from the ground none of it.)
    expect(source('CameraTrial.tsx')).toContain('if ((free && flyer && flyer.y > ORBIT_FROM) || (shipHigh && shipHigh.y > ORBIT_FROM)) {');
  });

  it("a sun's glare there only from within some 60 degrees of where the eye looks, every sun's; from the ground all of it", () => {
    const sky = source('glSky360.ts');
    expect(sky).toContain('if (!this.inSpace || !this.lookWay) return 1;');
    expect(sky).toContain('return smooth(70, 50, (Math.acos(Math.max(-1, Math.min(1, c))) * 180) / Math.PI);');
    expect(sky).toContain('* veiled(sun[1]) * this.sunSeen * this.glareInView(sun));');
    expect(sky).toContain('* k * veiled(s.at[1]) * this.glareInView(s.at)), 0]));');
    expect(sky).toContain('this.inSpace = out;');
  });

  it('the stars high up always seen, a fifth as bright as a dark eye sees them at least; the eye itself as it was; near the sun they go with it', async () => {
    const { STARS_IN_SPACE, STARS_RISE, eyeFor } = await import('../src/tuner/camera/glSky360.ts');
    expect(STARS_IN_SPACE).toBe(0.2);
    // (Coming as it climbs, not all in one frame at 100 km: the owner, 2026-12-15.)
    expect(STARS_RISE[0]).toBeLessThan(100_000);
    expect(STARS_RISE[1] - STARS_RISE[0]).toBeGreaterThan(50_000);
    // (The eye in space as it is, the sun as some of it in view, against a dark eye's: some thousands of times apart, the stars lifted by that much.)
    const dark = eyeFor({ sky: 0, below: 0, ground: 0, land: 0, sun: 0 }, 1e9, 127_000);
    const lit = eyeFor({ sky: 0, below: 0, ground: 0, land: 0, sun: 1 }, 1e9, 127_000);
    expect(dark / lit).toBeGreaterThan(1e4);
    const sky = source('glSky360.ts');
    expect(sky).toContain('this.starsLift = meter.scale > 0 ? Math.max(1, (STARS_IN_SPACE * eyeFor(DARK, air.high, SUN_CD / g.exposure)) / want) ** smooth(STARS_RISE[0], STARS_RISE[1], air.high) : 1;');
    expect(sky).toContain('gl.uniform1f(u.u_stars!, (1 - look.overcast.opacity) * this.starsLift);');
    expect(sky).toContain('beyond = u_stars * (starsAt(s, px) + milkyAt(s) + galaxiesAt(s));');
    // (Before the sun's veil, after the cabin's walls: the eye closing for the sun dims them; the cockpit does not.)
    const [walls, lift, veil] = ['* this.room.share);', 'this.starsLift = meter.scale', 'const veil = sunVeil('].map((t) => sky.indexOf(t)) as [number, number, number];
    expect(walls).toBeGreaterThan(0);
    expect(walls).toBeLessThan(lift);
    expect(lift).toBeLessThan(veil);
  });
});
