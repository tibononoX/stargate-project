// The sky's bodies where they really are (the owner's request, 2026-12-10: "make the planet orbit its real sun, don't fake it in the sky, same for
// moons"; docs/REAL_SKY_PLAN.md): the planet goes round its star on its orbit (shared bodies.ts, the star system map's, on the game's year) and
// turns on its leaning axis, its hour at the gate the game's (skyClock's); its moons go round it on orbits of their own, as far off and as big as
// the map has them, new and full when the game's sky has them so, but each in a plane of its own: their Laplace plane, between its equator and its
// orbit (near ones by its equator, far ones by its orbit), and a few degrees off it; the stars stay where they are among them all. The sun's path
// through the day and the year, the moons' through the month, their phases and eclipses: what that makes them, nothing set in the sky. In the
// gate's land's frame (x right, y up, z back), from the planet's middle, m. The 2D game keeps its own sky (skyClock). Pure.
import type { AirLayers } from './air.ts';
import { AU_KM, EARTH_SUNS, GIANT_COLORS, RING_COLORS, SUN_RADIUS_AU, giantAtmosphere, giantColor, type GiantAtmosphere, cross3, dot3, seededRandom, skyClock, skyTraits, starSystem, sub3, systemBodies, systemSky, unit3, westIsRight, type Environment, type GasGiant, type MoonSurface, type Star, type SystemBodies, type SystemBody, type Vec3 } from '@stargate/shared';

export type V3 = readonly [number, number, number];
const TURN = 2 * Math.PI;
const RAD = Math.PI / 180;
const clamp = (v: number, lo = -1, hi = 1) => Math.min(hi, Math.max(lo, v));
const plus = (a: Vec3, b: Vec3, k = 1): Vec3 => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
const times = (a: Vec3, k: number): Vec3 => [a[0] * k, a[1] * k, a[2] * k];

/** A world's flattening by its spin, as Earth's (J2): its equator's pull on a near moon's orbit. */
const J2 = 1.08e-3;
/** How far a moon's orbit leans from its Laplace plane at most, degrees (Earth's Moon: 5). */
const FREE_TILT = 6;

/** A moon of the game's sky (skyClock's, in its order) on its own orbit: its plane's axis (the system's frame), how far off (m), how big (m). */
type MoonOrbit = { id: string; axis: Vec3; distance: number; radius: number; mass: number; period: number; offset: number; tint: number; surface: MoonSurface };
/**
 * One of the system's other planets: its body on the system map, its place in the system, its radius (m), the light it gets beside the gate's world's; its
 * mass (the Earth's 1) and how far its own pull holds (`sphere`, m: its Hill sphere's radius round its stars).
 */
type PlanetOrbit = { id: string; index: number; radius: number; light: number; mass: number; sphere: number; moons: { id: string; radius: number; mass: number; surface: MoonSurface }[] };
type System = {
  map: SystemBodies;
  /** The world the sky is seen from: the gate's, or another planet (docs/real-sky-plan/10 phase 8), or a moon (docs/real-sky-plan/11 phase 5). */
  self: SystemBody;
  /** A moon's planet, what it goes round; none for a planet. */
  round: SystemBody | null;
  moons: MoonOrbit[];
  /** Another planet's own moons, where the system map has them: the axis of each one's orbit, its radius (m), its mass, its ground. */
  placed: { id: string; axis: Vec3; radius: number; mass: number; surface: MoonSurface }[];
  sunRadius: number;
  starId: string;
  star: Star;
  others: { id: string; star: Star }[];
  giant: { body: SystemBody; radius: number; face: GiantFace; mass: number; sphere: number; moons: { id: string; radius: number; mass: number; surface: MoonSurface }[] } | null;
  planets: PlanetOrbit[];
  /** The gate's world's own mass and how far its pull holds round what it goes round (m); its id on the star system map. */
  home: { id: string; mass: number; sphere: number };
};
/**
 * How far a body's own pull holds against what it goes round (its Hill sphere's radius, Hill 1878): its distance from it times the cube root of a third of
 * its mass over that one's; the same units in, the distance's out.
 */
export const hillOf = (distance: number, mass: number, host: number) => distance * Math.cbrt(mass / (3 * Math.max(1e-30, host)));

/**
 * Each kind of giant's geometric albedo, as measured (Mallama, Krobusek and Pavlov 2017, the V band): Jupiter's 0.538, Saturn's globe 0.499, Uranus's
 * 0.488, Neptune's 0.442.
 */
export const GIANT_ALBEDO: Record<GasGiant['kind'], number> = { jovian: 0.538, saturnian: 0.499, ice: 0.488, neptunian: 0.442 };
/**
 * A giant's face as Play in 3D draws it and lights by it: its bands from its north down (where each starts, the sine of its latitude; what it reflects, by
 * colour), what it reflects on the whole (its bands as much as each covers of its disc), its storm (its latitude's sine, its longitude, its half width and
 * height, radians; what it reflects), its rings (from and to, in its radii; what they reflect; each ringlet, as shared giant.ts has it).
 */
export type GiantFace = {
  bands: { top: number; albedo: V3 }[];
  mean: V3;
  spot: { lat: number; lon: number; w: number; h: number; albedo: V3 } | null;
  rings: { inner: number; outer: number; albedo: V3; ringlets: { from: number; to: number; opacity: number; shade: number }[] } | null;
  /** Its own air over its clouds (giantAirOf), or none. */
  air: GiantAir | null;
};
/**
 * A giant's air as Play in 3D draws it (copied from the 2D game's lib/limbAir.ts giantAir, its colours made linear: CLAUDE.md, the 2D game is
 * separate): its scale height over its radius (squeezed, and some twenty times thicker than a Jupiter's real air, a hairline: a crisp rim a few
 * pixels thick, thinner for a heavy giant, two or three times thicker for a light Saturn or an ice giant); its haze's optical depth straight up,
 * its cloud tops' with it; its gas's share of the scattering (the blue) against its haze's; how much its haze scatters forward (Henyey and
 * Greenstein's g: coarse grains more); what its haze's grains give back of the light, by colour (its grains' colour, a little of its own in it);
 * what its methane swallows a scale height up (the red: an ice giant's cyan).
 */
