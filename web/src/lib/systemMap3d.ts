// The star system map in 3D (docs/PLANET_PLAN.md phase 6, the owner's request of 2026-12-05: "3D and interactive",
// in place of the planet view in the star system map mode): the system as a small model, its planets on their
// orbits (a step out each: the log of their distances; each orbit slightly tilted, by seed), moving round their
// star (the inner faster, as Kepler has it, but in seconds, not years), their moons round them; a camera turned,
// zoomed and pointed at a planet by the player. Pure: positions, the camera's projection, what is under the pointer.
// features/SystemMap3D.tsx draws it on a canvas, on the frame clock's beat.
import { giantColor, seededRandom, starName, type Star, type StarSystem, type SystemPlanet } from '@stargate/shared';
import { starColor } from './atmosphere.ts';

export type V3 = [number, number, number];

export type SceneStar = { pos: V3; r: number; color: string; kind: Star['kind']; disc: boolean; spin: number; name: string };
export type SceneBody = {
  id: string;
  kind: SystemPlanet['kind'];
  gate: boolean;
  /** Its orbit: radius (scene units), tilt and where it crosses the plane (radians), where it was at time 0. */
  orbit: number;
  tilt: number;
  node: number;
  phase: number;
  /** One round, seconds (shown, not real); its real distance (AU) and year (days). */
  period: number;
  distance: number;
  days: number;
  r: number;
  color: string;
  ring: { inner: number; outer: number; color: string } | null;
  moons: { orbit: number; period: number; phase: number; r: number }[];
  radius: number;
  moonCount: number;
  /** A real system's planet's name (shared solar.ts). */
  name?: string;
};
export type SystemScene = {
  stars: SceneStar[];
  bodies: SceneBody[];
  companion: (SceneStar & { distance: number }) | null;
  /** Far background stars: directions. */
  sky: { dir: V3; size: number; alpha: number }[];
  /** The outermost orbit's radius (for the camera's reach). */
  extent: number;
};

const css = (r: number, g: number, b: number) => `rgb(${Math.round(Math.min(255, r))}, ${Math.round(Math.min(255, g))}, ${Math.round(Math.min(255, b))})`;

function starCss(temperature: number): string {
  if (temperature <= 0) return 'rgb(0, 0, 0)';
  const [r, g, b] = starColor(Math.min(40000, Math.max(800, temperature)));
  const top = Math.max(r, g, b);
  return css((255 * r) / top, (255 * g) / top, (255 * b) / top);
}

/** A star's size in the model: giants big, dwarfs and dead stars small (their real sizes far too far apart to show). */
function starSize(star: Star): number {
  if (star.kind === 'black hole') return 0.35;
  if (star.kind === 'neutron star' || star.kind === 'pulsar' || star.kind === 'magnetar') return 0.12;
  if (star.kind === 'white dwarf') return 0.16;
  return Math.min(1.6, Math.max(0.3, 0.6 * Math.pow(star.radius, 0.33)));
}

function bodyColor(p: SystemPlanet, random: () => number, gateColor: string, giant: string | null): string {
  if (p.gate && giant) return giant;
  if (p.gate) return gateColor;
  const v = random();
  switch (p.kind) {
    case 'gas giant':
      return v < 0.6 ? css(200 + 30 * random(), 160 + 30 * random(), 110 + 30 * random()) : css(170 + 40 * random(), 120 + 30 * random(), 90 + 20 * random());
    case 'ice giant':
      return css(120 + 40 * random(), 180 + 40 * random(), 210 + 30 * random());
    case 'dwarf':
      return css(170 + 30 * v, 165 + 30 * v, 160 + 30 * v);
    default:
      if (p.insolation > 3) return css(120 + 40 * v, 95 + 30 * v, 80 + 20 * v);
      if (p.insolation < 0.05) return css(185 + 40 * v, 195 + 40 * v, 205 + 40 * v);
      return v < 0.5 ? css(150 + 50 * random(), 120 + 40 * random(), 90 + 30 * random()) : css(120 + 40 * v, 120 + 40 * v, 125 + 40 * v);
  }
}

