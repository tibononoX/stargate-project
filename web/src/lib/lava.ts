// A lava world's molten rock on the ground (the owner's request of 2026-12-05): channels and lakes laid out on the
// ground in metres and seen in perspective from eye height, so they wind, narrow and flatten with distance as real
// ones do. A channel runs between the levees it built (cooled lava heaped along its banks), cooler and crusted at its
// edges, hottest in its core, plates of crust riding it; a lake is black crust broken into plates with glowing seams
// between them, an incandescent margin where the crust tears at the shore, a fountain or two, its light in the air.
// Nothing stands in either: stones and boulders ask `onLava` where they may go.
import { seededRandom } from '@stargate/shared';
import { ridgeAt } from './landscape.ts';
import { circle, ellipse, f } from './shapes.ts';
import { groundEdge, horizonOf, LAND_FOCAL } from './terrain.ts';
import type { Paint, Shape } from './scene.ts';

/** How the ground is seen: the screen's x straight ahead, the horizon's y, the focal length (px) and the eye's height (m). */
export type GroundView = { cx: number; horizon: number; focal: number; eye: number };
/** A point on the ground: `x` across (m, to the right), `z` ahead of the eye (m). */
export type Spot = { x: number; z: number };

export type Channel = { points: Spot[]; widths: number[]; headings: number[]; core: number[]; rough: [number[], number[]] };
export type Lake = { x: number; z: number; rx: number; rz: number; shore: number[] };
export type LavaField = { view: GroundView; channels: Channel[]; lakes: Lake[] };

/** The levees' outer edge, in half widths of their channel. */
export const LEVEE = 1.5;
/** A lake's ledge of cooled lava round it, in its radii. */
const LEDGE = 1.2;
const SHORE = 48;
const TAU = Math.PI * 2;
/** A person's eyes above the ground, m (mount.ts VIEW.eye). */
const EYE = 1.7;

export const toScreen = (v: GroundView, p: Spot): [number, number] => {
  const z = Math.max(0.2, p.z);
  return [v.cx + (v.focal * p.x) / z, v.horizon + (v.focal * v.eye) / z];
};

/** The ground under a point of the screen, or null above the horizon. */
export function toGround(v: GroundView, sx: number, sy: number): Spot | null {
  if (sy <= v.horizon + 0.5) return null;
  const z = (v.focal * v.eye) / (sy - v.horizon);
  return { x: ((sx - v.cx) * z) / v.focal, z };
}

/** A closed path through screen points, turned clockwise as every shape merged into one path is (shapes.ts). */
function ring(points: [number, number][]): string {
  let area = 0;
  for (let i = 0; i < points.length; i++) {
    const [x0, y0] = points[i]!;
    const [x1, y1] = points[(i + 1) % points.length]!;
    area += x0 * y1 - x1 * y0;
  }
  const pts = area < 0 ? [...points].reverse() : points;
  return `M${pts.map(([x, y]) => `${f(x)},${f(y)}`).join('L')}Z`;
}

/** A rough bank: a smooth wobble between about -1 and 1 along `n` points. */
function wobble(n: number, random: () => number): number[] {
  const raw = Array.from({ length: n + 4 }, () => random() * 2 - 1);
  return Array.from({ length: n }, (_, i) => ((raw[i]! + 2 * raw[i + 1]! + 3 * raw[i + 2]! + 2 * raw[i + 3]! + raw[i + 4]!) / 9) * 1.8);
}

/**
 * A channel from `start`, `heading` radians off straight at the eye (positive: to the right), `width` m wide,
 * winding in bends some ten widths long, its steps shorter nearer the eye (as many on screen near as far), until
 * `done` says it has left the view.
 */
