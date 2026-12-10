// Every body of a star system, where it really is at a moment (the star system map: the owner's request, 2026-12-06:
// "live visualisation of bodies positions, ability to click on a planet (including moons)"): its stars, its planets,
// their moons. The same clocks as the gate's sky, so the map always agrees with it: the planets, a close pair's two suns
// and a far companion by the sky's own motion (sky.ts `systemMotion`), the gate's world's moons by theirs
// (environment.ts `skyTraits`), the gas giant it goes round by where it hangs or crosses its sky (giant.ts `giantPlace`),
// the gate's own place on its turning world by its hour, its axis by its seasons (calendar.ts). What the sky doesn't
// show (the neighbours' moons, their spins) goes at the gate's days' pace: a day of theirs lasts as long as the gate's.
// Earth's Solar System is the real one, run at the game's pace (solarBodies.ts). Places in AU from the system's middle: x
// and y in the plane the planets go round in, counter-clockwise seen from its north, z north. Pure: the same for every
// player.
import { yearOf, yearPhase } from './calendar.js';
import { seededRandom, skyClock, surfaceTemperature, westIsRight, type Body, type Environment } from './environment.js';
import { giantAngularRadius, giantAtmosphere, giantColor, giantEclipse, giantNow, giantPlace, giantPhase, type GasGiant } from './giant.js';
import { gateSurvival, starDangers } from './limits.js';
import { AU_KM, EARTH_KM, EARTH_SUNS, gateMoons, HILL_SHARE, hillRadius, neighbourMoons, neighbourWorld, roundDays, siblingMoons, type Moon, type Moons, type MoonSurface, type World } from './moons.js';
import { SOLAR_SYSTEM } from './solar.js';
import { nextFullMoon, solarBodies, solarSky } from './solarBodies.js';
import { SUN_RADIUS_AU, systemAngles, systemMotion, systemSky, type BodyAir } from './sky.js';
import type { Star } from './stars.js';
import type { StarSystem, SystemPlanet } from './system.js';
import { add3, cross3, dot3, length3, orbitAt, scale3, sub3, unit3, type Vec3 } from './vec3.js';

export type BodyOrbit = {
  /** Half its length (a circle's radius), AU; how oval (0 a circle). */
  distance: number;
  e: number;
  /** One round: as physics has it, days; as the game shows it, real hours (Infinity: it holds still). */
  days: number;
  hours: number;
  /** Towards its nearest point, and a quarter of a round on (unit vectors): its plane, and which way it goes round. */
  p: Vec3;
  q: Vec3;
  /** How far round from its nearest point it is at `now` (server time, ms), radians. */
  at(now: number): number;
};

export type SystemBody = {
  id: string;
  role: 'star' | 'planet' | 'moon';
  /** What it goes round: a moon its planet, the gate's world its giant; null: the system's middle. */
  parent: string | null;
  /** The world the gate stands on. */
  gate: boolean;
  /** A real body's name (the Solar System's). */
  name?: string;
  /** Its number: a planet's from its star out, a moon's from its planet out, from 1. */
  order: number;
  star?: Star;
  /** A planet or a moon: what it is. */
  world?: World;
  planet?: SystemPlanet;
  surface?: MoonSurface;
  /** The gas giant the gate's world goes round, as its sky has it. */
  giant?: GasGiant;
  /** How many more moons it has, too small to show. */
  small: number;
  /** One of the gate's world's moons: which of its sky's (skyClock's `moons`). */
  skyMoon?: number;
  /** Null: the system's middle (a lone star). */
  orbit: BodyOrbit | null;
  /** Its north pole's direction, and where its prime meridian faces at `now` (the gate's world's is the gate's own): unit vectors. */
  axis: Vec3;
  facing(now: number): Vec3;
};

export type SystemBodies = {
  system: StarSystem;
  env: Environment;
  seed: number;
  /** Each after what it goes round; the stars first, then each planet and its moons, from the stars out. */
  bodies: SystemBody[];
  byId: Map<string, SystemBody>;
  /** The gate's world. */
  gate: SystemBody;
  /** Every body's place at `now`, AU from the system's middle. */
  places(now: number): Map<string, Vec3>;
};

