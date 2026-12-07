// The star system map's workings (the owner's request, 2026-12-06: better visuals, live positions, every body clickable
// down to the moons): how the system is laid out, its camera, what is under the pointer, which names fit, its clock.
// Where each body is comes from shared bodies.ts, the gate's sky's own figures: this only decides how far out each orbit
// is drawn and how big each body. Two scales, and anything between them as one turns into the other: readable (each
// orbit a step out, its moons and rings in a space of their own, so nothing ever runs into anything else; the bodies
// far bigger than they are) and true (distances and sizes as they are, the bodies never smaller than a dot). Pure,
// tested (test/starMap.test.ts); lib/glMap.ts draws it, features/StarMap.tsx is the page's part.
import { AU_KM, length3, orbitAt, type Rgb, type SystemBodies, type SystemBody, type Vec3 } from '@stargate/shared';

export type MapItem = {
  body: SystemBody;
  /** What it goes round (its place in the list), or -1. */
  parent: number;
  /** Its radius drawn readable (scene units) and as it is (AU). */
  size: number;
  real: number;
  /** A moon's distance from its planet, a pair's star's from the middle, drawn readable (scene units). */
  ring: number;
  /** How far what goes round it reaches, itself at least: readable, and as it is (AU). */
  cell: number;
  realCell: number;
  /** The smallest it is drawn (its radius, px). */
  least: number;
};

export type MapLayout = {
  items: MapItem[];
  byId: Map<string, number>;
  /** How far out the outermost orbit is drawn (scene units): the same in both scales. */
  extent: number;
  /** Scene units an AU in true scale. */
  scale: number;
  /** How far out (readable, scene units) a distance from the middle (AU) is drawn. */
  radial(au: number): number;
  /** Where water could be liquid round its stars: from, to (AU); none round what gives no light. */
  zone: [number, number] | null;
};

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const AU_PER_SUN = 0.00465;

/** A star's radius drawn readable: giants big, dwarfs small, dead stars a point (their real sizes are far too far apart). */
export function starSize(body: SystemBody): number {
  const star = body.star!;
  switch (star.kind) {
    case 'black hole':
      return 0.26;
    case 'neutron star':
    case 'pulsar':
    case 'magnetar':
      return 0.1;
    case 'white dwarf':
      return 0.17;
    case 'giant':
      return clamp(0.62 * Math.pow(star.radius, 0.2), 0.95, 1.6);
    case 'supergiant':
      return clamp(0.62 * Math.pow(star.radius, 0.2), 1.5, 2.1);
    default:
      return clamp(0.62 * Math.pow(star.radius, 0.36), 0.32, 1.2);
  }
}

/** How far round a star its own things reach (a black hole's disc), in its radii. */
export const STAR_REACH: Partial<Record<string, number>> = { 'black hole': 4.4 };

/** A world's radius drawn readable, by what it is. */
export function worldSize(body: SystemBody): number {
  const km = body.world!.radiusKm;
  if (body.role === 'moon') return body.gate ? 0.07 : 0.011 + 0.036 * Math.sqrt(km / 2600);
  const earths = km / 6371;
  switch (body.planet!.kind) {
    case 'gas giant':
      return 0.2 + 0.011 * clamp(earths, 7, 14);
    case 'ice giant':
      return 0.15 + 0.018 * clamp(earths, 2.5, 5);
    case 'dwarf':
      return 0.05 + 0.06 * Math.min(0.3, earths);
    default:
      return 0.075 + 0.062 * Math.sqrt(clamp(earths, 0.1, 2.5));
  }
}

/** The smallest a body is drawn, px (its radius): always there to see and to click. */
function least(body: SystemBody): number {
  if (body.star) return { 'black hole': 5, 'neutron star': 3, pulsar: 3, magnetar: 3, 'white dwarf': 3.4, 'brown dwarf': 5 }[body.star.kind as string] ?? 6.5;
  if (body.role === 'moon') return body.gate ? 2.4 : body.world!.radiusKm > 900 ? 1.7 : 1.15;
  return { 'gas giant': 5.2, 'ice giant': 4.4, rocky: 3.3, dwarf: 2.3 }[body.planet!.kind];
}