export type GiantAir = { height: number; depth: number; rayleigh: number; g: number; haze: V3; absorb: V3 };
const JUPITER_HEIGHT = 2.3e-4;
const GIANT_HEIGHT = 0.0042;
const CLOUD_DEPTH: Record<GiantAtmosphere['clouds'], number> = { ammonia: 0.1, water: 0.15, clear: 0 };
const GAS_DEPTH = 0.12;
const METHANE: V3 = [0.26, 0.07, 0.007];
/** The gas's extinction by colour (the sky's blue) and the haze's, against its depth (lib/limbAir.ts RAY_EXTINCTION, HAZE_EXTINCTION). */
export const GAS_TAKES: V3 = [0.25, 0.5, 1];
export const HAZE_TAKES = 0.6;
export function giantAirOf(look: GasGiant, a: GiantAtmosphere): GiantAir {
  const height = Math.min(0.016, Math.max(0.0025, GIANT_HEIGHT * (a.height / JUPITER_HEIGHT) ** 0.4));
  const depth = a.haze.depth + CLOUD_DEPTH[a.clouds];
  const c = giantColor(look);
  const own = [c.r, c.g, c.b].map((v) => v + (255 - v) * 0.35);
  const haze = [a.haze.color.r, a.haze.color.g, a.haze.color.b].map((v, k) => {
    const s = (v * 0.75 + own[k]! * 0.25) / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  }) as unknown as V3;
  const m = a.methane / 0.023;
  return { height, depth, rayleigh: GAS_DEPTH / (GAS_DEPTH + depth), g: 0.8 - 0.3 * a.haze.fine, haze, absorb: METHANE.map((v) => v * m) as unknown as V3 };
}
/**
 * What its air lets through, by colour, of the sunlight down onto its clouds and back up to the eye at the middle of its full disc: what it
 * swallows straight up, less its haze's light scattered forward, which goes on (as glSky360.ts giantSunAt and giantAirAt take it).
 */
export function giantAirThrough(air: GiantAir, column = 2): V3 {
  return GAS_TAKES.map((t, k) => Math.exp(-column * (air.depth * (air.rayleigh * t + (1 - air.rayleigh) * HAZE_TAKES * (1 - air.haze[k]! * air.g)) + air.absorb[k]!))) as unknown as V3;
}
const linear = (hex: string): V3 => [1, 3, 5].map((k) => {
  const c = parseInt(hex.slice(k, k + 2), 16) / 255;
  return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
}) as unknown as V3;
const lumOf = (c: V3) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
/**
 * A giant's face from its look (shared giant.ts: the 2D game's, copied here and taken to the real giants': CLAUDE.md, the 2D game is separate): its
 * bands' and its storm's colours, their hue kept, as bright as makes it as bright full as its kind is (GIANT_ALBEDO: a Lambert ball's full light is
 * 2/3 of what it reflects), none past 0.95; its bands from the 2D's (from its top down, -1 to 1) to latitudes; its rings' colour their material's.
 */
export function giantFace(look: GasGiant, atmosphere?: GiantAtmosphere): GiantFace {
  // (Each band as much as it covers of the disc seen from its equator: the half chord's sqrt(1 - y²) summed over it.)
  const covers = (a: number, b: number) => {
    const f = (y: number) => 0.5 * (y * Math.sqrt(Math.max(0, 1 - y * y)) + Math.asin(Math.max(-1, Math.min(1, y))));
    return Math.max(0, f(Math.min(1, b)) - f(Math.max(-1, a)));
  };
  const bands = look.bands.map((b, i) => ({ from: b.from, to: look.bands[i + 1]?.from ?? 1, lin: linear(b.color) }));
  const weigh = (pick: (b: (typeof bands)[number]) => V3) => {
    const sum = [0, 0, 0];
    let all = 0;
    for (const b of bands) {
      const w = covers(b.from, b.to);
      all += w;
      pick(b).forEach((c, k) => (sum[k]! += w * c));
    }
    return sum.map((c) => c / Math.max(all, 1e-9)) as unknown as V3;
  };
  // (Its clouds under its air: as much brighter as its air, down and back up at the middle of its full disc, dims them, so the whole is as bright full
  // as its kind is measured.)
  const air = atmosphere ? giantAirOf(look, atmosphere) : null;
  const veiled = air ? lumOf(giantAirThrough(air)) : 1;
  const scale = (1.5 * GIANT_ALBEDO[look.kind]) / Math.max(1e-6, lumOf(weigh((b) => b.lin)) * veiled);
  const lit = (c: V3) => c.map((v) => Math.min(0.95, v * scale)) as unknown as V3;
  const shown = bands.map((b) => ({ ...b, albedo: lit(b.lin) }));
  const spotColor = look.spotColor ?? GIANT_COLORS[look.kind].spot;
  return {
    // (The 2D's y grows down its disc: its top -1, the giant's north.)
    bands: shown.map((b) => ({ top: -b.from, albedo: b.albedo })),
    mean: weigh((b) => lit(b.lin)),
    spot: look.spot && spotColor ? { lat: -look.spot.y, lon: look.spot.x, w: look.spot.w, h: look.spot.h, albedo: lit(linear(spotColor)) } : null,
    rings: look.rings ? { inner: look.rings.inner, outer: look.rings.outer, albedo: linear(RING_COLORS[look.rings.material].color), ringlets: look.rings.ringlets } : null,
    air,
  };
}

/**
 * The Laplace plane's axis of a moon `distance` km from a world of `radiusKm` leaning `axis` on its orbit round its host (`orbit`: that orbit's
 * axis, `far`: km, `share`: the world's mass over its host's). Tremaine, Touma and Namouni (2009): its radius r⁵ = J2 R² a³ M/M*; the plane leans
 * from the equator by φ, tan 2φ = sin 2ε / (cos 2ε + 2 (r/a)⁵), ε the axis's lean.
 */
