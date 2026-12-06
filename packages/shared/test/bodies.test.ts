// Every body of a star system (bodies.ts, moons.ts, solarBodies.ts): where the map has it is where the gate's sky has it,
// the moons are ones that could be there, the Solar System is the real one.
import { describe, expect, it } from 'vitest';
import {
  AU_KM,
  EARTH_ENVIRONMENT,
  EARTH_GATE_LONGITUDE,
  EARTH_PACE,
  EARTH_SUNS,
  HILL_SHARE,
  MOONS_SHOWN,
  SOLAR_SYSTEM,
  cross3,
  dot3,
  giantEclipse,
  giantNow,
  giantPlace,
  hillRadius,
  inShadow,
  length3,
  nextEclipse,
  nextFull,
  nextHorizon,
  nextNearest,
  rocheKm,
  seededPlanet,
  skyClock,
  skyOf,
  solarTime,
  starSystem,
  sub3,
  sunDeclination,
  systemBodies,
  systemSky,
  unit3,
  yearOf,
  type SystemBodies,
  type Vec3,
} from '../src/index.js';
import { moonAt } from '../src/ephemeris.js';

const RAD = Math.PI / 180;
const NOW = 1_796_500_000_000;
const SEEDS = Array.from({ length: 500 }, (_, i) => i * 7919 + 13);
const mapOf = (seed: number) => {
  const env = seededPlanet(seed);
  return systemBodies(starSystem(env, seed), env, seed);
};
const MAPS = SEEDS.map(mapOf);
const wrap = (a: number) => a - 2 * Math.PI * Math.round(a / (2 * Math.PI));
const longitude = (v: Vec3) => Math.atan2(v[1], v[0]);
const angle = (a: Vec3, b: Vec3) => Math.acos(Math.max(-1, Math.min(1, dot3(unit3(a), unit3(b))))) / RAD;
/** How far west of the gate's meridian a direction is, as its turning world has it, radians. */
const hourOf = (map: SystemBodies, to: Vec3, now: number) => {
  const { axis } = map.gate;
  const face = map.gate.facing(now);
  return -Math.atan2(dot3(to, cross3(axis, face)), dot3(to, face));
};