/** How far out the outermost orbit is drawn at least (scene units). */
const SPREAD = 4.6;

/** The gap round a body before its nearest moon, and between moons (scene units). */
const FIRST_GAP = 0.6;
const MOON_GAP = 0.034;

/** The system laid out. */
export function layoutOf(map: SystemBodies): MapLayout {
  const { bodies } = map;
  const byId = new Map(bodies.map((b, i) => [b.id, i]));
  const items: MapItem[] = bodies.map((body) => {
    const size = body.star ? starSize(body) : worldSize(body);
    const real = body.star ? Math.max(1e-7, body.star.radius * AU_PER_SUN) : body.world!.radiusKm / AU_KM;
    return { body, parent: body.parent ? byId.get(body.parent)! : -1, size, real, ring: 0, cell: size, realCell: real, least: least(body) };
  });
  // Each body's moons a step out each, past its rings; the deepest first (a moon's own moons before its planet's).
  for (let i = items.length - 1; i >= 0; i--) {
    const it = items[i]!;
    const moons = items.filter((m) => m.parent === i);
    const rings = it.body.world?.rings;
    let at = it.size * (rings && rings.ringlets.some((r) => r.opacity > 0.25) ? rings.outer + 0.18 : 1 + FIRST_GAP);
    for (const m of moons) {
      m.ring = at + m.cell;
      at = m.ring + m.cell + MOON_GAP;
    }
    it.cell = moons.length ? at : Math.max(it.size, rings ? it.size * rings.outer : 0);
    it.realCell = Math.max(it.real, ...moons.map((m) => m.body.orbit!.distance * (1 + m.body.orbit!.e) + m.realCell));
  }
  // The stars: alone in the middle, or a close pair side by side round its balance point.
  const stars = items.filter((it) => it.body.star);
  const near = stars.filter((it) => !it.body.orbit || Number.isFinite(it.body.orbit.hours));
  const far = stars.filter((it) => !near.includes(it));
  for (const s of stars) s.cell = s.size * (STAR_REACH[s.body.star!.kind] ?? 1);
  if (near.length > 1) {
    const apart = near[0]!.size + near[1]!.size + 0.35 * Math.max(near[0]!.size, near[1]!.size) + 0.12;
    const total = near[0]!.body.orbit!.distance + near[1]!.body.orbit!.distance;
    for (const s of near) s.ring = apart * clamp(s.body.orbit!.distance / total, 0.2, 0.8);
  }
  const core = Math.max(...near.map((s) => s.ring + s.cell));
  // The planets: each orbit clear of its neighbours' moons, a little farther the farther it really is.
  const planets = items.filter((it) => it.body.role === 'planet').sort((a, b) => a.body.orbit!.distance - b.body.orbit!.distance);
  const steps: { au: number; r: number }[] = [];
  let r = core + Math.max(0.42, 0.45 * core);
  planets.forEach((p, i) => {
    const before = planets[i - 1];
    const apart = before ? Math.log2(p.body.orbit!.distance / before.body.orbit!.distance) : 0;
    r += Math.max(0.13, p.cell) + (before ? Math.max(0.13, before.cell) + 0.1 + 0.14 * clamp(apart - 0.5, 0, 4) : 0);
    steps.push({ au: p.body.orbit!.distance, r });
  });
  // (A system of few planets spread out, or they would look huge.)
  const spread = clamp((SPREAD - core) / Math.max(0.1, r - core), 1, 2.2);
  const knots = steps.map((k) => ({ au: k.au, r: core + (k.r - core) * spread }));
  const extent = knots[knots.length - 1]?.r ?? core * 3;
  const first = knots[0] ?? { au: 1, r: core * 2 };
  const last = knots[knots.length - 1] ?? first;
  // Between two orbits, a smooth curve that only ever climbs (a cubic in the distance's log, its slopes the harmonic mean
  // of those either side): an oval orbit that crosses another's distance has no corner there.
  const slope = knots.slice(1).map((b, i) => (b.r - knots[i]!.r) / Math.max(1e-6, Math.log(b.au / knots[i]!.au)));
  const tangent = knots.map((_, i) => {
    const a = slope[i - 1] ?? slope[i] ?? 0.7;
    const b = slope[i] ?? a;
    return (2 * a * b) / Math.max(1e-9, a + b);
  });
  const radial = (au: number): number => {
    if (au <= first.au) return core * 1.06 + (first.r - core * 1.06) * Math.pow(Math.max(0, au / first.au), 0.8);
    for (let i = 1; i < knots.length; i++) {
      const a = knots[i - 1]!;
      const b = knots[i]!;
      if (au > b.au) continue;
      const wide = Math.max(1e-6, Math.log(b.au / a.au));
      const t = Math.log(au / a.au) / wide;
      return a.r * (1 + 2 * t) * (1 - t) ** 2 + b.r * t * t * (3 - 2 * t) + wide * (tangent[i - 1]! * t * (1 - t) ** 2 - tangent[i]! * t * t * (1 - t));
    }
    return last.r + tangent[tangent.length - 1]! * Math.log(au / last.au);
  };
  // True scale: the outermost orbit drawn as far out as in the readable one.
  const reach = Math.max(1e-6, ...planets.map((p) => p.body.orbit!.distance));
  const scale = extent / reach;
  for (const s of far) s.ring = extent * 1.3 + 0.8 + s.size;
  // Where water could be liquid: between a runaway greenhouse's edge and a frozen one's (Kopparapu's, by the light).
  const light = near.reduce((sum, s) => sum + s.body.star!.luminosity, 0);
  const zone: MapLayout['zone'] = light > 1e-5 ? [Math.sqrt(light / 1.1), Math.sqrt(light / 0.36)] : null;
  return { items, byId, extent, scale, radial, zone };
}