const RAD = Math.PI / 180;
const TURN = 2 * Math.PI;
const wrap = (a: number) => a - TURN * Math.floor(a / TURN);

/** The axis of a world whose pole leans `tilt` degrees towards `angle` (radians) in the planets' plane. */
export const axisOf = (tilt: number, angle: number): Vec3 => [Math.sin(tilt * RAD) * Math.cos(angle), Math.sin(tilt * RAD) * Math.sin(angle), Math.cos(tilt * RAD)];

/** A fixed pair of directions in the plane square to `axis`: where it crosses the planets' plane, and a quarter turn on. */
export function equator(axis: Vec3): { p: Vec3; q: Vec3 } {
  const flat = Math.hypot(axis[0], axis[1]);
  const p: Vec3 = flat < 1e-6 ? [1, 0, 0] : [-axis[1] / flat, axis[0] / flat, 0];
  return { p, q: cross3(axis, p) };
}

const FLAT = { p: [1, 0, 0] as Vec3, q: [0, 1, 0] as Vec3 };
const NORTH: Vec3 = [0, 0, 1];

/** A world's spin about `axis`, once each `ms`. */
function spin(axis: Vec3, ms: number, start: number): (now: number) => Vec3 {
  const { p, q } = equator(axis);
  return (now) => {
    const a = TURN * (now / ms + start - Math.floor(now / ms + start));
    return add3(scale3(p, Math.cos(a)), scale3(q, Math.sin(a)));
  };
}

/** One face always towards what it goes round. */
const locked = (orbit: BodyOrbit) => (now: number) => scale3(unit3(orbitAt(orbit, orbit.at(now))), -1);

/**
 * Every body of a planet's system. `giant`: the gas giant its sky shows when it isn't the system's own (the scene
 * viewer's, placed by hand).
 */