describe("the map against the gate's sky", () => {
  const moments = [NOW, NOW + 7_654_321, NOW + 40 * 86_400_000];

  it('has the sun over the gate when the sky has: its hour exactly, its height through the year', () => {
    for (const map of MAPS) {
      for (const t of moments) {
        const places = map.places(t);
        const sun = sub3([0, 0, 0], places.get(map.gate.parent ?? map.gate.id)!);
        const hour = (skyClock(map.env, map.seed, t).phase - 0.5) * 2 * Math.PI;
        expect(Math.abs(wrap(hourOf(map, sun, t) - hour))).toBeLessThan(1e-6);
        // (The calendar's sun climbs by a plain sine: it is a degree off at most up to Earth's tilt and a little more.)
        if (yearOf(map.env, map.seed).tilt < 35) expect(Math.abs(Math.asin(dot3(unit3(sun), map.gate.axis)) / RAD - sunDeclination(map.env, map.seed, t))).toBeLessThan(1.2);
      }
    }
  });

  it("has every planet, a close pair's second sun and a far companion as far round from the sun as the sky", () => {
    const seen = { planet: 0, sun: 0, companion: 0 };
    for (const map of MAPS) {
      const south = map.env.day.latitude < 0 ? -1 : 1;
      const phi = map.env.day.latitude * RAD;
      for (const t of moments) {
        const places = map.places(t);
        const from = places.get(map.gate.parent ?? map.gate.id)!;
        const hour = (skyClock(map.env, map.seed, t).phase - 0.5) * 2 * Math.PI;
        for (const o of systemSky(map.system, map.env, map.seed, t).others) {
          // Its hour angle from where it stands in the sky, then how far east of the sun that is.
          const its = Math.atan2(o.across * south, Math.cos(phi) * Math.sin(o.altitude * RAD) + Math.sin(phi) * o.ahead * south);
          const base = o.role === 'sun' ? sub3(places.get(map.system.star.id)!, from) : sub3([0, 0, 0], from);
          const east = wrap(longitude(sub3(places.get(o.id)!, from)) - longitude(base));
          // (The sky has a pair's swing as seen from far off, and a far companion fixed among the stars: on the map, each is
          // where it would really look, as near as they are far.)
          const wide = o.role === 'sun' ? map.system.separation / map.system.orbit.distance : o.role === 'companion' ? map.system.orbit.distance / map.byId.get(o.id)!.orbit!.distance : 0;
          expect(wide).toBeLessThan(0.5);
          expect(Math.abs(wrap(east - (hour - its))) / RAD, `${map.seed} ${o.id}`).toBeLessThan(1e-4 + (o.role === 'sun' ? 1.1 * wide * wide : 2 * wide) / RAD);
          seen[o.role as keyof typeof seen]++;
        }
      }
    }
    expect(seen.planet).toBeGreaterThan(4000);
    expect(seen.sun).toBeGreaterThan(200);
    expect(seen.companion).toBeGreaterThan(100);
  });

  it("has the gate's world's moons where their phases say: as lit, growing or shrinking", () => {
    let n = 0;
    for (const map of MAPS) {
      for (const t of moments) {
        const places = map.places(t);
        const here = places.get(map.gate.id)!;
        const sun = sub3([0, 0, 0], places.get(map.gate.parent ?? map.gate.id)!);
        const moons = skyClock(map.env, map.seed, t).moons;
        expect(map.bodies.filter((b) => b.skyMoon !== undefined).length).toBe(moons.length);
        for (const b of map.bodies) {
          if (b.skyMoon === undefined) continue;
          const east = wrap(longitude(sub3(places.get(b.id)!, here)) - longitude(sun));
          const m = moons[b.skyMoon]!;
          expect((1 - Math.cos(east)) / 2).toBeCloseTo(m.illumination, 5);
          if (Math.abs(Math.sin(east)) > 1e-3) expect(m.waxing).toBe(east > 0);
          n++;
        }
      }
    }
    expect(n).toBeGreaterThan(500);
  });

  it('has the gas giant over the gate where it hangs or crosses its sky', () => {
    const moons = MAPS.filter((m) => m.gate.parent);
    expect(moons.length).toBeGreaterThan(40);
    for (const map of moons) {
      for (const t of moments) {
        const places = map.places(t);
        const to = sub3(places.get(map.gate.parent!)!, places.get(map.gate.id)!);
        expect(Math.abs(wrap(hourOf(map, to, t) - giantPlace(giantNow(map.system.giant!, map.env, t), map.env, t).hour))).toBeLessThan(1e-6);
      }
    }
  });

  it('moves them all: live, and the same for everyone at the same moment', () => {
    for (const map of MAPS.slice(0, 40)) {
      const again = mapOf(map.seed);
      const later = map.places(NOW + 3_600_000);
      for (const [id, at] of map.places(NOW)) {
        expect(again.places(NOW).get(id)).toEqual(at);
        const body = map.byId.get(id)!;
        if (body.orbit && Number.isFinite(body.orbit.hours)) expect(length3(sub3(later.get(id)!, at)), id).toBeGreaterThan(0);
      }
    }
  });
});

describe('the moons', () => {
  it('each of a neighbour’s goes round within its planet’s hold and past where its tides would tear it apart, clear of its neighbours', () => {
    let n = 0;
    for (const map of MAPS) {
      const suns = map.system.layout === 'close pair' || map.system.layout === 'triple' ? map.system.stars[0]!.mass + map.system.stars[1]!.mass : map.system.star.mass;
      for (const planet of map.bodies.filter((b) => b.role === 'planet' && !b.gate && !b.giant)) {
        const moons = map.bodies.filter((b) => b.parent === planet.id);
        expect(moons.length).toBeLessThanOrEqual(MOONS_SHOWN);
        const density = (5.51 * planet.world!.mass) / (planet.world!.radiusKm / 6371) ** 3;
        const hold = hillRadius(planet.orbit!.distance, planet.world!.mass, suns) * AU_KM;
        let last = 0;
        for (const m of moons) {
          const km = m.orbit!.distance * AU_KM;
          expect(km, m.id).toBeLessThanOrEqual(hold * 1.02 * Math.max(HILL_SHARE, 0.5));
          expect(km, m.id).toBeGreaterThan(rocheKm(planet.world!.radiusKm, density, 3.4));
          expect(km - m.world!.radiusKm, m.id).toBeGreaterThan(last);
          expect(m.world!.radiusKm, m.id).toBeLessThan(planet.world!.radiusKm * 0.6);
          last = km + m.world!.radiusKm;
          n++;
        }
      }
    }
    expect(n).toBeGreaterThan(1500);
  });

  it('keep one face to their planet', () => {
    const map = MAPS.find((m) => m.bodies.some((b) => b.role === 'moon' && !b.gate && b.skyMoon === undefined))!;
    const moon = map.bodies.find((b) => b.role === 'moon' && !b.gate && b.skyMoon === undefined)!;
    for (const t of [NOW, NOW + 1_234_567]) {
      const places = map.places(t);
      expect(angle(moon.facing(t), sub3(places.get(moon.parent!)!, places.get(moon.id)!))).toBeLessThan(0.01);
    }
  });

  it("are the gate's world's own in its sky, and its giant's others small ones", () => {
    for (const map of MAPS.filter((m) => m.gate.parent)) {
      for (const b of map.bodies.filter((m) => m.parent === map.gate.parent && !m.gate)) expect(b.world!.radiusKm).toBeLessThan(80);
    }
  });

  it('leave every figure a number', () => {
    for (const map of MAPS) {
      for (const b of map.bodies) {
        for (const v of [b.world?.mass, b.world?.gravity, b.world?.temperature, b.world?.radiusKm, b.orbit?.days, b.orbit?.distance]) if (v !== undefined) expect(Number.isFinite(v), b.id).toBe(true);
      }
    }
  });
});

