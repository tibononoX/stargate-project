// The sky's bodies where they really are (the owner's request, 2026-12-10: "make the planet orbit its real sun, don't fake it in the sky, same for
// moons"; docs/REAL_SKY_PLAN.md): the planet goes round its star on its orbit (shared bodies.ts, the star system map's, on the game's year) and
// turns on its leaning axis, its hour at the gate the game's (skyClock's); its moons go round it on orbits of their own, as far off and as big as
// the map has them, new and full when the game's sky has them so, but each in a plane of its own: their Laplace plane, between its equator and its
// orbit (near ones by its equator, far ones by its orbit), and a few degrees off it; the stars stay where they are among them all. The sun's path
// through the day and the year, the moons' through the month, their phases and eclipses: what that makes them, nothing set in the sky. In the
// gate's land's frame (x right, y up, z back), from the planet's middle, m. The 2D game keeps its own sky (skyClock). Pure.
import { AU_KM, EARTH_SUNS, SUN_RADIUS_AU, cross3, dot3, seededRandom, skyClock, skyTraits, starSystem, sub3, systemBodies, systemSky, unit3, westIsRight, type Environment, type SystemBodies, type Vec3 } from '@stargate/shared';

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
type MoonOrbit = { axis: Vec3; distance: number; radius: number; period: number; offset: number; tint: number };
type System = { map: SystemBodies; moons: MoonOrbit[]; sunRadius: number; starId: string };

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

let made: { env: Environment; seed: number; system: System } | null = null;
function systemOf(env: Environment, seed: number): System {
  if (made?.env === env && made.seed === seed) return made.system;
  const stars = starSystem(env, seed);
  const map = systemBodies(stars, env, seed);
  const gate = map.gate;
  const host = gate.parent ? map.byId.get(gate.parent) : null;
  const orbitAxis: Vec3 = gate.orbit ? unit3(cross3(gate.orbit.p, gate.orbit.q)) : [0, 0, 1];
  const far = (gate.orbit?.distance ?? 1) * AU_KM;
  const mass = gate.world!.mass;
  // (What it goes round: its giant, or its star, or its close pair: Earths.)
  const hostMass = host?.world ? host.world.mass : stars.stars.slice(0, stars.layout === 'close pair' || stars.layout === 'triple' ? 2 : 1).reduce((s, st) => s + st.mass, 0) / EARTH_SUNS;
  const traits = skyTraits(seed, env.moons).moons;
  const random = seededRandom(seed, 2050);
  const moons: MoonOrbit[] = [];
  for (const b of map.bodies) {
    if (b.skyMoon === undefined || b.parent !== gate.id || !b.orbit || !b.world) continue;
    const t = traits[b.skyMoon];
    if (!t) continue;
    const km = b.orbit.distance * AU_KM;
    const plane = laplaceAxis(gate.axis, orbitAxis, km, gate.world!.radiusKm, far, mass / Math.max(1e-9, hostMass));
    // A few degrees off it, about a line of its own.
    const [tilt, node] = [random() * FREE_TILT * RAD, random() * TURN];
    const u = unit3(Math.abs(plane[2]) < 0.9 ? cross3(plane, [0, 0, 1]) : cross3(plane, [1, 0, 0]));
    const line = plus(times(u, Math.cos(node)), cross3(plane, u), Math.sin(node));
    const axis = unit3(plus(times(plane, Math.cos(tilt)), cross3(line, plane), Math.sin(tilt)));
    moons[b.skyMoon] = { axis, distance: km * 1000, radius: b.world.radiusKm * 1000, period: t.period, offset: t.offset, tint: t.tint };
  }
  // (Its sun as big as it is from there: a dead star a point.)
  const sunRadius = Math.max(2e-4, systemSky(stars, env, seed, 0).sunSize * SUN_RADIUS_AU);
  const system = { map, moons: moons.filter(Boolean), sunRadius, starId: stars.star.id };
  made = { env, seed, system };
  return system;
}

/** The sky's bodies at a moment, in the gate's land's frame (x right, y up, z back), from the planet's middle. */
export type Heavens = {
  /** From the system's frame to the land's: its axes there (x, y, z), so the stars stay where they are among the bodies. */
  axes: [V3, V3, V3];
  /** The way to the sun, a unit long; how big it looks, its radius, radians. */
  sun: V3;
  sunRadius: number;
  /** Each moon: where it is (m), its radius (m), how far round it is from its sun, radians (0: new), its colour (0 grey to 1 ochre). */
  moons: { at: V3; radius: number; elongation: number; tint: number }[];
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

export function heavensAt(env: Environment, seed: number, now: number, latitude: number, facing: number): Heavens {
  const { map, moons, sunRadius, starId } = systemOf(env, seed);
  const gate = map.gate;
  const places = map.places(now);
  const home = places.get(gate.id)!;
  const toSun = unit3(sub3(places.get(starId)!, home));
  // The gate's ground on its turning world: up, north and east there, in the system's frame.
  const [axis, meridian] = [gate.axis, gate.facing(now)];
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
  const clock = skyClock(env, seed, now);
  const days = now / (env.day.minutes * 60_000) + env.day.offset;
  const heavens = moons.map((m) => {
    const turned = days / m.period + m.offset;
    const elongation = (turned - Math.floor(turned)) * TURN;
    const sunward = unit3(plus(toSun, m.axis, -dot3(toSun, m.axis)));
    const way = plus(times(sunward, Math.cos(elongation)), cross3(m.axis, sunward), Math.sin(elongation));
    return { at: into(times(way, m.distance)), radius: m.radius, elongation, tint: m.tint };
  });
  return { axes, sun: into(toSun), sunRadius, moons: heavens, hour: clock.hour, phase: clock.phase };
}

/** A moon's albedo, its colour aside: what the sky draws it by (glSky360.ts) and what it lights the land by (world.ts), its maria darkening it to about the Moon's 0.12. */
export const MOON_ALBEDO = 0.15;
/**
 * A moon's light on the whole by its phase angle `alpha` (radians: 0 full, between the sun from it and the eye from it), as a share of its full's: the
 * Moon's as measured (Allen's Astrophysical Quantities, 4th ed., its V(α): 0.026 magnitudes a degree, and 4e-9 times the degrees to the fourth). Its
 * dust's shadows and its rough ground darken it away from full far more than a smooth ball's: at a quarter 0.09 of its full, a Lambert ball's 0.32, a
 * crescent a third lit 0.03 (docs/real-sky-plan/05 phase 4).
 */
export function moonPhase(alpha: number): number {
  const deg = (Math.min(Math.PI, Math.max(0, alpha)) * 180) / Math.PI;
  return 10 ** (-0.4 * (0.026 * deg + 4e-9 * deg ** 4));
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
export function covered(a: number, b: number, apart: number): number {
  if (apart >= a + b) return 0;
  if (apart <= Math.abs(b - a)) return b >= a ? 1 : (b * b) / (a * a);
  const x = (apart * apart + a * a - b * b) / (2 * apart);
  const y = apart - x;
  const lens = a * a * Math.acos(clamp(x / a)) - x * Math.sqrt(Math.max(0, a * a - x * x)) + b * b * Math.acos(clamp(y / b)) - y * Math.sqrt(Math.max(0, b * b - y * y));
  return clamp(lens / (Math.PI * a * a), 0, 1);
}