export function laplaceAxis(axis: Vec3, orbit: Vec3, distance: number, radiusKm: number, far: number, share: number): Vec3 {
  const lean = Math.acos(clamp(dot3(axis, orbit)));
  if (lean < 1e-6) return axis;
  const r5 = J2 * radiusKm ** 2 * far ** 3 * share;
  const phi = 0.5 * Math.atan2(Math.sin(2 * lean), Math.cos(2 * lean) + (2 * r5) / distance ** 5);
  const towards = unit3(plus(orbit, axis, -Math.cos(lean)));
  return unit3(plus(times(axis, Math.cos(phi)), towards, Math.sin(phi)));
}

/** The last ones made, one for each world the sky is seen from (several are, the page's and those held beside it: docs/ONE_SYSTEM_PLAN.md phase 4), the last asked for first. */
const made: { env: Environment; seed: number; from: number | string | null; system: System }[] = [];
const MADE_MOST = 8;
/** Its system as the sky is seen from its gate's world, or from another of its planets (`from`: its place in the system's planets), or a moon (its id). */
function systemOf(env: Environment, seed: number, from: number | string | null = null): System {
  const was = made.findIndex((m) => m.env === env && m.seed === seed && m.from === from);
  if (was >= 0) return made[was]!.system;
  const stars = starSystem(env, seed);
  const map = systemBodies(stars, env, seed);
  const gate = from === null ? map.gate : typeof from === 'string' ? map.byId.get(from)! : map.bodies.find((b) => b.role === 'planet' && b.planet === stars.planets[from])!;
  const host = gate.parent ? map.byId.get(gate.parent) : null;
  // (A moon's planet: the round it goes with round the sun, the sun's distance its.)
  const round = gate.role === 'moon' && host ? host : null;
  const orbitAxis: Vec3 = gate.orbit ? unit3(cross3(gate.orbit.p, gate.orbit.q)) : [0, 0, 1];
  const far = (gate.orbit?.distance ?? 1) * AU_KM;
  const mass = gate.world!.mass;
  // (What it goes round: its giant, or its star, or its close pair: Earths.)
  const hostMass = host?.world ? host.world.mass : stars.stars.slice(0, stars.layout === 'close pair' || stars.layout === 'triple' ? 2 : 1).reduce((s, st) => s + st.mass, 0) / EARTH_SUNS;
  // (The game's sky's moons go round the gate's world, wherever the sky is seen from: phase 8, from another planet, where its own page has them.)
  const own = map.gate;
  const ownHost = own.parent ? map.byId.get(own.parent) : null;
  const ownAxis: Vec3 = own.orbit ? unit3(cross3(own.orbit.p, own.orbit.q)) : [0, 0, 1];
  const ownFar = (own.orbit?.distance ?? 1) * AU_KM;
  const ownHostMass = ownHost?.world ? ownHost.world.mass : stars.stars.slice(0, stars.layout === 'close pair' || stars.layout === 'triple' ? 2 : 1).reduce((s, st) => s + st.mass, 0) / EARTH_SUNS;
  const traits = skyTraits(seed, env.moons).moons;
  const random = seededRandom(seed, 2050);
  const moons: MoonOrbit[] = [];
  for (const b of map.bodies) {
    if (b.skyMoon === undefined || b.parent !== own.id || !b.orbit || !b.world) continue;
    const t = traits[b.skyMoon];
    if (!t) continue;
    const km = b.orbit.distance * AU_KM;
    const plane = laplaceAxis(own.axis, ownAxis, km, own.world!.radiusKm, ownFar, own.world!.mass / Math.max(1e-9, ownHostMass));
    // A few degrees off it, about a line of its own.
    const [tilt, node] = [random() * FREE_TILT * RAD, random() * TURN];
    const u = unit3(Math.abs(plane[2]) < 0.9 ? cross3(plane, [0, 0, 1]) : cross3(plane, [1, 0, 0]));
    const line = plus(times(u, Math.cos(node)), cross3(plane, u), Math.sin(node));
    const axis = unit3(plus(times(plane, Math.cos(tilt)), cross3(line, plane), Math.sin(tilt)));
    moons[b.skyMoon] = { id: b.id, axis, distance: km * 1000, radius: b.world.radiusKm * 1000, mass: b.world.mass, period: t.period, offset: t.offset, tint: t.tint, surface: b.surface ?? 'rock' };
  }
  // (Another planet's moons, where the system map has them: phase 8.)
  const placed = from === null ? [] : map.bodies.flatMap((b) => (b.role === 'moon' && b.parent === gate.id && b.world ? [{ id: b.id, axis: b.orbit ? unit3(cross3(b.orbit.p, b.orbit.q)) : orbitAxis, radius: b.world.radiusKm * 1000, mass: b.world.mass, surface: b.surface ?? 'rock' }] : []));
  // (Its sun as big as it is from there: a dead star a point. From another planet, as much bigger as it is nearer.)
  // (From a moon, its planet's: its own round is its planet.)
  const sunRadius = Math.max(2e-4, (systemSky(stars, env, seed, 0).sunSize * SUN_RADIUS_AU * (from === null ? 1 : stars.orbit.distance / Math.max(1e-6, (round ?? gate).orbit?.distance ?? stars.orbit.distance))));
  // (Its other suns: a close pair's second, a far companion; the giant it goes round, if it is a giant's moon.)
  const others = map.bodies.filter((b) => b.role === 'star' && b.id !== stars.star.id && b.star).map((b) => ({ id: b.id, star: b.star! }));
  // (What the planets go round: a close pair or a triple's inner pair together, else the star.)
  const starsMass = stars.stars.slice(0, stars.layout === 'close pair' || stars.layout === 'triple' ? 2 : 1).reduce((s, st) => s + st.mass, 0) / EARTH_SUNS;
  const giant =
    host?.giant && host.world
      ? {
          body: host,
          radius: host.world.radiusKm * 1000,
          face: giantFace(host.giant, giantAtmosphere(host.giant, seed, { temperature: stars.star.temperature, starlight: stars.orbit.starlight })),
          mass: host.world.mass,
          sphere: hillOf((host.orbit?.distance ?? 1) * AU_KM * 1000, host.world.mass, starsMass),
          // (Its other moons, the world's sisters, where the system map has them: never the world itself, nor a planet that goes round it.)
          moons: map.bodies.flatMap((m) => (m.role === 'moon' && m.parent === host.id && m !== gate && m.world ? [{ id: m.id, radius: m.world.radiusKm * 1000, mass: m.world.mass, surface: m.surface ?? 'rock' }] : [])),
        }
      : null;
  // (Its other planets, the giant it may go round aside: each where the system map has it, lit by its star as much as the system says.)
  const gateLight = round?.planet ? round.planet.insolation : typeof from === 'number' ? stars.planets[from]!.insolation : (stars.planets.find((p) => p.gate)?.insolation ?? stars.orbit.starlight);
  const planets = map.bodies.flatMap((b): PlanetOrbit[] => {
    // (From another planet, the gate's world among them: phase 8.)
    // (From a giant's moon, the giant drawn as the giant it is, not among them.)
    if (b.role !== 'planet' || !b.planet || (from === null ? b.planet.gate : b === gate) || (giant && b === giant.body) || !b.world) return [];
    const sphere = hillOf((b.orbit?.distance ?? 1) * AU_KM * 1000, b.world.mass, starsMass);
    // (Its own moons, as the system map has them: docs/real-sky-plan/10 phase 7.)
    // (The gate's world's, from another planet: the game's sky's, `moons`.)
    // (From a moon, never itself among its planet's: docs/real-sky-plan/11 phase 5.)
    const own = b === map.gate ? [] : map.bodies.flatMap((m) => (m.role === 'moon' && m.parent === b.id && m.world && m !== gate ? [{ id: m.id, radius: m.world.radiusKm * 1000, mass: m.world.mass, surface: m.surface ?? 'rock' }] : []));
    return [{ id: b.id, index: stars.planets.indexOf(b.planet), radius: b.world.radiusKm * 1000, light: b.planet.insolation / Math.max(1e-12, gateLight), mass: b.world.mass, sphere, moons: own }];
  });
  const home = { id: gate.id, mass, sphere: hillOf(far * 1000, mass, hostMass) };
  const system = { map, self: gate, round, moons: moons.filter(Boolean), placed, sunRadius, starId: stars.star.id, star: stars.star, others, giant, planets, home };
  made.unshift({ env, seed, from, system });
  made.splice(MADE_MOST);
  return system;
}