export function channel(start: Spot, heading: number, width: number, random: () => number, done: (p: Spot) => boolean): Channel {
  const [p1, p2, p3] = [random() * TAU, random() * TAU, random() * TAU];
  const bend = (9 + random() * 6) * width;
  const swing = 0.22 + random() * 0.28;
  const points: Spot[] = [];
  const widths: number[] = [];
  const headings: number[] = [];
  const core: number[] = [];
  let { x, z } = start;
  let s = 0;
  for (let i = 0; i < 360; i++) {
    const phase = (TAU * s) / bend + p1;
    const h = Math.max(-1.3, Math.min(1.3, heading + swing * Math.sin(phase) + 0.1 * Math.sin(phase * 2.7 + p2)));
    points.push({ x, z });
    headings.push(h);
    widths.push(width * (1 + 0.2 * Math.sin((TAU * s) / (bend * 0.55) + p3)));
    // The fastest, hottest lava swings to the outside of each bend.
    core.push(-0.28 * Math.cos(phase));
    if (i > 1 && done({ x, z })) break;
    const ds = Math.max(0.04, 0.028 * z);
    x += Math.sin(h) * ds;
    z -= Math.cos(h) * ds;
    s += ds;
  }
  return { points, widths, headings, core, rough: [wobble(points.length, random), wobble(points.length, random)] };
}

/** A point `o` half widths across a channel at its `i`th point (positive: to the heading's right). */
function across(c: Channel, i: number, o: number): Spot {
  const p = c.points[i]!;
  const h = c.headings[i]!;
  const half = c.widths[i]! / 2;
  return { x: p.x + Math.cos(h) * half * o, z: p.z + Math.sin(h) * half * o };
}

/** The strip of a channel between `from` and `to` half widths across it, point by point. */
function band(v: GroundView, c: Channel, from: (i: number) => number, to: (i: number) => number): string {
  const a = c.points.map((_, i) => toScreen(v, across(c, i, from(i))));
  const b = c.points.map((_, i) => toScreen(v, across(c, i, to(i))));
  return ring([...a, ...b.reverse()]);
}

/** A lake's shore wobbling round its oval: its radius at each of SHORE angles, in its radii. */
function shore(random: () => number): number[] {
  const q = [random(), random(), random(), random()].map((r) => r * TAU);
  return Array.from({ length: SHORE }, (_, i) => {
    const a = (i / SHORE) * TAU;
    return 1 + 0.1 * Math.sin(2 * a + q[0]!) + 0.06 * Math.sin(3 * a + q[1]!) + 0.035 * Math.sin(5 * a + q[2]!) + 0.02 * Math.sin(8 * a + q[3]!);
  });
}

const shoreAt = (l: Lake, a: number) => l.shore[((Math.round((a / TAU) * SHORE) % SHORE) + SHORE) % SHORE]!;

/** A lake's outline `scale` times its shore, roughened by `rough` (a wobble round it) if given. */
function shoreline(v: GroundView, l: Lake, scale: number, rough?: number[]): string {
  return ring(
    l.shore.map((r, i) => {
      const a = (i / SHORE) * TAU;
      const k = r * scale + (rough ? rough[i]! * 0.05 : 0);
      return toScreen(v, { x: l.x + Math.cos(a) * l.rx * k, z: l.z + Math.sin(a) * l.rz * k });
    }),
  );
}

type P2 = [number, number];

/** The part of `poly` on the near side of the line through `m` square to `n` (where (p - m)·n <= 0). */
function clipHalf(poly: P2[], m: P2, n: P2): P2[] {
  const out: P2[] = [];
  for (let i = 0; i < poly.length; i++) {
    const a = poly[i]!;
    const b = poly[(i + 1) % poly.length]!;
    const da = (a[0] - m[0]) * n[0] + (a[1] - m[1]) * n[1];
    const db = (b[0] - m[0]) * n[0] + (b[1] - m[1]) * n[1];
    if (da <= 0) out.push(a);
    if (da <= 0 !== db <= 0) {
      const t = da / (da - db);
      out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
    }
  }
  return out;
}

/**
 * Crust as it breaks: the Voronoi cells of `sites` inside `box` ([x0, y0, x1, y1], in metres), each shrunk
 * towards its middle by a part of itself (`keep`: 0.86 to 0.94) to open the glowing crack round it.
 */