export function systemBodies(system: StarSystem, env: Environment, seed: number, giant: GasGiant | null = system.giant): SystemBodies {
  if (system.id === SOLAR_SYSTEM.id) return assemble(system, env, seed, solarBodies());
  const motion = systemMotion(system, env, seed);
  const at = (now: number) => systemAngles(motion, now);
  const dayMs = motion.dayMs;
  const bodies: SystemBody[] = [];
  const near = motion.pair ? system.stars.slice(0, 2) : [system.star];
  const host = near.reduce((sum, s) => sum + s.mass, 0);

  // The stars: alone in the middle; a close pair round its balance point, each as far from it as the other weighs.
  if (motion.pair) {
    const { second, period } = motion.pair;
    const pair = [system.star, second];
    const days = 365.25 * Math.sqrt(system.separation ** 3 / Math.max(1e-3, host));
    pair.forEach((star, i) => {
      // As the gate's sky has it: the second west of the first at 0, behind it a quarter on, seen from the gate's world.
      const angle = (now: number) => {
        const a = at(now);
        return wrap(a.pair! + a.gate + Math.PI / 2 + (i === 0 ? Math.PI : 0));
      };
      const orbit: BodyOrbit = { distance: (system.separation * pair[1 - i]!.mass) / Math.max(1e-9, host), e: 0, days, hours: (period * dayMs) / 3_600_000, ...FLAT, at: angle };
      bodies.push({ id: star.id, role: 'star', parent: null, gate: false, order: i + 1, star, small: 0, orbit, axis: NORTH, facing: () => [1, 0, 0] });
    });
  } else {
    bodies.push({ id: system.star.id, role: 'star', parent: null, gate: false, order: 1, star: system.star, small: 0, orbit: null, axis: holeAxis(seed), facing: () => [1, 0, 0] });
  }
  // A far companion: fixed among the stars, where the gate's sky has it.
  if (motion.far) {
    const { star, distance, ra, dec } = motion.far;
    const a = wrap(motion.gate + Math.PI + ra);
    const p: Vec3 = [Math.cos(dec * RAD) * Math.cos(a), Math.cos(dec * RAD) * Math.sin(a), Math.sin(dec * RAD)];
    const orbit: BodyOrbit = { distance, e: 0, days: 365.25 * Math.sqrt(distance ** 3 / Math.max(1e-3, host + star.mass)), hours: Infinity, p, q: [-Math.sin(a), Math.cos(a), 0], at: () => 0 };
    bodies.push({ id: star.id, role: 'star', parent: null, gate: false, order: bodies.length + 1, star, small: 0, orbit, axis: holeAxis(seed + 1), facing: () => [1, 0, 0] });
  }

  // The gate's world's axis: fixed among the stars, so that its sun's height through the year is the calendar's.
  const year = yearOf(env, seed);
  const lean = wrap(motion.gate - TURN * year.offset - Math.PI / 2);
  const gateAxis = axisOf(year.tilt, lean);
  const ofEquator = equator(gateAxis);
  // Round its axis: towards its sun, and a quarter turn on (east, as its stars rise).
  const sunward = (now: number): [Vec3, Vec3] => {
    const a = at(now).gate;
    const s: Vec3 = [-Math.cos(a), -Math.sin(a), 0];
    const flat = sub3(s, scale3(gateAxis, dot3(s, gateAxis)));
    const e1 = length3(flat) < 1e-6 ? ofEquator.p : unit3(flat);
    return [e1, cross3(gateAxis, e1)];
  };
  const sunHour = (now: number) => (skyClock(env, seed, now).phase - 0.5) * TURN;
  /** The gate's meridian: as far past its sun as its hour says. */
  const meridian = (now: number): Vec3 => {
    const [e1, e2] = sunward(now);
    const h = sunHour(now);
    return add3(scale3(e1, Math.cos(h)), scale3(e2, Math.sin(h)));
  };

  system.planets.forEach((planet, i) => {
    const hours = motion.year / motion.planets[i]!.rounds;
    const days = planet.gate ? system.orbit.periodDays : 365.25 * Math.sqrt(planet.distance ** 3 / Math.max(1e-3, host));
    const orbit: BodyOrbit = { distance: planet.gate ? system.orbit.distance : planet.distance, e: 0, days, hours, ...FLAT, at: (now) => wrap(at(now).planets[i]!) };
    if (!planet.gate) {
      const world = neighbourWorld(planet, seed, i, system.star, host);
      const random = seededRandom(seed, 890 + i);
      const axis = axisOf(world.tilt, random() * TURN);
      const turn = random();
      const body: SystemBody = {
        id: planet.id,
        role: 'planet',
        parent: null,
        gate: false,
        order: i + 1,
        world,
        planet,
        small: 0,
        orbit,
        axis,
        facing: world.day === null ? locked(orbit) : spin(axis, (world.day / 24) * dayMs, turn),
      };
      bodies.push(body, ...moonsRound(body, neighbourMoons(planet, world, seed, i, system.star, host), () => dayMs));
      return;
    }
    const own = gateWorld(system, env);
    if (!giant) {
      const hold = HILL_SHARE * hillRadius(orbit.distance * AU_KM, own.mass * EARTH_SUNS, host);
      const body: SystemBody = { id: planet.id, role: 'planet', parent: null, gate: true, order: i + 1, world: own, planet, small: 0, orbit, axis: gateAxis, facing: meridian };
      bodies.push(body, ...skyMoons(body, hold));
      return;
    }
    // The gate's world a gas giant's moon: the giant on the planet's orbit, the world round it where the giant's place in
    // its sky puts it: as far past its giant as its sun is (so full, new and eclipsed when the sky says so).
    const air = giantAtmosphere(giant, seed, { temperature: system.star.temperature, starlight: system.orbit.starlight });
    const radiusKm = Math.round(air.radius * 71_492);
    const mass = air.mass * 317.8;
    const kind: BodyAir = giant.kind === 'ice' || giant.kind === 'neptunian' ? 'ice giant' : 'giant';
    const c = giantColor(giant);
    const giantWorld: World = {
      radiusKm,
      mass: Number(mass.toPrecision(3)),
      gravity: Number((air.gravity / 9.81).toPrecision(3)),
      density: Number(((5.51 * mass) / (radiusKm / EARTH_KM) ** 3).toPrecision(3)),
      insolation: system.orbit.starlight,
      temperature: Math.round(air.temperature - 273.15),
      air: kind,
      atmosphere: null,
      day: 10 + (seed % 7),
      tilt: Math.round(year.tilt),
      rings: giant.rings,
      color: { r: Math.round(c.r), g: Math.round(c.g), b: Math.round(c.b) },
      people: null,
    };
    const giantBody: SystemBody = { id: planet.id, role: 'planet', parent: null, gate: false, order: i + 1, world: giantWorld, planet, giant, small: 0, orbit, axis: gateAxis, facing: spin(gateAxis, ((10 + (seed % 7)) / 24) * dayMs, 0) };
    // As far from it as it looks big from there (never inside it).
    const gateKm = radiusKm / Math.min(0.94, Math.sin(Math.min(1.5, giantAngularRadius(giant))));
    const free = giant.motion.kind === 'free' ? giant.motion.orbit : 1;
    const gateHours = env.day.locked !== undefined && giant.motion.kind === 'locked' ? Infinity : (free * dayMs) / 3_600_000;
    const gateDays = roundDays(gateKm, mass);
    const round: BodyOrbit = {
      distance: gateKm / AU_KM,
      e: 0,
      days: Number(gateDays.toPrecision(3)),
      hours: gateHours,
      ...ofEquator,
      at: (now) => {
        const [e1, e2] = sunward(now);
        const e = sunHour(now) - giantPlace(giantNow(giant, env, now), env, now).hour;
        const m = add3(scale3(e1, -Math.cos(e)), scale3(e2, -Math.sin(e)));
        return wrap(Math.atan2(dot3(m, ofEquator.q), dot3(m, ofEquator.p)));
      },
    };
    const reach = HILL_SHARE * hillRadius(orbit.distance * AU_KM, mass * EARTH_SUNS, host);
    const siblings = siblingMoons(planet, { radiusKm, mass, density: giantWorld.density }, gateKm, reach, seed, system.star);
    const pace = Number.isFinite(gateHours) ? (gateHours * 3_600_000) / gateDays : dayMs;
    const gateBody: SystemBody = { id: `${planet.id}-gate`, role: 'moon', parent: planet.id, gate: true, order: 0, world: own, small: 0, orbit: round, axis: gateAxis, facing: meridian };
    const family = [gateBody, ...moonsRound(giantBody, siblings, () => pace)].sort((a, b) => a.orbit!.distance - b.orbit!.distance);
    giantBody.small = siblings.small;
    family.forEach((m, k) => (m.order = k + 1));
    bodies.push(giantBody);
    for (const m of family) bodies.push(m, ...(m.gate ? skyMoons(m, HILL_SHARE * hillRadius(gateKm, own.mass, mass)) : []));
  });
  return assemble(system, env, seed, bodies);

  /** The gate's world's own moons, where its sky has them: as far east of its sun as their phase says. */
  function skyMoons(world: SystemBody, hold: number): SystemBody[] {
    return gateMoons(env, seed, world.world!, hold, world.id, system.orbit.starlight).map((m, k) => {
      const orbit: BodyOrbit = {
        distance: m.distanceKm / AU_KM,
        e: 0,
        days: m.days,
        hours: (m.sky.period * dayMs) / 3_600_000,
        ...FLAT,
        at: (now) => wrap(at(now).gate + Math.PI + TURN * ((now / dayMs + env.day.offset) / m.sky.period + m.sky.offset)),
      };
      return { id: m.id, role: 'moon', parent: world.id, gate: false, order: k + 1, world: m, surface: m.surface, small: 0, skyMoon: m.sky.index, orbit, axis: NORTH, facing: locked(orbit) };
    });
  }
}