/** `a` to `b` by `t`, evenly in powers (both above 0). */
const between = (a: number, b: number, t: number) => (t <= 0 ? a : t >= 1 ? b : Math.exp(Math.log(Math.max(1e-12, a)) + (Math.log(Math.max(1e-12, b)) - Math.log(Math.max(1e-12, a))) * t));

/** A body's radius as drawn (scene units): `truth` 0 readable, 1 true. */
export const drawnSize = (it: MapItem, layout: MapLayout, truth: number) => between(it.size, it.real * layout.scale, truth);
/** And how far what goes round it reaches. */
export const drawnCell = (it: MapItem, layout: MapLayout, truth: number) => between(it.cell, it.realCell * layout.scale, truth);

/** How far from what it goes round a body `au` from it is drawn (scene units). */
export function drawnDistance(it: MapItem, layout: MapLayout, au: number, truth: number): number {
  const orbit = it.body.orbit;
  if (!orbit || au <= 0) return 0;
  if (it.body.role === 'planet') return between(layout.radial(au), au * layout.scale, truth);
  return between(it.ring * (au / orbit.distance), au * layout.scale, truth);
}

/** Every body's place in the scene, from their places in AU (shared bodies.ts): the system's middle at 0. */
export function scenePlaces(layout: MapLayout, places: Map<string, Vec3>, truth: number): Vec3[] {
  const out: Vec3[] = [];
  for (const it of layout.items) {
    const at = places.get(it.body.id)!;
    const from = it.parent >= 0 ? places.get(it.body.parent!)! : ([0, 0, 0] as Vec3);
    const rel: Vec3 = [at[0] - from[0], at[1] - from[1], at[2] - from[2]];
    const au = length3(rel);
    const k = au > 0 ? drawnDistance(it, layout, au, truth) / au : 0;
    const base = it.parent >= 0 ? out[it.parent]! : ([0, 0, 0] as Vec3);
    out.push([base[0] + rel[0] * k, base[1] + rel[1] * k, base[2] + rel[2] * k]);
  }
  return out;
}

// ------------------------------------------------------------------------------------------ the camera

export type MapCamera = {
  /** What it looks at (scene units), from which side (radians round the planets' north), how high over their plane, how far. */
  target: Vec3;
  yaw: number;
  pitch: number;
  distance: number;
  /** How long its lens is (1: the map's): the longer, the flatter the picture. */
  lens?: number;
};

/** How much the camera sees: half its height at a distance of 1 is tan(FOV / 2). */
const FOV = 0.6;
export const focal = (height: number) => height / 2 / Math.tan(FOV / 2);
export const PITCH: [number, number] = [-1.45, 1.5];