/** The sky's bodies at a moment, in the gate's land's frame (x right, y up, z back), from the planet's middle. */
export type Heavens = {
  /** From the system's frame to the land's: its axes there (x, y, z), so the stars stay where they are among the bodies. */
  axes: [V3, V3, V3];
  /** The way to the sun, a unit long; how big it looks, its radius, radians. */
  sun: V3;
  sunRadius: number;
  /** How far the sun is (m), its mass (the Earth's 1); the gate's world's own mass and how far its pull holds (m: heavens.ts hillOf). */
  sunFar: number;
  sunMass: number;
  /**
   * The star system map's id of the sun, of the planet the sky is seen from (`home`), of the giant and of each other planet (`id`): who holds the eye there
   * (space.ts Body, maps/you.ts); each moon's and other sun's (`id`) too: the jumper's nav finds its target by it (navMark.ts targetOf).
   */
  sunId: string;
  home: { id: string; mass: number; sphere: number };
  /**
   * Each moon: where it is (m), its radius (m), how far round it is from its sun, radians (0: new), its colour (0 grey to 1 ochre); its ground (the
   * star system map's), what it reflects by it (`albedo`, its colour aside: albedoOf) and how it darkens away from full (`law`: lawOf).
   */
  /** (Each with its id on the system map and its axis, its face locked to its planet: docs/real-sky-plan/11.) */
  moons: { id: string; axis: V3; at: V3; radius: number; mass: number; elongation: number; tint: number; surface: MoonSurface; albedo: number; law: PhaseLaw }[];
  /**
   * Its other suns (a close pair's second, a far companion): the way to each, how big it looks (its radius, radians), its light at the planet as a share
   * of the sun's (its luminosity over its distance squared, beside the sun's), its surface's temperature (K), whether it is farther than the sun (the
   * sun hides it where they meet; else it hides the sun), how much of it the sun or the giant hides, how much of the sun it hides.
   */
  suns: { id?: string; way: V3; radius: number; share: number; temperature: number; behind: boolean; hidden: number; hides: number; far: number; mass: number }[];
  /**
   * The giant it goes round, or none: where it is (m, from the planet's middle), its radius (m), its axis, where its prime meridian faces, its face; its other
   * moons, the world's sisters, each where it is (m, from the planet's middle), its radius, its mass, what it reflects and how it darkens from full.
   */
  giant: { id: string; at: V3; radius: number; axis: V3; meridian: V3; face: GiantFace; mass: number; sphere: number; moons: { id: string; axis: V3; at: V3; radius: number; mass: number; albedo: number; law: PhaseLaw; surface: MoonSurface }[] } | null;
  /**
   * The system's other planets (docs/real-sky-plan/08 phase 1), the giant it goes round aside: which (its place in the system's planets), the way to it (a
   * unit long: so far off it is where it is from anywhere on the planet), how far (m), its radius (m), the way to its sun from it, the light it gets
   * beside the planet's, whether it is nearer than its sun (crossing it, it hides it); its north pole's way and where its prime meridian faces (phase 2:
   * its ground on its disc, as the system map turns it). Its own moons (docs/real-sky-plan/10 phase 7): where each is (m, from the planet's middle), its
   * radius (m), its mass, what it reflects by its ground (albedoOf) and how it darkens from full (lawOf).
   */
  planets: {
    id: string;
    index: number;
    way: V3;
    far: number;
    radius: number;
    sun: V3;
    light: number;
    before: boolean;
    axis: V3;
    meridian: V3;
    mass: number;
    sphere: number;
    moons: { id: string; axis: V3; at: V3; radius: number; mass: number; albedo: number; law: PhaseLaw; surface: MoonSurface }[];
  }[];
  /** The planet's hour at the gate, 0 to 24, and its share of its day (0.5 noon): the game's. */
  hour: number;
  phase: number;
};