function plates(sites: P2[], box: [number, number, number, number], reach: number, random: () => number): P2[][] {
  const out: P2[][] = [];
  for (const site of sites) {
    let poly: P2[] = [[box[0], box[1]], [box[2], box[1]], [box[2], box[3]], [box[0], box[3]]];
    for (const other of sites) {
      if (other === site || Math.abs(other[0] - site[0]) > reach || Math.abs(other[1] - site[1]) > reach) continue;
      poly = clipHalf(poly, [(site[0] + other[0]) / 2, (site[1] + other[1]) / 2], [other[0] - site[0], other[1] - site[1]]);
      if (poly.length < 3) break;
    }
    if (poly.length < 3) continue;
    const cx = poly.reduce((sum, p) => sum + p[0], 0) / poly.length;
    const cy = poly.reduce((sum, p) => sum + p[1], 0) / poly.length;
    const keep = 0.86 + random() * 0.08;
    out.push(poly.map(([x, y]) => [cx + (x - cx) * keep, cy + (y - cy) * keep]));
  }
  return out;
}

/** Where along a channel, `s` m down it and `o` half widths across: between its points. */
function alongChannel(c: Channel, lengths: number[], s: number, o: number): Spot {
  let lo = 0;
  let hi = lengths.length - 1;
  while (hi - lo > 1) {
    const mid = (lo + hi) >> 1;
    if (lengths[mid]! <= s) lo = mid;
    else hi = mid;
  }
  const t = Math.max(0, Math.min(1, (s - lengths[lo]!) / (lengths[hi]! - lengths[lo]! || 1)));
  const a = across(c, lo, o);
  const b = across(c, hi, o);
  return { x: a.x + (b.x - a.x) * t, z: a.z + (b.z - a.z) * t };
}

/**
 * Plates of crust riding a channel: broken where the flow shears it, crusted over near the banks, where it
 * cools, and more and more of it downstream; rafts of it on the hot core.
 */
function channelPlates(v: GroundView, c: Channel, random: () => number): string[] {
  const lengths = [0];
  for (let i = 1; i < c.points.length; i++) lengths.push(lengths[i - 1]! + Math.hypot(c.points[i]!.x - c.points[i - 1]!.x, c.points[i]!.z - c.points[i - 1]!.z));
  const length = lengths[lengths.length - 1]!;
  const mean = c.widths.reduce((sum, w) => sum + w, 0) / c.widths.length;
  const half = mean / 2;
  const sites: P2[] = [];
  // About three plates across, longer than wide (the flow stretches them).
  let s = random() * mean * 0.3;
  while (s < length) {
    const step = mean * (0.3 + random() * 0.15);
    const lanes = 3 + Math.floor(random() * 2);
    for (let j = 0; j < lanes; j++) sites.push([s + (random() - 0.5) * step * 0.8, (-0.92 + (1.84 * (j + 0.2 + random() * 0.6)) / lanes) * half]);
    s += step;
  }
  sites.sort((a, b) => a[0] - b[0]);
  const out: string[] = [];
  for (const cell of plates(sites, [0, -0.93 * half, length, 0.93 * half], mean * 1.4, random)) {
    const mu = cell.reduce((sum, p) => sum + p[0], 0) / cell.length;
    const mo = Math.abs(cell.reduce((sum, p) => sum + p[1], 0) / cell.length) / half;
    const downstream = mu / (length || 1);
    if (random() > (mo > 0.45 ? 0.7 + 0.25 * downstream : 0.12 + 0.35 * downstream)) continue;
    out.push(ring(cell.map(([u, a]) => toScreen(v, alongChannel(c, lengths, u, a / half)))));
  }
  return out;
}

/**
 * A lake's crust: black plates as it breaks, glowing seams between them, none at its margin, where the crust
 * tears at the shore and the lava shows bright and ragged.
 */
function lakePlates(v: GroundView, l: Lake, random: () => number): string[] {
  // Plates a third of the lake's narrower radius or so, never under a few pixels on the screen.
  const cell = Math.max((5 * l.z) / v.focal, Math.min(l.rx, l.rz) * (0.26 + random() * 0.1));
  const sites: P2[] = [];
  for (let z = -1.15 * l.rz; z < 1.15 * l.rz; z += cell) {
    for (let x = -1.15 * l.rx; x < 1.15 * l.rx; x += cell) sites.push([x + (random() - 0.5) * cell * 0.9, z + (random() - 0.5) * cell * 0.9]);
  }
  const inside = ([x, z]: P2) => {
    const u = x / l.rx;
    const w = z / l.rz;
    return Math.hypot(u, w) < 0.92 * shoreAt(l, Math.atan2(w, u));
  };
  return plates(sites, [-1.2 * l.rx, -1.2 * l.rz, 1.2 * l.rx, 1.2 * l.rz], cell * 2.5, random)
    .filter((cell) => cell.every(inside))
    .map((cell) => ring(cell.map(([x, z]) => toScreen(v, { x: l.x + x, z: l.z + z }))));
}