/** The model of a system (`gateColor`: the gate's world's land colour). */
export function systemScene(system: StarSystem, seed: number, gateColor: string): SystemScene {
  const random = seededRandom(seed, 150);
  const lit = system.layout === 'close pair' || system.layout === 'triple' ? 2 : 1;
  const central = system.stars.slice(0, lit);
  const sizes = central.map(starSize);
  const apart = central.length > 1 ? sizes[0]! + sizes[1]! + 0.4 : 0;
  const stars: SceneStar[] = central.map((s, i) => ({
    pos: [central.length > 1 ? (i === 0 ? -apart / 2 : apart / 2) : 0, 0, 0],
    r: sizes[i]!,
    color: starCss(s.temperature),
    kind: s.kind,
    disc: !!s.disc,
    spin: s.spin ?? 1,
    name: starName(s),
  }));
  const inner = Math.max(...sizes) + apart / 2 + 1.4;
  const outer = inner + 10;
  const planets = system.planets;
  const lo = Math.log(planets[0]?.distance ?? 1);
  const hi = Math.log(planets[planets.length - 1]?.distance ?? 1);
  const giant = system.giant ? (({ r, g, b }) => css(r, g, b))(giantColor(system.giant)) : null;
  const bodies: SceneBody[] = planets.map((p) => {
    const t = hi > lo ? (Math.log(p.distance) - lo) / (hi - lo) : 0.5;
    const orbit = inner + (outer - inner) * t;
    const r = p.kind === 'gas giant' ? 0.32 + 0.012 * p.radius : p.kind === 'ice giant' ? 0.26 + 0.02 * p.radius : p.kind === 'dwarf' ? 0.07 : 0.1 + 0.08 * Math.sqrt(p.radius);
    const rolled = p.gate && system.giant ? system.giant.rings !== null : p.kind === 'gas giant' ? random() < 0.4 : p.kind === 'ice giant' ? random() < 0.15 : false;
    const ringed = p.ringed ?? rolled;
    const shown = Math.min(4, p.moons);
    return {
      id: p.id,
      kind: p.kind,
      gate: p.gate,
      orbit,
      tilt: ((random() - 0.5) * 8 * Math.PI) / 180,
      node: random() * 2 * Math.PI,
      phase: random() * 2 * Math.PI,
      // Kepler's third law, shown in seconds: the innermost round in about forty.
      period: 40 * Math.pow(orbit / inner, 1.5),
      distance: p.distance,
      days: Math.round(365.25 * Math.sqrt(p.distance ** 3 / Math.max(1e-3, central.reduce((sum, s) => sum + s.mass, 0)))),
      r,
      color: bodyColor(p, random, gateColor, giant),
      ring: ringed ? { inner: r * 1.3, outer: r * 2.2, color: p.kind === 'ice giant' ? 'rgba(170, 200, 220, 0.55)' : 'rgba(215, 180, 135, 0.6)' } : null,
      moons: Array.from({ length: shown }, (_, k) => ({ orbit: r * (ringed ? 2.6 : 1.8) + 0.12 * k, period: 6 + 4 * k + random() * 3, phase: random() * 2 * Math.PI, r: 0.035 })),
      radius: p.radius,
      moonCount: p.moons,
      ...(p.name ? { name: p.name } : {}),
    };
  });
  const far = system.stars[lit];
  const away = random() * 2 * Math.PI;
  const companion = far
    ? { pos: [Math.cos(away) * outer * 1.7, 1.2, Math.sin(away) * outer * 1.7] as V3, r: Math.max(0.2, starSize(far) * 0.8), color: starCss(far.temperature), kind: far.kind, disc: !!far.disc, spin: far.spin ?? 1, name: starName(far), distance: system.separation }
    : null;
  const sky = Array.from({ length: 260 }, () => {
    const z = random() * 2 - 1;
    const a = random() * 2 * Math.PI;
    const s = Math.sqrt(1 - z * z);
    return { dir: [s * Math.cos(a), z, s * Math.sin(a)] as V3, size: 0.4 + random() * 1.1, alpha: 0.2 + random() * 0.6 };
  });
  return { stars, bodies, companion, sky, extent: outer };
}