/**
 * `latitude`: the gate's, degrees (as its map has it: place.ts); `facing`: how far its view is turned from the 2D's, which faces the equator, to
 * its right, radians (world.ts faceTo).
 */
/**
 * The gate's world's own axes, in the gate's land's frame (x right, y up, z back), as `heavensAt` turns it: where its prime meridian faces (the
 * gate's, at its equator), its east, its north pole (the axis it turns about, as the star system map has it: shared bodies.ts). The same on its
 * map's frame (globeMap.ts `onMap`) whatever the hour: what lies the planet's ground on its ball in Play in 3D's system map (maps/ground.ts).
 */
export function gateBasis(latitude: number, facing: number): { meridian: V3; east: V3; axis: V3 } {
  const phi = latitude * RAD;
  const w = westIsRight(latitude);
  const sigma = latitude >= 0 ? -1 : 1;
  const [c, s] = [Math.cos(facing), Math.sin(facing)];
  // (As `heavensAt` builds the land's axes from the planet's: its east and north there, seen from the land.)
  const east: V3 = [-w * c, 0, w * s];
  const north: V3 = [-sigma * s, 0, -sigma * c];
  const meridian: V3 = [-north[0] * Math.sin(phi), Math.cos(phi), -north[2] * Math.sin(phi)];
  const axis: V3 = [north[0] * Math.cos(phi), Math.sin(phi), north[2] * Math.cos(phi)];
  return { meridian, east, axis };
}

/**
 * The sky seen from another planet of the system than its gate's (docs/real-sky-plan/10 phase 8): which (its place in the system's planets), and how far east
 * of its prime meridian (neighbours.ts neighbourFrame, as the system map turns it: `facing`) the place is, radians.
 */
export type From = { index: number; longitude: number; moon?: string };
/** The star system its sky is made from, as its map has it (shared bodies.ts): the gate's world's, wherever it is seen from; made once. */
export const systemMapOf = (env: Environment, seed: number): SystemBodies => systemOf(env, seed).map;