export type View = {
  width: number;
  height: number;
  /** Where the camera's line of sight meets the screen, px. */
  cx: number;
  cy: number;
  f: number;
  eye: Vec3;
  right: Vec3;
  up: Vec3;
  /** Towards the eye. */
  back: Vec3;
};

export function viewOf(cam: MapCamera, width: number, height: number, center = { x: width / 2, y: height / 2 }): View {
  const cp = Math.cos(cam.pitch);
  const back: Vec3 = [cp * Math.cos(cam.yaw), cp * Math.sin(cam.yaw), Math.sin(cam.pitch)];
  const right: Vec3 = [-Math.sin(cam.yaw), Math.cos(cam.yaw), 0];
  const up: Vec3 = [-Math.sin(cam.pitch) * Math.cos(cam.yaw), -Math.sin(cam.pitch) * Math.sin(cam.yaw), cp];
  const eye: Vec3 = [cam.target[0] + back[0] * cam.distance, cam.target[1] + back[1] * cam.distance, cam.target[2] + back[2] * cam.distance];
  return { width, height, cx: center.x, cy: center.y, f: focal(height) * (cam.lens ?? 1), eye, right, up, back };
}

export type Point = { x: number; y: number; depth: number; /** px a scene unit there. */ scale: number };

/** A place on the screen (px); its depth 0 or less: behind the eye. */
export function project(view: View, p: Vec3): Point {
  const x = p[0] - view.eye[0];
  const y = p[1] - view.eye[1];
  const z = p[2] - view.eye[2];
  const depth = -(x * view.back[0] + y * view.back[1] + z * view.back[2]);
  const scale = view.f / Math.max(1e-9, depth);
  return { x: view.cx + (x * view.right[0] + y * view.right[1] + z * view.right[2]) * scale, y: view.cy - (x * view.up[0] + y * view.up[1] + z * view.up[2]) * scale, depth, scale };
}

/** What is over the map (px from each side): the system is fitted in what is left. */
export type Insets = { top: number; right: number; bottom: number; left: number };

/** A map's size, for what goes over it. */
export type MapSize = 'wide' | 'medium' | 'small';
export const sizeOf = (w: number, h: number): MapSize => (w >= 860 && h >= 420 ? 'wide' : w >= 520 && h >= 300 ? 'medium' : 'small');

/** What is over a map: its list on the left, its card on the right, its buttons, its clock. */
export function insetsOf(size: MapSize, place: 'panel' | 'stage', full: boolean, picked: boolean, tall: boolean): Insets {
  if (place === 'panel' && !full) return { top: 14, right: 10, bottom: 34, left: 10 };
  if (size === 'wide') return { top: 46, right: picked ? 326 : 24, bottom: 62, left: 214 };
  if (size === 'medium') return { top: 42, right: picked ? 282 : 20, bottom: 54, left: 20 };
  return tall ? { top: 48, right: 12, bottom: 60, left: 12 } : { top: 34, right: 10, bottom: 40, left: 10 };
}

/** How high over the planets' plane the whole system looks best in a box: low in a wide one, nearly from above in a tall one. */
export const homePitch = (width: number, height: number) => clamp(0.42 + 0.95 * Math.max(0, 1.15 - width / Math.max(1, height)), 0.42, 1.25);