/** Which way a lone star's axis leans (a black hole's disc, a pulsar's beams), by seed: a little. */
const holeAxis = (seed: number): Vec3 => {
  const random = seededRandom(seed, 889);
  return axisOf(6 + 8 * random(), random() * TURN);
};

/** A planet's moons on their orbits, in its equator's plane (a captured one's leaning, the other way round); `day`: real ms a day of theirs lasts. */
function moonsRound(planet: SystemBody, moons: Moons, day: () => number): SystemBody[] {
  planet.small = moons.small;
  return moons.shown.map((m, k) => moonBody(planet, m, k + 1, day()));
}

/** A moon on its orbit round its planet. */
export function moonBody(planet: SystemBody, m: Moon, order: number, dayMs: number): SystemBody {
  const own = equator(planet.axis);
  // Its plane leans from the planet's equator about the line where that crosses the planets' plane.
  const i = m.inclination * RAD;
  const q = add3(scale3(own.q, Math.cos(i)), scale3(planet.axis, Math.sin(i)));
  const orbit: BodyOrbit = {
    distance: m.distanceKm / AU_KM,
    e: 0,
    days: m.days,
    hours: (m.days * dayMs) / 3_600_000,
    p: own.p,
    q: m.retrograde ? scale3(q, -1) : q,
    at: (now) => TURN * (now / (m.days * dayMs) + m.start - Math.floor(now / (m.days * dayMs) + m.start)),
  };
  return { id: m.id, role: 'moon', parent: planet.id, gate: false, ...(m.name ? { name: m.name } : {}), order, world: m, surface: m.surface, small: 0, orbit, axis: planet.axis, facing: locked(orbit) };
}