export function heavensAt(env: Environment, seed: number, now: number, latitude: number, facing: number, from: From | null = null): Heavens {
  const system = systemOf(env, seed, from?.moon ?? from?.index ?? null);
  const { map, moons, sunRadius, starId, star, others, giant } = system;
  const gate = system.self;
  const places = map.places(now);
  const days = now / (env.day.minutes * 60_000) + env.day.offset;
  // (A moon of the game's sky: as far round from the sun, seen in its own plane, as the game's sky has it, going round as the gate's world turns.)
  const skyMoonAt = (m: MoonOrbit, sun: Vec3) => {
    const turned = days / m.period + m.offset;
    const elongation = (turned - Math.floor(turned)) * TURN;
    const sunward = unit3(plus(sun, m.axis, -dot3(sun, m.axis)));
    return { elongation, way: plus(times(sunward, Math.cos(elongation)), cross3(m.axis, sunward), Math.sin(elongation)) };
  };
  // (From a moon of the gate's world, where its sky has it, on its own plane, not where the system map has it: as every page draws it, docs/real-sky-plan/11
  // phase 5.)
  const gateAt = places.get(map.gate.id)!;
  const skyMoon = system.round === map.gate ? moons.find((m) => m.id === gate.id) : undefined;
  const home = skyMoon ? plus(gateAt, skyMoonAt(skyMoon, unit3(sub3(places.get(starId)!, gateAt))).way, skyMoon.distance / (AU_KM * 1000)) : places.get(gate.id)!;
  const toSun = unit3(sub3(places.get(starId)!, home));
  // The gate's ground on its turning world: up, north and east there, in the system's frame. (On another planet, the place's meridian: so far east of its prime one.)
  // (On a moon, its axis and its face to its planet as every page draws it (docs/real-sky-plan/11 phase 1): a sky moon's its plane's, another planet's
  // moon's its planet's; its prime meridian the way to its planet, square to it.)
  const toRound = system.round && sub3(system.round === map.gate ? gateAt : places.get(system.round.id)!, home);
  const moonAxis = system.round ? (skyMoon ? skyMoon.axis : system.round.axis) : null;
  const [axis, prime] = moonAxis && toRound ? [moonAxis, unit3(plus(toRound, moonAxis, -dot3(toRound, moonAxis)))] : [gate.axis, gate.facing(now)];
  const meridian = from ? plus(times(prime, Math.cos(from.longitude)), unit3(cross3(axis, prime)), Math.sin(from.longitude)) : prime;
  const phi = latitude * RAD;
  const up = plus(times(meridian, Math.cos(phi)), axis, Math.sin(phi));
  const north = plus(times(meridian, -Math.sin(phi)), axis, Math.cos(phi));
  const east = unit3(cross3(axis, meridian));
  // The 2D's view: west on its right in the north, facing south; the other way round in the south. Then turned as the gate's view is.
  const right2 = times(east, -westIsRight(latitude));
  const ahead2 = latitude >= 0 ? times(north, -1) : north;
  const [c, s] = [Math.cos(facing), Math.sin(facing)];
  const right = plus(times(right2, c), ahead2, -s);
  const ahead = plus(times(ahead2, c), right2, s);
  const axes: [V3, V3, V3] = [right, up, times(ahead, -1)];
  const into = (v: Vec3): V3 => [dot3(v, axes[0] as Vec3), dot3(v, axes[1] as Vec3), dot3(v, axes[2] as Vec3)];
  // Its moons, each as far round from the sun (seen in its own plane) as the game's sky has it, going round as the planet turns.
  // (On another planet its hour there by where its sun is, west of its meridian: noon on it.)
  const clock = from ? hourFrom(toSun, meridian, east) : skyClock(env, seed, now);
  const heavens = from ? system.placed.map((m) => {
    const to = sub3(places.get(m.id)!, home);
    const way = unit3(to);
    // (How far round from its sun it is, in its own plane: 0 new, waxing to full at half way.)
    const e = Math.atan2(dot3(cross3(toSun, way), m.axis), dot3(toSun, way));
    return { id: m.id, axis: into(m.axis), at: into(times(to, AU_KM * 1000)), radius: m.radius, mass: m.mass, elongation: e < 0 ? e + TURN : e, tint: 0, surface: m.surface, albedo: albedoOf(m.surface), law: lawOf(m.surface) };
  }) : moons.map((m) => {
    const { elongation, way } = skyMoonAt(m, toSun);
    return { id: m.id, axis: into(m.axis), at: into(times(way, m.distance)), radius: m.radius, mass: m.mass, elongation, tint: m.tint, surface: m.surface, albedo: albedoOf(m.surface), law: lawOf(m.surface) };
  });
  // (The giant, as near as it is; its axis the gate's world's, as the map has it, and its spin.)
  const giantNow = giant && {
    at: into(times(sub3(places.get(giant.body.id)!, home), AU_KM * 1000)),
    radius: giant.radius,
    axis: into(giant.body.axis),
    meridian: into(giant.body.facing(now)),
    face: giant.face,
    mass: giant.mass,
    sphere: giant.sphere,
    id: giant.body.id,
    moons: giant.moons.map((m) => ({ id: m.id, axis: into(giant.body.axis), at: into(times(sub3(places.get(m.id)!, home), AU_KM * 1000)), radius: m.radius, mass: m.mass, albedo: albedoOf(m.surface), law: lawOf(m.surface), surface: m.surface })),
  };
  const sunWay = into(toSun);
  const sunFar = Math.hypot(...sub3(places.get(starId)!, home));
  const apart = (a: V3, b: V3) => Math.acos(clamp(a[0] * b[0] + a[1] * b[1] + a[2] * b[2]));
  // (The giant's disc from the planet's middle, for what it hides.)
  const giantWay = giantNow && (times(giantNow.at as Vec3, 1 / Math.hypot(...giantNow.at)) as unknown as V3);
  const giantWide = giantNow ? Math.asin(Math.min(0.9999, giantNow.radius / Math.hypot(...giantNow.at))) : 0;
  const suns = others.map(({ id, star: s }) => {
    const to = sub3(places.get(id)!, home);
    const far = Math.hypot(...to);
    const way = into(unit3(to));
    const radius = Math.max(1e-7, (s.radius * SUN_RADIUS_AU) / far);
    const behind = far > sunFar;
    const apartSun = apart(way, sunWay);
    const byGiant = giantWay ? covered(radius, giantWide, apart(way, giantWay)) : 0;
    return {
      id,
      way,
      radius,
      share: s.luminosity / (far * far) / Math.max(1e-30, star.luminosity / (sunFar * sunFar)),
      temperature: s.temperature,
      behind,
      hidden: Math.max(behind ? covered(radius, sunRadius, apartSun) : 0, byGiant),
      hides: behind ? 0 : covered(sunRadius, radius, apartSun),
      far: far * AU_KM * 1000,
      mass: s.mass / EARTH_SUNS,
    };
  });
  const starAt = places.get(starId)!;
  const planets = system.planets.map((p) => {
    const at = places.get(p.id)!;
    const to = sub3(at, home);
    const far = Math.hypot(...to);
    const body = map.byId.get(p.id)!;
    // (From a moon of the gate's world, never itself among them.)
    const moons =
      p.id === map.gate.id
        ? system.moons.filter((m) => m.id !== gate.id).map((m) => ({ id: m.id, axis: into(m.axis), at: into(plus(times(to, AU_KM * 1000), skyMoonAt(m, unit3(sub3(starAt, at))).way, m.distance)), radius: m.radius, mass: m.mass, albedo: albedoOf(m.surface), law: lawOf(m.surface), surface: m.surface }))
        : p.moons.map((m) => ({ id: m.id, axis: into(body.axis), at: into(times(sub3(places.get(m.id)!, home), AU_KM * 1000)), radius: m.radius, mass: m.mass, albedo: albedoOf(m.surface), law: lawOf(m.surface), surface: m.surface }));
    return { id: p.id, index: p.index, way: into(unit3(to)), far: far * AU_KM * 1000, radius: p.radius, sun: into(unit3(sub3(starAt, at))), light: p.light, before: far < sunFar, axis: into(body.axis), meridian: into(body.facing(now)), mass: p.mass, sphere: p.sphere, moons };
  });
  return { axes, sun: sunWay, sunRadius, sunFar: sunFar * AU_KM * 1000, sunMass: star.mass / EARTH_SUNS, sunId: starId, home: system.home, moons: heavens, suns, giant: giantNow, planets, hour: clock.hour, phase: clock.phase };
}

/** The hour at a place by where its sun is (`meridian` its meridian's way, `east` its east, in the system's frame): noon, it is on it; 0 to 24, and its day's share. */
export function hourFrom(toSun: Vec3, meridian: Vec3, east: Vec3): { hour: number; phase: number } {
  const west = Math.atan2(-dot3(toSun, east), dot3(toSun, meridian));
  const hour = (((12 + (west / TURN) * 24) % 24) + 24) % 24;
  return { hour, phase: hour / 24 };
}

/** A moon's albedo, its colour aside: what the sky draws it by (glSky360.ts) and what it lights the land by (world.ts), its maria darkening it to about the Moon's 0.12. */
export const MOON_ALBEDO = 0.15;
/**
 * A moon's light on the whole by its phase angle `alpha` (radians: 0 full, between the sun from it and the eye from it), as a share of its full's: the
 * Moon's as measured (Allen's Astrophysical Quantities, 4th ed., its V(α): 0.026 magnitudes a degree, and 4e-9 times the degrees to the fourth). Its
 * dust's shadows and its rough ground darken it away from full far more than a smooth ball's: at a quarter 0.09 of its full, a Lambert ball's 0.32, a
 * crescent a third lit 0.03 (docs/real-sky-plan/05 phase 4).
 */