/** How far the camera stands to see the whole system in the room there is, and where its middle goes on the screen. */
export function homeView(layout: MapLayout, places: Vec3[], yaw: number, pitch: number, width: number, height: number, insets: Insets, truth = 0): { distance: number; center: { x: number; y: number } } {
  const points: Vec3[] = [];
  for (let k = 0; k < 48; k++) {
    const a = (k / 48) * 2 * Math.PI;
    points.push([layout.extent * 1.03 * Math.cos(a), layout.extent * 1.03 * Math.sin(a), 0]);
  }
  layout.items.forEach((it, i) => {
    // A star, with the light round it (in true scale, a far companion is far out of the picture: its planets are the system).
    if (it.body.star && length3(places[i]!) < 2.6 * layout.extent) {
      const [x, y, z] = places[i]!;
      const size = 1.3 * drawnSize(it, layout, truth);
      const [rx, ry] = [-Math.sin(yaw) * size, Math.cos(yaw) * size];
      points.push([x, y, z + size], [x, y, z - size], [x + rx, y + ry, z], [x - rx, y - ry, z]);
    }
    // An oval orbit, all of it.
    const orbit = it.body.orbit;
    if (it.parent >= 0 || !orbit || it.body.star || orbit.e < 0.1) return;
    for (let k = 0; k < 24; k++) {
      const at = orbitAt(orbit, (k / 24) * 2 * Math.PI);
      const r = drawnDistance(it, layout, length3(at), truth) / length3(at);
      points.push([at[0] * r, at[1] * r, at[2] * r]);
    }
  });
  const room = { w: Math.max(40, width - insets.left - insets.right), h: Math.max(40, height - insets.top - insets.bottom) };
  const boxAt = (distance: number) => {
    const view = viewOf({ target: [0, 0, 0], yaw, pitch, distance }, width, height, { x: 0, y: 0 });
    let [x0, x1, y0, y1] = [Infinity, -Infinity, Infinity, -Infinity];
    for (const p of points) {
      const at = project(view, p);
      if (at.depth <= distance * 0.02) return null;
      x0 = Math.min(x0, at.x);
      x1 = Math.max(x1, at.x);
      y0 = Math.min(y0, at.y);
      y1 = Math.max(y1, at.y);
    }
    return { x0, x1, y0, y1 };
  };
  let lo = layout.extent * 0.5;
  let hi = layout.extent * 60;
  for (let i = 0; i < 40; i++) {
    const mid = Math.sqrt(lo * hi);
    const b = boxAt(mid);
    if (b && b.x1 - b.x0 <= room.w && b.y1 - b.y0 <= room.h) hi = mid;
    else lo = mid;
  }
  const b = boxAt(hi)!;
  return { distance: hi, center: { x: insets.left + room.w / 2 - (b.x0 + b.x1) / 2, y: insets.top + room.h / 2 - (b.y0 + b.y1) / 2 } };
}

/** How far the camera stands to see a body with all that goes round it: as much of the room as it needs. */
export function focusDistance(it: MapItem, layout: MapLayout, truth: number, width: number, height: number, insets: Insets): number {
  const room = Math.max(60, Math.min(width - insets.left - insets.right, (height - insets.top - insets.bottom) * 1.25));
  const size = drawnSize(it, layout, truth);
  const cell = drawnCell(it, layout, truth);
  // Alone: a quarter of the room across its radius (a small dot of a moon, less: it stays small); with moons: all of them.
  const reach = it.body.star ? Math.max(size * 2.9, cell * 1.35) : cell > size * 1.4 ? Math.max(cell * 1.08, size * 2) : size * 2.1;
  return (reach * focal(height)) / (room / 2);
}

/** A body beside the one looked at: where from it, how big (scene units). */
export type Beside = { at: Vec3; radius: number; /** What it goes round: best seen behind it. */ home: boolean };

/**
 * The side to see a body from: most of its lit face showing, its star off to one side so its shape shows; nothing in
 * the way between; a moon's planet behind it. The nearest such side to `from`. `sun`: its star's direction from it.
 */
export function sideFor(from: { yaw: number; pitch: number }, sun: Vec3, distance: number, beside: readonly Beside[]): { yaw: number; pitch: number } {
  const far = length3(sun) || 1;
  const wanted = clamp(from.pitch, 0.18, 0.42);
  let best = { yaw: from.yaw, pitch: wanted };
  let most = -Infinity;
  for (const pitch of [wanted, 0.3, 0.12, 0.6, -0.2, 0.95]) {
    for (let k = 0; k < 48; k++) {
      const turn = turnBetween(0, (k / 48) * 2 * Math.PI);
      const yaw = from.yaw + turn;
      const back: Vec3 = [Math.cos(pitch) * Math.cos(yaw), Math.cos(pitch) * Math.sin(yaw), Math.sin(pitch)];
      const lit = (back[0] * sun[0] + back[1] * sun[1] + back[2] * sun[2]) / far;
      let score = 1 - 1.5 * Math.max(0, 0.38 - lit, lit - 0.86) - 0.1 * Math.abs(turn) - 0.35 * Math.abs(pitch - wanted);
      for (const b of beside) {
        const along = b.at[0] * back[0] + b.at[1] * back[1] + b.at[2] * back[2];
        const from = (t: number) => Math.hypot(b.at[0] - back[0] * t, b.at[1] - back[1] * t, b.at[2] - back[2] * t) / b.radius;
        // Between the eye and it, or round the eye itself: how near, in its radii.
        const clear = Math.min(from(clamp(along, 0, distance)) / 1.25, from(distance) / 1.7);
        if (clear < 1) score -= 5 * (1 - clear) + (clear < 0.82 ? 1 : 0);
        if (b.home && along < 0) score += 0.45 * clamp(1.6 - from(along) / 1.6, 0, 1);
      }
      if (score > most) {
        most = score;
        best = { yaw, pitch };
      }
    }
  }
  return best;
}