/** How far a point is from a stretch of a channel's centre line, m. */
function toSegment(p: Spot, a: Spot, b: Spot): number {
  const dx = b.x - a.x;
  const dz = b.z - a.z;
  const t = Math.max(0, Math.min(1, ((p.x - a.x) * dx + (p.z - a.z) * dz) / (dx * dx + dz * dz || 1)));
  return Math.hypot(p.x - a.x - t * dx, p.z - a.z - t * dz);
}

/**
 * Whether the screen point `x, y` lies in the lava, its levees or a lake's ledge, or within `margin` px of them
 * (the half width of what would stand there): where nothing may stand.
 */
export function onLava(field: LavaField | null, x: number, y: number, margin = 0): boolean {
  if (!field || (field.channels.length === 0 && field.lakes.length === 0)) return false;
  const g = toGround(field.view, x, y);
  if (!g) return false;
  const m = (margin * g.z) / field.view.focal;
  for (const c of field.channels) {
    for (let i = 1; i < c.points.length; i++) {
      if (toSegment(g, c.points[i - 1]!, c.points[i]!) < (c.widths[i]! / 2) * (LEVEE + 0.35) + m) return true;
    }
  }
  for (const l of field.lakes) {
    const u = (g.x - l.x) / (l.rx * (LEDGE + 0.15) + m);
    const w = (g.z - l.z) / (l.rz * (LEDGE + 0.15) + m);
    if (u * u + w * w < 1) return true;
  }
  return false;
}

/**
 * Where lava lies on a stretch of ground seen through `view`: lakes first, then channels (some flowing out of a
 * lake's near shore, the others coming over the ground's top edge `top(x)`), none crossing another, none where
 * `out` says nothing may be (the way from the gate), each partly on the screen (`visible` px wide, `bottom`).
 */