describe('the Solar System', () => {
  const sol = systemBodies(SOLAR_SYSTEM, EARTH_ENVIRONMENT, 1);
  /** When the game's Solar System, sixty times as fast as life, is at a real date. */
  const when = (date: number) => (date - solarTime(0)) / EARTH_PACE;

  it('has its planets where they are on a date (JPL Horizons, 6 December 2026)', () => {
    const at = sol.places(when(Date.UTC(2026, 11, 6) - 69_184));
    const jpl: Record<string, [Vec3, number]> = {
      mercury: [[-0.3860119042, -0.1678109391, 0.02168929057], 0.02],
      venus: [[-0.1159987041, 0.709596779, 0.01644495917], 0.02],
      saturn: [[9.162629622, 2.125979837, -0.4017537368], 0.1],
      pluto: [[20.14082325, -29.29963078, -2.689980977], 0.03],
    };
    for (const [id, [where, degrees]] of Object.entries(jpl)) {
      expect(angle(at.get(id)!, where), id).toBeLessThan(degrees);
      expect(length3(at.get(id)!) / length3(where), id).toBeCloseTo(1, 2);
    }
  });

  it('has the Moon at its phases: new on 12 August 2026 (an eclipse), full on 28 August', () => {
    const fromSun = (t: number) => {
      const at = sol.places(t);
      const earth = at.get('earth')!;
      return angle(sub3(at.get('moon')!, earth), sub3([0, 0, 0], earth));
    };
    expect(fromSun(when(Date.UTC(2026, 7, 12, 17, 46)))).toBeLessThan(1);
    expect(fromSun(when(Date.UTC(2026, 7, 28, 4, 13)))).toBeGreaterThan(179);
    // As its card says it, from any moment of the month before: within half an hour of there.
    for (let day = 0; day < 29; day += 2) expect(Math.abs(solarTime(nextFull(sol, 'moon', when(Date.UTC(2026, 6, 30 + day)))!) - Date.UTC(2026, 7, 28, 4, 18)) / 60_000, String(day)).toBeLessThan(30);
    expect(nextFull(sol, 'titan', NOW)).toBeNull();
    for (let day = 0; day < 60; day++) {
      const { km } = moonAt(Date.UTC(2026, 7, day));
      expect(km).toBeGreaterThan(356_000);
      expect(km).toBeLessThan(407_000);
    }
  });

  it("has Jupiter's moons where they were at the year 2000 (Meeus, Astronomical Algorithms)", () => {
    const at = sol.places(when(Date.UTC(2000, 0, 1, 12) - 64_184));
    for (const [id, degrees] of Object.entries({ io: 18.2, europa: 212.8, ganymede: 220.1, callisto: 79.2 })) {
      expect(Math.abs(wrap(longitude(sub3(at.get(id)!, at.get('jupiter')!)) - degrees * RAD)) / RAD, id).toBeLessThan(1.5);
    }
  });

  it('turns Earth under the Sun as the day does: Greenwich faces it at noon', () => {
    for (const month of [0, 3, 6, 9]) {
      const t = Date.UTC(2026, month, 15, 12);
      const sun = sub3([0, 0, 0], sol.places(when(t)).get('earth')!);
      // (The equation of time: up to 4 degrees.)
      const greenwich = (at: number) => wrap(hourOf(sol, sun, when(at)) - EARTH_GATE_LONGITUDE * RAD) / RAD;
      expect(Math.abs(greenwich(t))).toBeLessThan(4.5);
      expect(Math.abs(greenwich(t + 6 * 3_600_000) - 90)).toBeLessThan(5);
    }
  });

  it('says what comes next: Mars nearest in February 2027, Saturn in October', () => {
    const now = when(Date.UTC(2026, 11, 6));
    const mars = nextNearest(sol, 'mars', now)!;
    expect(Math.abs(solarTime(mars.at) - Date.UTC(2027, 1, 20)) / 86_400_000).toBeLessThan(4);
    expect(mars.distance).toBeCloseTo(0.68, 2);
    expect(Math.abs(solarTime(nextNearest(sol, 'saturn', now)!.at) - Date.UTC(2027, 9, 18)) / 86_400_000).toBeLessThan(6);
    expect(nextNearest(sol, 'earth', now)).toBeNull();
  });

  it('has the sky over Cheyenne Mountain: the sun low at dawn, up at noon', () => {
    // Mountain standard time is 7 hours behind.
    expect(skyOf(sol, 'sun', when(Date.UTC(2026, 11, 6, 14, 5)))!.altitude).toBeLessThan(2);
    const noon = skyOf(sol, 'sun', when(Date.UTC(2026, 11, 6, 18, 50)))!;
    expect(noon.altitude).toBeCloseTo(28.8, 0);
    expect(noon.azimuth).toBeCloseTo(180, -1);
    expect(skyOf(sol, 'moon', when(Date.UTC(2026, 11, 6, 12)))!.fromSun).toBeCloseTo(29, -1);
    expect(skyOf(sol, 'io', NOW)).toBeNull();
  });
});