/** The gate's world in figures, as its environment and its body have it (system.ts). */
function gateWorld(system: StarSystem, env: Environment): World {
  const b = system.planet;
  const p = env.atmosphere.pressure;
  const air: BodyAir = p < 0.003 ? 'none' : env.atmosphere.haze > 0.45 ? 'hazy' : p < 0.1 ? 'thin' : p > 8 ? 'thick' : 'earthlike';
  return {
    radiusKm: b.radiusKm,
    mass: b.mass,
    gravity: b.gravity,
    density: b.density,
    insolation: system.orbit.starlight,
    temperature: Math.round(surfaceTemperature(env)),
    air,
    atmosphere: p < 0.003 ? null : env.atmosphere,
    day: null,
    tilt: 0,
    rings: null,
    color: { r: 120, g: 150, b: 110 },
    people: gateSurvival(env, system),
  };
}

function assemble(system: StarSystem, env: Environment, seed: number, made: SystemBody[]): SystemBodies {
  // Their stars' radiation on the gate's world's neighbours and their moons too (the gate's has it: gateSurvival), with their air
  // to stop it, no magnetic field that is known.
  const bodies = made.map((b): SystemBody => {
    if (b.gate || !b.world?.people) return b;
    const deadly = starDangers(system, { field: 0, air: (b.world.atmosphere?.pressure ?? 0) / b.world.gravity, hidden: null }).flatMap((d) => (d.shield ? [] : [d.danger]));
    return deadly.length ? { ...b, world: { ...b.world, people: [...deadly, ...b.world.people] } } : b;
  });
  return {
    system,
    env,
    seed,
    bodies,
    byId: new Map(bodies.map((b) => [b.id, b])),
    gate: bodies.find((b) => b.gate)!,
    places(now) {
      const out = new Map<string, Vec3>();
      for (const b of bodies) {
        const rel: Vec3 = b.orbit ? orbitAt(b.orbit, b.orbit.at(now)) : [0, 0, 0];
        out.set(b.id, b.parent ? add3(out.get(b.parent)!, rel) : rel);
      }
      return out;
    },
  };
}

// ------------------------------------------------------------------------------------------ in the gate's sky

/** Where a body is in the gate's sky now. */
export type SkyPlace = {
  /** Degrees over the horizon (negative: below), and round it from the north through the east. */
  altitude: number;
  azimuth: number;
  /** How far from the sun, degrees (0 for the sun itself). */
  fromSun: number;
  /** Its apparent magnitude (−26.7 the Sun from Earth, 6 the faintest star seen); null: it is far brighter than any star, or unknown. */
  magnitude: number | null;
  /** The share of its disc that is lit, or null (a star). */
  lit: number | null;
  /** How big it looks: degrees across. */
  across: number;
};

/** A sky body's compass direction, degrees from the north through the east. */
function azimuthOf(b: Pick<Body, 'across' | 'ahead'>, latitude: number): number {
  const west = b.across * westIsRight(latitude);
  const north = latitude >= 0 ? -b.ahead : b.ahead;
  return (Math.atan2(-west, north) / RAD + 360) % 360;
}
const between = (a: Body, b: Body) => {
  const v = (x: Body): Vec3 => [x.across, Math.sin(x.altitude * RAD), x.ahead];
  return Math.acos(Math.max(-1, Math.min(1, dot3(v(a), v(b))))) / RAD;
};
const SUN_ACROSS = (2 * SUN_RADIUS_AU) / RAD;