export function layLava(o: {
  view: GroundView;
  random: () => number;
  top: (x: number) => number;
  visible: number;
  bottom: number;
  lakes: number;
  lakeSize: [number, number];
  channels: number;
  width: [number, number];
  /** Where on the ground lakes lie, between the top edge (0) and the bottom (1). */
  lakeBand?: [number, number];
  out?: (x: number, y: number) => boolean;
  /** How far off straight at the eye a channel sets out, radians, either way; `outward`: only away from the
   * middle of the screen (and a little towards it), as beside a gate whose way stays clear. */
  turn?: number;
  outward?: boolean;
}): LavaField {
  const { view, random, top, visible, bottom } = o;
  const out = o.out ?? (() => false);
  const between = ([a, b]: [number, number]) => a + random() * (b - a);
  const lakes: Lake[] = [];
  const channels: Channel[] = [];
  const [bandFrom, bandTo] = o.lakeBand ?? [0.05, 0.4];
  for (let n = 0; n < o.lakes; n++) {
    for (let attempt = 0; attempt < 14; attempt++) {
      const sx = visible * (0.06 + random() * 0.88);
      const y0 = top(sx);
      const sy = y0 + (bottom - y0) * between([bandFrom, bandTo]);
      const g = toGround(view, sx, sy);
      const rx = between(o.lakeSize);
      const lake: Lake = { x: g?.x ?? 0, z: g?.z ?? 0, rx, rz: rx * between([0.45, 0.8]), shore: shore(random) };
      if (!g) continue;
      // Its ledge all below the ground's edge, clear of the gate's way, mostly on the screen, apart from the others.
      const rim = lake.shore.map((r, i) => {
        const a = (i / SHORE) * TAU;
        return toScreen(view, { x: lake.x + Math.cos(a) * lake.rx * r * (LEDGE + 0.1), z: lake.z + Math.sin(a) * lake.rz * r * (LEDGE + 0.1) });
      });
      if (rim.some(([x, y]) => y < top(x) + 2 || out(x, y))) continue;
      if (rim.filter(([x]) => x >= 0 && x <= visible).length < SHORE * 0.6) continue;
      if (lakes.some((m) => Math.hypot((m.x - lake.x) / (m.rx + lake.rx), (m.z - lake.z) / (m.rz + lake.rz)) < 1.6)) continue;
      lakes.push(lake);
      break;
    }
  }
  const leaves = (p: Spot) => {
    const [x, y] = toScreen(view, p);
    return y > bottom + 30 || x < -0.3 * visible || x > 1.3 * visible || p.z < 0.6;
  };
  const sources = lakes.filter(() => random() < 0.6);
  for (let n = 0; n < o.channels + sources.length; n++) {
    const from = sources[n];
    for (let attempt = 0; attempt < 12; attempt++) {
      const width = between(o.width);
      let start: Spot | null;
      let heading: number;
      const turn = o.turn ?? 0.7;
      const set = (side: number) => (o.outward ? side * (random() * 1.25 - 0.25) * turn : (random() * 2 - 1) * turn);
      if (from) {
        // Out of a lake, from its near shore.
        const a = -Math.PI / 2 + (random() - 0.5) * 1.2;
        start = { x: from.x + Math.cos(a) * from.rx * shoreAt(from, a) * 0.9, z: from.z + Math.sin(a) * from.rz * shoreAt(from, a) * 0.9 };
        heading = set(Math.sign(start.x) || 1);
      } else {
        // Over the ground's top edge, from beyond it.
        const sx = visible * (-0.1 + random() * 1.2);
        start = toGround(view, sx, top(sx) + 1);
        if (start) start = { x: start.x, z: start.z * 1.03 };
        heading = set(Math.sign(start?.x ?? 1) || 1);
      }
      if (!start) continue;
      const c = channel(start, heading, width, random, leaves);
      // Not over the ground's edge, nor where nothing may be (with its levees), nor across a lake or another channel.
      const edges = c.points.flatMap((_, i) => (i % 2 ? [] : [toScreen(view, across(c, i, -LEVEE - 0.3)), toScreen(view, across(c, i, LEVEE + 0.3))]));
      if (edges.some(([x, y]) => out(x, y))) continue;
      if (c.points.some((p, i) => i > 2 && toScreen(view, p)[1] < top(toScreen(view, p)[0]) - 1)) continue;
      const seen = c.points.filter((p) => {
        const [x, y] = toScreen(view, p);
        return x > 0 && x < visible && y < bottom;
      }).length;
      if (seen < 6) continue;
      const wet = (p: Spot, w: number) =>
        lakes.some((l) => l !== from && Math.hypot((p.x - l.x) / (l.rx * LEDGE + w), (p.z - l.z) / (l.rz * LEDGE + w)) < 1) ||
        channels.some((d) => d.points.some((q, j) => Math.hypot(p.x - q.x, p.z - q.z) < ((d.widths[j]! + w * 2) / 2) * LEVEE * 1.3 + 0.3));
      if (c.points.some((p, i) => i % 2 === 0 && wet(p, c.widths[i]! / 2))) continue;
      channels.push(c);
      break;
    }
  }
  return { view, channels, lakes };
}

/**
 * The lava on the ground beyond the near ground (scene.ts draws it; mount.ts keeps the boulders behind the gate off
 * it): from the seed and the screen alone, so both find the same.
 */
export function groundLava(seed: number, width: number, height: number, viewportWidth: number): LavaField {
  const k = viewportWidth > 650 ? 1 : viewportWidth / 638;
  const visible = Math.min(width, viewportWidth);
  const front = groundEdge(seed, viewportWidth);
  const top = (x: number) => (ridgeAt(front, (x / width) * 100) / 100) * height;
  const random = seededRandom(seed, 44);
  return layLava({
    view: { cx: visible / 2, horizon: horizonOf(seed, height, viewportWidth), focal: LAND_FOCAL * k, eye: EYE },
    random,
    top,
    visible,
    bottom: height,
    lakes: random() < 0.75 ? (random() < 0.3 ? 2 : 1) : 0,
    lakeSize: [2.5, 5.5],
    channels: 2 + Math.floor(random() * 3),
    width: [0.5, 1.3],
    lakeBand: [0.03, 0.3],
  });
}

/**
 * The shapes of a field of lava, each layer one path for all of it: the light it casts on the ground round it
 * (at night), the levees and lake ledges in `bank`, the banks' inner walls lit red, the molten surface, its
 * cooler, darker edges, its hot core and the seams of the lakes (pulsing), the crust in `crust`, fountains and
 * their spatter, and each lake's light in the air. `clip`: the ground's outline, nothing past its edge.
 */