/** The shortest turn from `a` to `b`, radians. */
export const turnBetween = (a: number, b: number) => {
  const d = (b - a) % (2 * Math.PI);
  return d > Math.PI ? d - 2 * Math.PI : d < -Math.PI ? d + 2 * Math.PI : d;
};

/** A camera's way from one view to another. `offset`: from the new target to the old one, carried along as it fades. */
export type Flight = {
  from: { yaw: number; pitch: number; distance: number; cx: number; cy: number };
  to: { yaw: number; pitch: number; distance: number; cx: number; cy: number };
  offset: Vec3;
  start: number;
  ms: number;
};

export const FLIGHT_MS: [number, number] = [650, 1500];
const smoother = (t: number) => t * t * t * (t * (6 * t - 15) + 10);

/** How long a way takes: longer the farther it zooms. */
export const flightMs = (from: number, to: number) => clamp(650 + 190 * Math.abs(Math.log(to / from)), ...FLIGHT_MS);

/**
 * Where a camera on its way is at `now` (ms): nearing as it goes (by powers), its target slid as it nears, so what it
 * goes to never jumps on the screen; between two places far apart it draws back first to see both.
 */
export function flightAt(f: Flight, now: number): { yaw: number; pitch: number; distance: number; cx: number; cy: number; offset: Vec3; done: boolean } {
  const t = clamp((now - f.start) / Math.max(1, f.ms), 0, 1);
  const s = smoother(t);
  const a = f.from.distance;
  const b = f.to.distance;
  const distance = a * Math.pow(b / a, s);
  const far = length3(f.offset);
  const hop = clamp((far * 0.8) / Math.max(a, b) - 0.6, 0, 12);
  // What is left of the way: as much as is left of the nearing; on a way at one distance, of the time.
  const zoomed = Math.abs(Math.log(b / a)) > 0.7 ? (distance - b) / (a - b) : 1 - s;
  const left = clamp(zoomed, 0, 1);
  const mix = (x: number, y: number) => x + (y - x) * s;
  return {
    yaw: f.from.yaw + turnBetween(f.from.yaw, f.to.yaw) * s,
    pitch: mix(f.from.pitch, f.to.pitch),
    distance: distance * (1 + hop * 4 * s * (1 - s)),
    cx: mix(f.from.cx, f.to.cx),
    cy: mix(f.from.cy, f.to.cy),
    offset: [f.offset[0] * left, f.offset[1] * left, f.offset[2] * left],
    done: t >= 1,
  };
}

// ------------------------------------------------------------------------------------------ what shows, what is clicked

export type Shown = Point & {
  /** Its radius as drawn, px, and how much it shows (0 to 1: a moon too near its planet to tell apart doesn't). */
  r: number;
  show: number;
};

const smooth = (a: number, b: number, v: number) => {
  const t = clamp((v - a) / (b - a), 0, 1);
  return t * t * (3 - 2 * t);
};