/**
 * Where a body is in the gate's sky at `now`, from the sky's own figures (the sun and the moons: skyClock; the rest of
 * the system: systemSky; the gas giant: giantNow); null: the gate's world itself, and the neighbours' moons, which
 * show only as their planet does.
 */
export function skyOf(map: SystemBodies, id: string, now: number): SkyPlace | null {
  const { system, env, seed } = map;
  const body = map.byId.get(id);
  if (!body || body.gate) return null;
  if (system.id === SOLAR_SYSTEM.id) return body.role === 'moon' && body.parent !== map.gate.id ? null : solarSky(body, now);
  const latitude = env.day.latitude;
  const clock = skyClock(env, seed, now);
  const place = (b: Body, rest: Pick<SkyPlace, 'magnitude' | 'lit' | 'across'>): SkyPlace => ({ altitude: b.altitude, azimuth: azimuthOf(b, latitude), fromSun: between(b, clock.sun), ...rest });
  if (body.skyMoon !== undefined) {
    const m = clock.moons[body.skyMoon];
    if (!m) return null;
    const albedo = body.surface === 'ice' ? 0.5 : 0.12;
    const flux = albedo * system.orbit.starlight * (m.size * SUN_RADIUS_AU) ** 2 * Math.max(1e-4, m.illumination ** 1.6);
    return place(m, { magnitude: -26.74 - 2.5 * Math.log10(flux), lit: m.illumination, across: m.size * SUN_ACROSS });
  }
  if (body.giant) {
    const g = giantNow(body.giant, env, now);
    const up = Math.sin(g.altitude * RAD);
    // (A free giant's own direction: it may be behind the view.)
    const free = g as GasGiant & Partial<Body>;
    const ahead = free.ahead ?? Math.sqrt(Math.max(0, 1 - g.across ** 2 - up ** 2));
    return place({ altitude: g.altitude, across: g.across, ahead }, { magnitude: null, lit: giantPhase(g, env, seed, now).lit, across: (2 * giantAngularRadius(g)) / RAD });
  }
  if (body.role === 'moon') return null;
  const sky = systemSky(system, env, seed, now);
  if (body.id === system.star.id) return { ...place(clock.sun, { magnitude: null, lit: null, across: sky.sunSize * SUN_ACROSS }), fromSun: 0 };
  const o = sky.others.find((x) => x.id === id);
  return o ? place(o, { magnitude: o.magnitude, lit: o.lit ?? null, across: o.size * SUN_ACROSS }) : null;
}

// ------------------------------------------------------------------------------------------ what comes next

/** When a planet next passes nearest the gate's world, and how near (AU); null: it never comes nearer than it is now within the search. */
export function nextNearest(map: SystemBodies, id: string, now: number): { at: number; distance: number } | null {
  const body = map.byId.get(id);
  const home = map.gate.parent ? map.byId.get(map.gate.parent)! : map.gate;
  if (!body?.orbit || !home.orbit || body.role !== 'planet' || body.id === home.id) return null;
  const a = body.orbit.hours;
  const b = home.orbit.hours;
  const synodic = 1 / Math.max(1e-12, Math.abs(1 / a - 1 / b));
  if (!Number.isFinite(synodic)) return null;
  const apart = (t: number) => length3(sub3(orbitAt(body.orbit!, body.orbit!.at(t)), orbitAt(home.orbit!, home.orbit!.at(t))));
  const step = (synodic * 3_600_000) / 90;
  for (let k = 1; k <= 110; k++) {
    const t = now + k * step;
    const d = apart(t);
    if (d > apart(t - step) || d > apart(t + step)) continue;
    // Between the two samples either side of it: narrowed down.
    let lo = t - step;
    let hi = t + step;
    for (let i = 0; i < 40; i++) {
      const u = lo + (hi - lo) / 3;
      const v = hi - (hi - lo) / 3;
      if (apart(u) < apart(v)) hi = v;
      else lo = u;
    }
    const best = (lo + hi) / 2;
    // (The outer planets come near every year; a passing dip of an oval orbit counts as well.)
    return { at: best, distance: apart(best) };
  }
  return null;
}