describe('what comes next', () => {
  it('a body rises or sets when it crosses the horizon', () => {
    let n = 0;
    for (const map of MAPS.slice(0, 60)) {
      for (const b of map.bodies) {
        const next = nextHorizon(map, b.id, NOW);
        if (!next) continue;
        const before = skyOf(map, b.id, next.at - 4000)!.altitude;
        const after = skyOf(map, b.id, next.at + 4000)!.altitude;
        expect(next.rises ? before < after : before > after, `${map.seed} ${b.id}`).toBe(true);
        expect(Math.abs(skyOf(map, b.id, next.at)!.altitude)).toBeLessThan(1);
        n++;
      }
    }
    expect(n).toBeGreaterThan(200);
  });

  it("a giant's eclipse begins when the sky's does; none without a giant", () => {
    const dark = MAPS.filter((m) => m.gate.parent).map((m) => ({ m, next: nextEclipse(m, NOW) })).filter((x) => x.next);
    expect(dark.length).toBeGreaterThan(3);
    for (const { m, next } of dark) {
      expect(giantEclipse(m.env, m.seed, next!.at)).toBeGreaterThanOrEqual(0.5);
      expect(next!.until).toBeGreaterThan(next!.at);
      expect(inShadow(m, m.gate.id, (next!.at + next!.until) / 2)).toBe(true);
    }
    expect(nextEclipse(MAPS.find((m) => !m.gate.parent)!, NOW)).toBeNull();
  });

  it('a moon is full when it says', () => {
    const map = MAPS.find((m) => m.bodies.some((b) => b.skyMoon !== undefined))!;
    const moon = map.bodies.find((b) => b.skyMoon !== undefined)!;
    expect(skyClock(map.env, map.seed, nextFull(map, moon.id, NOW)!).moons[moon.skyMoon!]!.illumination).toBeGreaterThan(0.999);
    expect(nextFull(map, map.system.star.id, NOW)).toBeNull();
  });

  it('a moon straight behind its planet is in its shadow, one before it is not', () => {
    const sol = systemBodies(SOLAR_SYSTEM, EARTH_ENVIRONMENT, 1);
    // Io goes behind Jupiter every round, 42.5 hours (as many minutes in the game): in shadow for about two of them.
    const hours = Array.from({ length: 170 }, (_, i) => inShadow(sol, 'io', NOW + (i * 900_000) / EARTH_PACE)).filter(Boolean).length / 4;
    expect(hours).toBeGreaterThan(1.5);
    expect(hours).toBeLessThan(3);
    expect(inShadow(sol, 'jupiter', NOW)).toBe(false);
    // The gate's world's own moons stay lit, as its sky has them, even full.
    expect(inShadow(sol, 'moon', nextFull(sol, 'moon', NOW)!)).toBe(false);
    for (const map of MAPS) for (const b of map.bodies) if (b.skyMoon !== undefined) expect(inShadow(map, b.id, nextFull(map, b.id, NOW)!), b.id).toBe(false);
  });
});

it('is the star the map holds in its middle that lights its worlds', () => {
  expect(EARTH_SUNS).toBeCloseTo(3.003e-6, 8);
  for (const map of MAPS.slice(0, 50)) expect(map.byId.get(map.system.star.id)!.role).toBe('star');
});