export function moonPhase(alpha: number, law: PhaseLaw = MOON_LAW): number {
  const deg = (Math.min(Math.PI, Math.max(0, alpha)) * 180) / Math.PI;
  return 10 ** (-0.4 * (law[0] * deg + law[1] * deg ** 4));
}
/** A phase law as magnitudes: so many a degree of its phase angle, and so many times the degrees to the fourth. */
export type PhaseLaw = readonly [linear: number, quartic: number];
/** The Moon's (Allen's, `moonPhase`). */
export const MOON_LAW: PhaseLaw = [0.026, 4e-9];
/**
 * What each ground reflects at full as measured, its geometric albedo (V, NASA's planetary fact sheets), and how it darkens away from full (docs/real-sky-plan/05
 * phase 4; the owner: "Every moon reflects like grey rock (15 %). An icy one would be three to five times brighter"). Rock: the Moon's 0.12, its maria in it.
 * Ice: the bright icy moons', Europa 0.68 and Ganymede 0.44, 0.56 between them (Callisto's dirty ice, 0.19, is nearer rock; Saturn's, 0.7 to 1, brighter
 * still). Dark rubble: Phobos 0.07, Deimos 0.08. Sulphur: Io's 0.62; a hazy one: Titan's 0.22.
 * Bright ice darkens away from full about half as fast as the Moon's dust at 30° to 60°, as fast near 120° (light scattered many times in it fills its
 * shadows; its phase integral near 1, the Moon's 0.6): Europa's and Ganymede's light seen by Cassini from 0° to 130° (Mayorga, Charbonneau and Thorngren
 * 2020, AJ 160, 238), as Allen's law fits it, Europa's 0.0151 a degree and 8.4e-9 to the fourth, Ganymede's 0.0172 and 7.7e-9: between them. Io's the same
 * way (0.58 magnitudes at 30°, 2.33 at 90°). Dark rubble and a haze: the Moon's.
 */
const GROUNDS: Record<MoonSurface, { albedo: number; law: PhaseLaw }> = {
  rock: { albedo: 0.12, law: MOON_LAW },
  dark: { albedo: 0.075, law: MOON_LAW },
  ice: { albedo: 0.56, law: [0.0162, 8e-9] },
  sulphur: { albedo: 0.62, law: [0.0208, 6.1e-9] },
  haze: { albedo: 0.22, law: MOON_LAW },
};
/** A moon's albedo by its ground, its colour aside: as the Moon's (`MOON_ALBEDO`) is to its measured 0.12. */
export const albedoOf = (surface: MoonSurface) => (MOON_ALBEDO * GROUNDS[surface].albedo) / GROUNDS.rock.albedo;
/** How a moon of that ground darkens away from full (`moonPhase`). */
export const lawOf = (surface: MoonSurface): PhaseLaw => GROUNDS[surface].law;

/** A Lambert sphere's light by its phase angle `beta` (radians, 0 full), a share of its full's (Russell 1916): (sin β + (π - β) cos β) / π. */
export function lambertPhase(beta: number): number {
  const b = Math.min(Math.PI, Math.max(0, beta));
  return (Math.sin(b) + (Math.PI - b) * Math.cos(b)) / Math.PI;
}
/**
 * The planet's light on a moon (planetshine; on our Moon, earthshine), as a share of the star's at the planet, per unit of what the planet reflects on the
 * whole (its spherical albedo, world.ts planetAlbedo): the planet a Lambert sphere (its geometric albedo 2/3 of that), seen from the moon as much lit as its
 * phase angle there leaves it (between the sun and the moon from its middle: a new moon sees it full), as big as it is from there. `moon`: from the
 * planet's middle, m; `radius`: the planet's, m.
 */
export function planetshine(moon: V3, sun: V3, radius: number): number {
  const far = Math.hypot(...moon);
  const beta = Math.acos(clamp((moon[0] * sun[0] + moon[1] * sun[1] + moon[2] * sun[2]) / far));
  return (2 / 3) * lambertPhase(beta) * (radius / far) ** 2;
}
/**
 * What open sea and ice reflect (the sea 0.06: Payne 1972, 0.053 under a clear sky, Jin et al. 2004; snow on ice 0.8 to 0.9, bare ice 0.6 to 0.7: Perovich et
 * al. 2002); how thick a planet's clouds are, its mean (the Earth's 3.7: ISCCP, Rossow and Schiffer 1999), and how far forward their drops send light (0.85).
 */
export const PLANET_GROUNDS = { sea: 0.06, ice: 0.8, cloudDepth: 3.7, cloudG: 0.85 } as const;
/**
 * What a planet reflects on the whole, by colour (its spherical albedo, linear): its open sea, its ice and its land (their shares of its face; `land` what
 * its land reflects), under its air and, where they are (`clouds`, their share), its clouds. Each layer by the two-stream reflectance of a layer that takes
 * nothing, by two streams (Bohren 1987: (1 - g) τ / (2 + (1 - g) τ)): its air's (air.ts: its gas's τ straight up, its dust's and its haze's as much as they send
 * light back, (1 - g) τ), its clouds' over it; the ground under them seen through them both ways (the adding of layers: R + T² S / (1 - R S)), less what
 * the air takes on the way (its τ straight up of what it takes and does not scatter, its ozone's too). `cloudDepth`: its clouds' optical depth, the Earth's mean
 * unless said.
 */
export function planetAlbedo(p: { sea: number; ice: number; land: V3; clouds: number; air: AirLayers; cloudDepth?: number }): V3 {
  const { sea, ice } = PLANET_GROUNDS;
  return planetOver(p, [0, 1, 2].map((c) => p.sea * sea + p.ice * ice + Math.max(0, 1 - p.sea - p.ice) * p.land[c]!) as unknown as V3).albedo;
}
/**
 * The same over a ground that reflects `ground` (by colour, linear): what the planet reflects on the whole (`albedo`), and how much more for each more
 * its ground reflects there (`slope`, d albedo / d ground), as `planetAlbedo` has it. What a ball's face shows of its own ground, and how much its air
 * and its clouds hide it (neighbours.ts `groundLight`): none airless (its albedo its ground's, its slope 1), all but nothing under a Venus's deck.
 */