/**
 * Whether a moon is in its planet's shadow: its sun hidden from it. The gate's world in its giant's: as its sky has it; its
 * own moons never: its sky shows them lit (they are drawn flat in the planets' plane, as if they were every month).
 */
export function inShadow(map: SystemBodies, id: string, now: number): boolean {
  const body = map.byId.get(id);
  if (!body?.parent || !body.world || body.parent === map.gate.id) return false;
  if (body.gate) return giantEclipse(map.env, map.seed, now) > 0.5;
  const places = map.places(now);
  const here = places.get(id)!;
  const sun = unit3(sub3(places.get(map.system.star.id)!, here));
  const planet = sub3(places.get(body.parent)!, here);
  const along = dot3(planet, sun);
  return along > 0 && Math.sqrt(Math.max(0, dot3(planet, planet) - along * along)) * AU_KM < map.byId.get(body.parent)!.world!.radiusKm;
}

/** When a body next rises over the gate's horizon or sets, within a day and a half there; null: it does neither (a giant that hangs still, a locked world's sun). */
export function nextHorizon(map: SystemBodies, id: string, now: number): { at: number; rises: boolean } | null {
  const dayMs = map.env.day.minutes * 60_000;
  const up = (t: number) => (skyOf(map, id, t)?.altitude ?? NaN) >= 0;
  if (skyOf(map, id, now) === null) return null;
  const was = up(now);
  const step = dayMs / 40;
  for (let k = 1; k <= 60; k++) {
    if (up(now + k * step) === was) continue;
    let lo = now + (k - 1) * step;
    let hi = lo + step;
    for (let i = 0; i < 12; i++) {
      const mid = (lo + hi) / 2;
      if (up(mid) === was) lo = mid;
      else hi = mid;
    }
    return { at: hi, rises: !was };
  }
  return null;
}

/** When the gate's world's gas giant next hides at least half its sun (an eclipse: giant.ts `giantEclipse`), within `days` of its days; null: not soon, or no giant. */
export function nextEclipse(map: SystemBodies, now: number, days = 6): { at: number; until: number } | null {
  const { env, seed } = map;
  if (!map.gate.parent || env.day.locked !== undefined) return null;
  const dayMs = env.day.minutes * 60_000;
  const step = dayMs / 240;
  const dark = (t: number) => giantEclipse(env, seed, t) >= 0.5;
  // (One going on now counts: it is said to have begun.)
  for (let k = 0; k <= days * 240; k++) {
    const t = now + k * step;
    if (!dark(t)) continue;
    let end = t;
    while (dark(end) && end < t + dayMs) end += step;
    // (Its edges found between the steps: a grazing one may last less than a step.)
    const edge = (inside: number, outside: number) => {
      for (let i = 0; i < 16; i++) {
        const mid = (inside + outside) / 2;
        if (dark(mid)) inside = mid;
        else outside = mid;
      }
      return inside;
    };
    return { at: k === 0 ? now : edge(t, t - step), until: dark(end) ? end : edge(end - step, end) };
  }
  return null;
}

/** When one of the gate's world's moons is next full (half a round from new). */
export function nextFull(map: SystemBodies, id: string, now: number): number | null {
  const body = map.byId.get(id);
  if (map.system.id === SOLAR_SYSTEM.id) return id === 'moon' ? nextFullMoon(now) : null;
  if (body?.skyMoon === undefined || !body.orbit) return null;
  const { env, seed } = map;
  const lit = skyClock(env, seed, now).moons[body.skyMoon];
  if (!lit) return null;
  // Its phase now, 0 new to 1 new again, from how much is lit and whether it grows.
  const half = Math.acos(Math.max(-1, Math.min(1, 1 - 2 * lit.illumination))) / TURN;
  const phase = lit.waxing ? half : 1 - half;
  const left = phase <= 0.5 ? 0.5 - phase : 1.5 - phase;
  return now + left * body.orbit.hours * 3_600_000;
}