/** Every body as it shows: where, how big (never under its least, a little more on a big screen), how much. */
export function shownBodies(layout: MapLayout, places: Vec3[], view: View, truth: number): Shown[] {
  const big = clamp(Math.min(view.width, view.height) / 480, 0.9, 1.45);
  // (True scale: smaller dots, its inner planets that much easier to tell apart.)
  const fine = 1 - 0.4 * truth;
  const apart: number[] = [];
  return layout.items.map((it, i) => {
    const at = project(view, places[i]!);
    let r = Math.max(it.least * big * fine, drawnSize(it, layout, truth) * at.scale);
    apart.push(1);
    if (it.parent >= 0) {
      // How far from its planet it is drawn, seen square on, as big as its planet would be there: apart from it, or not shown.
      const parent = layout.items[it.parent]!;
      const its = Math.max(parent.least * big * fine, drawnSize(parent, layout, truth) * at.scale);
      const orbit = drawnDistance(it, layout, it.body.orbit!.distance, truth) * at.scale;
      apart[i] = apart[it.parent]! * smooth(1.25, 1.58, orbit / its) * smooth(7, 14, orbit);
      r = Math.min(r, its * 0.6);
    }
    return { ...at, r, show: at.depth > 0 ? apart[i]! : 0 };
  });
}

/**
 * What stands in the way faded out, so the map never goes dark: a body the eye is in or right against; with a body
 * looked at (`focus`), what comes between the eye and it (a moon's planet, as the map's time runs).
 */
export function clearView(layout: MapLayout, shown: readonly Shown[], truth: number, focus: number): Shown[] {
  const at = shown[focus];
  return shown.map((s, i) => {
    if (i === focus || s.show <= 0 || s.depth <= 0) return s;
    const size = drawnSize(layout.items[i]!, layout, truth);
    let show = s.show * smooth(1.1, 1.6, s.depth / Math.max(1e-9, size));
    if (at && at.depth > 0 && s.depth < at.depth) show *= smooth(s.r + 0.15 * at.r, s.r + 1.25 * at.r + 4, Math.hypot(s.x - at.x, s.y - at.y));
    return show === s.show ? s : { ...s, show };
  });
}

/** Whether a body is behind another, its middle hidden. */
export const isHidden = (shown: readonly Shown[], index: number): boolean => {
  const at = shown[index]!;
  return shown.some((s, i) => i !== index && s.show > 0.5 && s.depth > 0 && s.depth < at.depth && Math.hypot(s.x - at.x, s.y - at.y) < s.r - 0.2 * at.r);
};

/** The body under the pointer (px), or -1: the one in front there, a small one's edge a little wider; else the nearest within `slack` px. */
export function bodyUnder(shown: readonly Shown[], x: number, y: number, slack: number): number {
  let best = -1;
  let least = slack;
  shown.forEach((s, i) => {
    if (s.show < 0.35 || s.depth <= 0) return;
    const d = Math.hypot(s.x - x, s.y - y) - s.r - (s.r < 9 ? slack * 0.45 : 0);
    const score = d < 0 ? -1 - 1 / (1 + s.depth) : d;
    if (score >= least || isHidden(shown, i)) return;
    least = score;
    best = i;
  });
  return best;
}

export type LabelBox = { x: number; y: number; r: number; w: number; h: number };
type Box = { x0: number; y0: number; x1: number; y1: number };

/**
 * Where each name goes so none covers another, nor a body (`discs`): `labels` by importance, the first placed first;
 * where it last was while that is free (`last`: no name hops about as the bodies move), under its body, else over it, to
 * its right, to its left (a big body's disc covered before none at all); null: no room for it.
 */