export function planetOver(p: { clouds: number; air: AirLayers; cloudDepth?: number }, ground: V3): { albedo: V3; slope: V3 } {
  const a = p.air;
  // (Its clouds as thick as the Earth's on the mean, or as said: a Venus's deck, neighbours.ts THICK_CLOUDS.)
  const cloud = (1 - PLANET_GROUNDS.cloudG) * (p.cloudDepth ?? PLANET_GROUNDS.cloudDepth);
  const [albedo, slope] = [[0, 0, 0], [0, 0, 0]];
  for (let c = 0; c < 3; c++) {
    const g = ground[c]!;
    const scatters = a.gasScatters[c]! * a.gas + (1 - a.dustG[c]!) * a.dustScatters[c]! * a.dust + (1 - a.hazeG) * a.hazeScatters[c]! * a.haze;
    const takes = (a.gasTakes[c]! - a.gasScatters[c]!) * a.gas + (a.dustTakes[c]! - a.dustScatters[c]!) * a.dust + (a.hazeTakes[c]! - a.hazeScatters[c]!) * a.haze + a.ozoneTakes[c]! * a.ozone[1];
    const through = Math.exp(-2 * takes);
    // (A layer that takes nothing over the ground: what it reflects, and what of the ground's comes back through it, both ways.)
    const over = (tau: number, share: number) => {
      const r = tau / (2 + tau);
      albedo[c]! += share * (r + ((1 - r) ** 2 * g * through) / (1 - r * g));
      slope[c]! += (share * (1 - r) ** 2 * through) / (1 - r * g) ** 2;
    };
    over(scatters + cloud, p.clouds);
    over(scatters, 1 - p.clouds);
  }
  return { albedo: albedo as unknown as V3, slope: slope as unknown as V3 };
}
/**
 * The same for a ball of Lommel and Seeliger's dust (its face as bright to its rim as it is full: the sky's moons, glSky360.ts), as a share of its full's:
 * 1 - sin(α/2) tan(α/2) ln(cot(α/4)). What the sky draws a moon by, before it takes it to the Moon's (`moonPhase`).
 */
export function dustPhase(alpha: number): number {
  const a = Math.min(Math.PI - 1e-3, Math.max(1e-3, alpha));
  return Math.max(0, 1 - Math.sin(a / 2) * Math.tan(a / 2) * Math.log(1 / Math.tan(a / 4)));
}

/** How much of a moon's face is lit as seen from `eye` (both from the planet's middle, m), 0 to 1, the sun the way `sun`. */
export function litShare(moon: V3, eye: V3, sun: V3): number {
  const to = unit3(sub3(eye as Vec3, moon as Vec3));
  return (1 + dot3(to, sun as Vec3)) / 2;
}

/**
 * How much of the sun's light reaches a moon, 0 to 1 (its world's shadow on it: a lunar eclipse), from its middle: by how far it is from the
 * shadow's axis, between the umbra's edge and the penumbra's, as wide there as the sun's size makes them. `radius`: the world's, m.
 */
export function sunOnMoon(moon: V3, moonRadius: number, sun: V3, sunRadius: number, radius: number): number {
  const along = -dot3(moon as Vec3, sun as Vec3);
  if (along <= 0) return 1;
  const off = Math.hypot(moon[0] + sun[0] * along, moon[1] + sun[1] * along, moon[2] + sun[2] * along);
  const [umbra, penumbra] = [radius - along * sunRadius, radius + along * sunRadius];
  if (off >= penumbra + moonRadius) return 1;
  const t = clamp((off - umbra + moonRadius) / Math.max(1e-6, penumbra - umbra + 2 * moonRadius), 0, 1);
  return t * t * (3 - 2 * t);
}

/** How much of a disc of angular radius `a` one of radius `b` hides, its middle `apart` from it (radians), 0 to 1: a moon before the sun. */
/** How many points over the sun's disc `seenMiddle` tries, a sunflower's: even, in no rows. */
export const SEEN_POINTS = 256;
const SEEN_SPOTS = Array.from({ length: SEEN_POINTS }, (_, i) => {
  const r = Math.sqrt((i + 0.5) / SEEN_POINTS);
  const a = i * 2.399963229728653;
  return [r * Math.cos(a), r * Math.sin(a)] as const;
});
/**
 * The middle of what is seen of the sun's disc (`sun` a unit way, `radius` its own, radians) past the discs before it (`covers`: each one's unit way and
 * radius, radians): where its light, and its glare in the eye, comes from. The sun's middle when none of it is hidden, or all of it (the owner, 2026-12-14:
 * "The sun glows through that giant": its glare drawn round its middle, hidden behind the giant's limb, a thin edge of it alone showing).
 */
export function seenMiddle(sun: V3, radius: number, covers: readonly { way: V3; radius: number }[]): V3 {
  const near = covers.filter((c) => Math.acos(clamp(dot3([...c.way], [...sun]))) < c.radius + radius);
  if (!near.length) return sun;
  const side: Vec3 = Math.abs(sun[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
  const at: Vec3 = [sun[0], sun[1], sun[2]];
  const u = unit3(cross3(at, side));
  const v = cross3(u, at);
  const sum: Vec3 = [0, 0, 0];
  let seen = 0;
  for (const [a, b] of SEEN_SPOTS) {
    const p = unit3(plus(plus(at, u, radius * a), v, radius * b));
    if (near.some((c) => Math.acos(clamp(dot3([...c.way], p))) < c.radius)) continue;
    sum[0] += p[0];
    sum[1] += p[1];
    sum[2] += p[2];
    seen++;
  }
  return seen && seen < SEEN_POINTS ? unit3(sum) : sun;
}

export function covered(a: number, b: number, apart: number): number {
  if (apart >= a + b) return 0;
  if (apart <= Math.abs(b - a)) return b >= a ? 1 : (b * b) / (a * a);
  const x = (apart * apart + a * a - b * b) / (2 * apart);
  const y = apart - x;
  const lens = a * a * Math.acos(clamp(x / a)) - x * Math.sqrt(Math.max(0, a * a - x * x)) + b * b * Math.acos(clamp(y / b)) - y * Math.sqrt(Math.max(0, b * b - y * y));
  return clamp(lens / (Math.PI * a * a), 0, 1);
}