export function lavaShapes(field: LavaField, o: { crust: Paint; bank: Paint; random: () => number; clip?: string }): Shape[] {
  const v = field.view;
  const { crust, bank, random, clip } = o;
  const cs = field.channels;
  const ls = field.lakes;
  const fountains: string[] = [];
  const spatter: string[] = [];
  const air: string[] = [];
  for (const l of ls) {
    const [lx, ly] = toScreen(v, l);
    const span = (v.focal * l.rx) / l.z;
    air.push(ellipse(lx, ly - span * 0.12, span * 1.1, span * 0.32));
    for (let i = 0; i < 1 + Math.floor(random() * 2); i++) {
      const a = random() * TAU;
      const r = random() * 0.5;
      const p = { x: l.x + Math.cos(a) * l.rx * r, z: l.z + Math.sin(a) * l.rz * r };
      const [sx, sy] = toScreen(v, p);
      const size = (v.focal * l.rx * (0.08 + random() * 0.07)) / p.z;
      fountains.push(ellipse(sx, sy, size, Math.max(0.6, size * (v.eye / p.z) * 1.3)));
      for (let j = 0; j < 7; j++) spatter.push(circle(sx + (random() - 0.5) * size * 1.4, sy - random() * size * 1.5, Math.max(0.5, size * (0.04 + random() * 0.05))));
    }
  }
  const lakeRough = ls.map(() => wobble(SHORE, random));
  const crusts = [...cs.flatMap((c) => channelPlates(v, c, random)), ...ls.flatMap((l) => lakePlates(v, l, random))];
  const layers: Shape[] = [
    // Its light on the ground round it, fading out in faint steps.
    ...[3.4, 2.8, 2.3, 1.9].map((r, n): Shape => ({ d: [...cs.map((c) => band(v, c, () => -r, () => r)), ...ls.map((l) => shoreline(v, l, 1 + (r - 1) * 0.55))].join(''), fill: 'lava', opacity: 0.05 + 0.01 * n, night: true, clip })),
    {
      d: [...cs.map((c) => band(v, c, (i) => -LEVEE - 0.3 * c.rough[0][i]!, (i) => LEVEE + 0.3 * c.rough[1][i]!)), ...ls.map((l, n) => shoreline(v, l, LEDGE, lakeRough[n]))].join(''),
      fill: bank,
      clip,
    },
    { d: [...cs.map((c) => band(v, c, (i) => -1.14 - 0.06 * c.rough[0][i]!, (i) => 1.14 + 0.06 * c.rough[1][i]!)), ...ls.map((l) => shoreline(v, l, 1.05))].join(''), fill: 'lava', opacity: 0.45, clip },
    { d: [...cs.map((c) => band(v, c, (i) => -1 - 0.05 * c.rough[0][i]!, (i) => 1 + 0.05 * c.rough[1][i]!)), ...ls.map((l) => shoreline(v, l, 1))].join(''), fill: 'lava', clip },
    { d: cs.flatMap((c) => [band(v, c, () => -1, (i) => -0.45 - 0.12 * c.rough[1][i]!), band(v, c, (i) => 0.45 + 0.12 * c.rough[0][i]!, () => 1)]).join(''), fill: crust, opacity: 0.4, clip },
    { d: [...cs.map((c) => band(v, c, (i) => c.core[i]! - 0.28, (i) => c.core[i]! + 0.28)), ...ls.map((l) => shoreline(v, l, 0.97))].join(''), fill: 'ember', opacity: 0.7, className: 'scene-pulse', clip },
    // Two crusts: the older, greyer plates and the fresh black ones.
    { d: crusts.filter((_, i) => i % 3 === 0).join(''), fill: bank, opacity: 0.95, clip },
    { d: crusts.filter((_, i) => i % 3 !== 0).join(''), fill: crust, opacity: 0.95, clip },
    { d: [...fountains, ...spatter].join(''), fill: 'ember', className: 'scene-pulse' },
    { d: air.join(''), fill: 'lava', halo: true, opacity: 0.35, night: true },
  ];
  return layers.filter((s) => s.d.length > 0);
}