/** Where a point of an orbit of radius `orbit`, tilted `tilt` about the line at `node`, is at angle `a`. */
export function orbitPoint(orbit: number, tilt: number, node: number, a: number): V3 {
  // In its plane, then tilted about its line of nodes.
  const x = orbit * Math.cos(a);
  const z = orbit * Math.sin(a);
  const cn = Math.cos(node);
  const sn = Math.sin(node);
  // Into the frame where the line of nodes is the x axis, tilt about it, and back.
  const u = x * cn + z * sn;
  const w = -x * sn + z * cn;
  const y = w * Math.sin(tilt);
  const w2 = w * Math.cos(tilt);
  return [u * cn - w2 * sn, y, u * sn + w2 * cn];
}

/** A body's place at `t` seconds. */
export function bodyAt(b: SceneBody, t: number): V3 {
  return orbitPoint(b.orbit, b.tilt, b.node, b.phase + (2 * Math.PI * t) / b.period);
}

export type Camera = { yaw: number; pitch: number; distance: number; target: V3; fov: number };

export const DEFAULT_CAMERA: Camera = { yaw: 0.5, pitch: 0.5, distance: 26, target: [0, 0, 0], fov: 0.9 };

export type Projected = { x: number; y: number; depth: number; scale: number };

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const norm = (a: V3): V3 => {
  const l = Math.hypot(a[0], a[1], a[2]) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};

/** The camera's place and its axes. */
export function cameraFrame(cam: Camera) {
  const eye: V3 = [
    cam.target[0] + cam.distance * Math.cos(cam.pitch) * Math.sin(cam.yaw),
    cam.target[1] + cam.distance * Math.sin(cam.pitch),
    cam.target[2] + cam.distance * Math.cos(cam.pitch) * Math.cos(cam.yaw),
  ];
  const forward = norm(sub(cam.target, eye));
  const right = norm(cross(forward, [0, 1, 0]));
  const up = cross(right, forward);
  return { eye, forward, right, up };
}

/** A point on the screen (`w` × `h` px): where, how deep, how many px a scene unit is there; null behind the camera. */
export function project(p: V3, cam: Camera, w: number, h: number, frame = cameraFrame(cam)): Projected | null {
  const v = sub(p, frame.eye);
  const z = dot(v, frame.forward);
  if (z <= 0.05) return null;
  const f = h / 2 / Math.tan(cam.fov / 2);
  return { x: w / 2 + (dot(v, frame.right) * f) / z, y: h / 2 - (dot(v, frame.up) * f) / z, depth: z, scale: f / z };
}

/** A direction at infinity on the screen (the background stars): null behind. */
export function projectDirection(d: V3, cam: Camera, w: number, h: number, frame = cameraFrame(cam)): { x: number; y: number } | null {
  const z = dot(d, frame.forward);
  if (z <= 0.05) return null;
  const f = h / 2 / Math.tan(cam.fov / 2);
  return { x: w / 2 + (dot(d, frame.right) * f) / z, y: h / 2 - (dot(d, frame.up) * f) / z };
}

/** The camera turned by a drag (px), its pitch kept from the poles. */
export function turned(cam: Camera, dx: number, dy: number): Camera {
  return { ...cam, yaw: cam.yaw - dx * 0.006, pitch: Math.min(1.45, Math.max(-1.45, cam.pitch + dy * 0.006)) };
}

/** The camera zoomed by a wheel's `delta`, within `near` and `far`. */
export function zoomed(cam: Camera, delta: number, near: number, far: number): Camera {
  return { ...cam, distance: Math.min(far, Math.max(near, cam.distance * Math.exp(delta * 0.0012))) };
}

/** The body under the pointer (px), the nearest in front if several: its index, or -1. */
export function bodyUnder(points: (Projected & { r: number })[], x: number, y: number, slack = 6): number {
  let best = -1;
  let depth = Infinity;
  points.forEach((p, i) => {
    if (Math.hypot(p.x - x, p.y - y) <= p.r + slack && p.depth < depth) {
      best = i;
      depth = p.depth;
    }
  });
  return best;
}