export function placeLabels(labels: readonly (LabelBox & { always?: boolean; last?: number | undefined })[], discs: readonly { x: number; y: number; r: number }[], width: number, height: number): ({ x: number; y: number; side: number } | null)[] {
  const taken: Box[] = [];
  const free = (b: Box) => !taken.some((t) => b.x0 < t.x1 && b.x1 > t.x0 && b.y0 < t.y1 && b.y1 > t.y0);
  const clear = (b: Box, big: number) => discs.every((d) => d.r > big || Math.hypot(d.x - clamp(d.x, b.x0, b.x1), d.y - clamp(d.y, b.y0, b.y1)) >= d.r);
  return labels.map((l) => {
    const gap = 4;
    const spots = [
      { x: l.x - l.w / 2, y: l.y + l.r + gap, side: 0 },
      { x: l.x - l.w / 2, y: l.y - l.r - gap - l.h, side: 1 },
      { x: l.x + l.r + gap + 2, y: l.y - l.h / 2, side: 2 },
      { x: l.x - l.r - gap - 2 - l.w, y: l.y - l.h / 2, side: 3 },
    ]
      .sort((a, b) => Number(b.side === l.last) - Number(a.side === l.last))
      .filter((s) => s.x >= 2 && s.y >= 2 && s.x + l.w <= width - 2 && s.y + l.h <= height - 2);
    const box = (s: { x: number; y: number }): Box => ({ x0: s.x, y0: s.y, x1: s.x + l.w, y1: s.y + l.h });
    const open = spots.filter((s) => free(box(s)));
    const at = open.find((s) => clear(box(s), Infinity)) ?? open.find((s) => clear(box(s), 30)) ?? (l.always ? (open[0] ?? spots[0] ?? { x: clamp(l.x - l.w / 2, 2, Math.max(2, width - l.w - 2)), y: clamp(l.y + l.r + gap, 2, Math.max(2, height - l.h - 2)), side: 0 }) : null);
    if (at) taken.push({ x0: at.x - 2, y0: at.y - 1, x1: at.x + l.w + 2, y1: at.y + l.h + 1 });
    return at;
  });
}

// ------------------------------------------------------------------------------------------ its clock

const SECOND = 1000;
const HOUR = 3_600_000;
const DAY = 24 * HOUR;
/** How fast the map's time can run, real time a second (1: live; 0: stopped), each way. */
const PACES = [60 * SECOND, 600 * SECOND, HOUR, 6 * HOUR, DAY, 10 * DAY, 100 * DAY, 365.25 * DAY].map((ms) => ms / SECOND);

/** The speeds a system's map offers: backwards, stopped, live, forwards, up to its slowest planet going round in some seconds. */
export function speedsOf(layout: MapLayout): number[] {
  const slowest = Math.max(1, ...layout.items.filter((it) => it.body.role === 'planet').map((it) => it.body.orbit!.hours));
  const most = (slowest * HOUR) / 4000;
  const up = PACES.filter((p, i) => i < 3 || p <= most);
  return [...up.map((p) => -p).reverse(), 0, 1, ...up];
}

/** A length of time in words, two parts at most: "3 h 20 min", "2 days 4 h", "5 weeks", "2.3 years". */
export function span(ms: number): string {
  const m = Math.round(Math.abs(ms) / 60_000);
  if (m < 1) return 'under a minute';
  if (m < 60) return `${m} min`;
  const h = Math.floor(m / 60);
  if (h < 24) return m % 60 ? `${h} h ${m % 60} min` : `${h} h`;
  const days = Math.floor(h / 24);
  if (days < 10) return h % 24 ? `${days} day${days > 1 ? 's' : ''} ${h % 24} h` : `${days} day${days > 1 ? 's' : ''}`;
  if (days < 90) return `${days} days`;
  if (days < 730) return `${Math.round(days / 30.44)} months`;
  return `${(days / 365.25).toFixed(days < 3652 ? 1 : 0)} years`;
}

/** What the map's clock shows: live, or how far from now. */
export function momentWords(offset: number): string {
  if (Math.abs(offset) < 30_000) return 'Now';
  return offset > 0 ? `In ${span(offset)}` : `${span(offset)} ago`;
}

/** A speed in words: "Live", "Stopped", "1 h a second", "back 1 day a second". */
export function speedWords(speed: number): string {
  if (speed === 1) return 'Live';
  if (speed === 0) return 'Stopped';
  const s = Math.abs(speed);
  const [n, unit] = s < 3600 ? [s / 60, 'min'] : s < 86_400 ? [s / 3600, 'h'] : s < 365 * 86_400 ? [s / 86_400, s / 86_400 === 1 ? 'day' : 'days'] : [1, 'year'];
  return `${speed < 0 ? 'Back ' : ''}${n} ${unit} a second`;
}

/** The order the arrow keys and the list go through: what goes round the same thing. */
export function siblings(layout: MapLayout, index: number): number[] {
  const parent = layout.items[index]?.parent ?? -1;
  return layout.items.map((_, i) => i).filter((i) => layout.items[i]!.parent === parent);
}

export const mixRgb = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });
