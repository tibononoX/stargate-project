// The wormhole's tube as one travels in it (the owner's request, 2026-12-12; docs/WORMHOLE_PLAN.md): its middle line is the way the address draws through
// the galaxy (lib/galaxy/system.ts `wormholeWay`, the white line of the galaxy explorer). **It makes every turn of that way**, in their order and to their side, each as wide
// as the tube bears, and what runs straight between them is drawn shorter (2026-12-13, the owner: "make it follow the curve better, even if the trip takes longer". Before, the
// whole way was eased until its sharpest corner was wide enough: of Dakara's 2,754 degrees of turns, 112 were left). So the more a way winds, the longer its tube; the longest
// are eased, as little as it takes, their small zigzags first. Then a small sway of its own, as in the show's. Lengths here are in the tube's own radii. Pure.
import type { Vec3 } from '../galaxy/system.ts';

/** Heights over the galaxy's disc drawn that many times as high, as the explorer does at first (view.ts `stretch`): the disc is so thin that a way would only turn left and right. */
export const HEIGHTS = 5;
/** Places the way is read at, evenly along it; places kept along the tube. */
const READ = 512;
export const PLACES = 1024;
/** The way is told by its points, straight from one to the next: their corners eased away over so many places, whatever the tube bears (they are no bends of its). */
const CORNERS = 3;

/** What the tube bears, its own radii: its tightest bend's radius; how long what runs straight is, in all; how long it may be. */
export type Bears = { tightest: number; runs: number; most: number };
/** The tube's middle line, evenly from the gate left to the one dialled, its whole length 1: where it is, which way it goes, its two sides (no twist between them). */
export type Tunnel = {
  readonly at: Float32Array;
  readonly goes: Float32Array;
  readonly side: Float32Array;
  readonly over: Float32Array;
  /** Where on the way through the galaxy each of its places is (heights as drawn). */
  readonly on: Float32Array;
  /** How long it is, radii, for no bend of it to be tighter than it bears. */
  readonly long: number;
  /** The sharpest bend's radius, as a share of its length (Infinity: straight). */
  readonly sharpest: number;
  /** How much it turns in all, radians. */
  readonly turns: number;
};

/** A line's points set evenly along it, `n` + 1 of them, 3 numbers each. */
function even(points: Float64Array, n: number): { line: Float64Array; long: number } {
  const many = points.length / 3;
  const far = new Float64Array(many);
  for (let i = 1; i < many; i++) far[i] = far[i - 1]! + Math.hypot(points[3 * i]! - points[3 * i - 3]!, points[3 * i + 1]! - points[3 * i - 2]!, points[3 * i + 2]! - points[3 * i - 1]!);
  const long = far[many - 1]!;
  const line = new Float64Array(3 * (n + 1));
  for (let k = 0, i = 1; k <= n; k++) {
    const d = (k / n) * long;
    while (i < many - 1 && far[i]! < d) i++;
    const f = (d - far[i - 1]!) / (far[i]! - far[i - 1]! || 1);
    for (let j = 0; j < 3; j++) line[3 * k + j] = points[3 * i - 3 + j]! + (points[3 * i + j]! - points[3 * i - 3 + j]!) * f;
  }
  return { line, long };
}

/** Half a turn's sines, `READ` of them, and the other half's: a wave's at each place. */
const SINES = Float64Array.from({ length: 2 * READ }, (_, i) => Math.sin((Math.PI * i) / READ));
/**
 * What an even line is off from the straight way between its two ends, as waves that are nothing at either (its sine transform): one wave over its whole
 * length, then two, and so on; 3 numbers each.
 */
function wavesOf(line: Float64Array): Float64Array {
  const n = READ;
  const off = new Float64Array(3 * n);
  for (let i = 1; i < n; i++) for (let j = 0; j < 3; j++) off[3 * i + j] = line[3 * i + j]! - (line[j]! + (line[3 * n + j]! - line[j]!) * (i / n));
  const out = new Float64Array(3 * n);
  for (let k = 1; k < n; k++) {
    let [x, y, z] = [0, 0, 0];
    for (let i = 1; i < n; i++) {
      const s = SINES[(i * k) % (2 * n)]!;
      x += s * off[3 * i]!;
      y += s * off[3 * i + 1]!;
      z += s * off[3 * i + 2]!;
    }
    out.set([(2 * x) / n, (2 * y) / n, (2 * z) / n], 3 * k);
  }
  return out;
}
/** The line eased over so many of its places each way, its two ends where they are: its long waves stay, the shorter ones go (as a bell's easing has them). */
function eased(line: Float64Array, waves: Float64Array, wide: number): Float64Array {
  const n = READ;
  const out = new Float64Array(line.length);
  for (let i = 0; i <= n; i++) for (let j = 0; j < 3; j++) out[3 * i + j] = line[j]! + (line[3 * n + j]! - line[j]!) * (i / n);
  for (let k = 1; k < n; k++) {
    const stays = Math.exp(-0.5 * ((Math.PI * k * wide) / n) ** 2);
    if (stays < 1e-5) break;
    const [x, y, z] = [stays * waves[3 * k]!, stays * waves[3 * k + 1]!, stays * waves[3 * k + 2]!];
    for (let i = 1; i < n; i++) {
      const s = SINES[(i * k) % (2 * n)]!;
      out[3 * i] = out[3 * i]! + s * x;
      out[3 * i + 1] = out[3 * i + 1]! + s * y;
      out[3 * i + 2] = out[3 * i + 2]! + s * z;
    }
  }
  return out;
}

/** How sharply an even line bends at its sharpest (radians over its whole length), and how much it turns in all. */
function bends(line: Float64Array | Float32Array): { sharpest: number; turns: number } {
  const n = line.length / 3 - 1;
  let [sharpest, turns] = [0, 0];
  let was: Vec3 | null = null;
  for (let i = 1; i <= n; i++) {
    const way = unit([line[3 * i]! - line[3 * i - 3]!, line[3 * i + 1]! - line[3 * i - 2]!, line[3 * i + 2]! - line[3 * i - 1]!]);
    if (was) {
      const turn = between(way, was);
      sharpest = Math.max(sharpest, turn * n);
      turns += turn;
    }
    was = way;
  }
  return { sharpest, turns };
}
const between = (a: Vec3, b: Vec3) => 2 * Math.asin(Math.min(1, Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]) / 2));

/** The tube along that way through the galaxy, every turn of it made; a way that would take too long eased first, as little as it takes. */
export function tunnelOf(way: readonly Vec3[], { tightest, runs, most }: Bears): Tunnel {
  const points = new Float64Array(3 * way.length);
  way.forEach((p, i) => points.set([p[0], p[1], p[2] * HEIGHTS], 3 * i));
  const { line } = even(points, READ);
  const waves = wavesOf(line);
  const asLine = (wide: number) => even(eased(line, waves, wide), READ).line;
  const straight = Math.min(runs, most);
  const fits = (l: Float64Array) => straight + tightest * bends(l).turns <= most;
  let on = asLine(CORNERS);
  if (!fits(on)) {
    let [lo, hi] = [CORNERS, 2 * CORNERS];
    while (hi < READ && !fits(asLine(hi))) [lo, hi] = [hi, hi * 2];
    for (let i = 0; i < 8; i++) {
      const mid = (lo + hi) / 2;
      if (fits(asLine(mid))) hi = mid;
      else lo = mid;
    }
    on = asLine(hi);
  }
  return laid(on, tightest, straight);
}

/** The tube that makes each turn of an even line no tighter than that, in their order and to their side: so much of it for each, the more the more it turns; `runs` shared out along it all. */
function laid(line: Float64Array, tightest: number, runs: number): Tunnel {
  const n = line.length / 3 - 1;
  const ways = Array.from({ length: n }, (_, i) => unit([line[3 * i + 3]! - line[3 * i]!, line[3 * i + 4]! - line[3 * i + 1]!, line[3 * i + 5]! - line[3 * i + 2]!]));
  // How far along the tube each of those ways is taken, radii.
  const taken = new Float64Array(n);
  for (let i = 1; i < n; i++) taken[i] = taken[i - 1]! + runs / (n - 1) + tightest * between(ways[i]!, ways[i - 1]!);
  const long = taken[n - 1]!;
  const [at, goes, side, over, on] = [0, 1, 2, 3, 4].map(() => new Float32Array(3 * (PLACES + 1))) as [Float32Array, Float32Array, Float32Array, Float32Array, Float32Array];
  const place = [0, 0, 0];
  let was: Vec3 | null = null;
  for (let k = 0, i = 1; k <= PLACES; k++) {
    const far = (k / PLACES) * long;
    while (i < n - 1 && taken[i]! < far) i++;
    const f = Math.min(1, (far - taken[i - 1]!) / (taken[i]! - taken[i - 1]! || 1));
    const [a, b] = [ways[i - 1]!, ways[i]!];
    // (Evenly round from one way to the next.)
    const turn = between(a, b);
    const now = turn < 1e-6 ? a : unit([0, 1, 2].map((j) => a[j]! * Math.sin((1 - f) * turn) + b[j]! * Math.sin(f * turn)) as unknown as Vec3);
    if (was) {
      const mid = unit([0, 1, 2].map((j) => was![j]! + now[j]!) as unknown as Vec3);
      for (let j = 0; j < 3; j++) place[j] = place[j]! + mid[j]! / PLACES;
    }
    at.set(place, 3 * k);
    goes.set(now, 3 * k);
    // (Where on the line it is: round the corner it turns at, from half way along the stretch before to half way along the one after; its ends at the line's.)
    const x = k === 0 ? 0 : k === PLACES ? n : Math.min(n, Math.max(0, i - 0.5 + f));
    const p = Math.min(n - 1, Math.floor(x));
    for (let j = 0; j < 3; j++) on[3 * k + j] = line[3 * p + j]! + (line[3 * p + 3 + j]! - line[3 * p + j]!) * (x - p);
    was = now;
  }
  // Its sides, carried along it without a twist (by two mirrors, Wang and others' double reflection).
  const t0: Vec3 = [goes[0]!, goes[1]!, goes[2]!];
  // (Over it at first: the galaxy's north, or the way out of its centre where it goes straight up.)
  const up: Vec3 = Math.abs(t0[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0];
  let r = cross(t0, up);
  r = scaled(r, 1 / Math.hypot(...r));
  side.set(r, 0);
  over.set(cross(r, t0), 0);
  for (let i = 1; i <= PLACES; i++) {
    const t: Vec3 = [goes[3 * i - 3]!, goes[3 * i - 2]!, goes[3 * i - 1]!];
    const next: Vec3 = [goes[3 * i]!, goes[3 * i + 1]!, goes[3 * i + 2]!];
    const v: Vec3 = [at[3 * i]! - at[3 * i - 3]!, at[3 * i + 1]! - at[3 * i - 2]!, at[3 * i + 2]! - at[3 * i - 1]!];
    const r1 = mirrored(r, v);
    r = mirrored(r1, less(next, mirrored(t, v)));
    side.set(r, 3 * i);
    over.set(cross(r, next), 3 * i);
  }
  const { sharpest, turns } = bends(at);
  return { at, goes, side, over, on, long, sharpest: sharpest > 0 ? 1 / sharpest : Infinity, turns };
}

export const dot = (a: Vec3, b: Vec3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a: Vec3, b: Vec3): Vec3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const scaled = (a: Vec3, k: number): Vec3 => [a[0] * k, a[1] * k, a[2] * k];
export const less = (a: Vec3, b: Vec3): Vec3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const unit = (a: Vec3): Vec3 => scaled(a, 1 / (Math.hypot(...a) || 1));
const mirrored = (a: Vec3, by: Vec3): Vec3 => {
  const k = dot(by, by);
  return k < 1e-18 ? a : less(a, scaled(by, (2 * dot(by, a)) / k));
};

/** A place of it, `u` of the way along (0 to 1; straight on past its ends), into `out` at `o`: where, which way, its side, its over; 12 numbers. */
export function placeAlong(tunnel: Tunnel, u: number, out: Float64Array | Float32Array, o = 0): void {
  const x = Math.min(1, Math.max(0, u)) * PLACES;
  const i = Math.min(PLACES - 1, Math.floor(x));
  const f = x - i;
  [tunnel.at, tunnel.goes, tunnel.side, tunnel.over].forEach((of, k) => {
    for (let j = 0; j < 3; j++) out[o + 3 * k + j] = of[3 * i + j]! * (1 - f) + of[3 * i + 3 + j]! * f;
  });
  const past = u - Math.min(1, Math.max(0, u));
  if (past) for (let j = 0; j < 3; j++) out[o + j] = out[o + j]! + past * out[o + 3 + j]!;
}

/** Its own sway, to its side and over, in its radii: how far at most, over how long a stretch. */
export type Sway = { far: number; long: number };
/** Where its sway has it, so far along (its radii), by its seed: two slow waves each way, none a multiple of another. */
export function swayAt({ far, long }: Sway, along: number, seed: number): [side: number, over: number] {
  const k = (2 * Math.PI) / long;
  const p = (seed % 997) * 0.731;
  return [
    far * (0.62 * Math.sin(k * along + p) + 0.38 * Math.sin(1.73 * k * along + 2.1 * p + 1.3)),
    far * (0.62 * Math.sin(0.83 * k * along + 1.7 * p + 2.2) + 0.38 * Math.sin(1.49 * k * along + 0.6 * p + 4.1)),
  ];
}

// ------------------------------------------------------------------------------------------ its rings, as drawn

/** The tube drawn from a little behind the eye to far ahead, in rings closer together the nearer (their number to their distance, GLSL too: glWormhole.ts). */
export const RINGS = { many: 300, from: -3, wide: 26.7, k: 0.0075 } as const;
/** How far ahead that ring is, in radii. */
export const ringFar = (i: number) => RINGS.from + RINGS.wide * (Math.exp(RINGS.k * i) - 1);
/** The number of the ring so far ahead (between two: a fraction). */
export const ringAt = (far: number) => Math.min(RINGS.many - 1.001, Math.max(0, Math.log((far - RINGS.from) / RINGS.wide + 1) / RINGS.k));
/** Numbers kept a ring: its middle and how far along, its side, its over (glWormhole.ts reads them from a picture of that many rows of 4). */
export const ROWS = 3;

/** Where the tube is round the eye: `u` along the way, so much of it (`left`, radii) to go, `gone` radii behind. */
export type Along = { u: number; left: number; gone: number };

const held = new Float64Array(12);
/** Where the tube's middle is so far ahead (its radii), from its middle where the eye is. */
export function aheadOf(tunnel: Tunnel, { u, left, gone }: Along, sway: Sway, seed: number, far: number): Vec3 {
  const big = left / Math.max(1e-6, 1 - u);
  const here = new Float64Array(12);
  placeAlong(tunnel, u, here);
  placeAlong(tunnel, u + far / big, held);
  const [hx, hy] = swayAt(sway, gone, seed);
  const [x, y] = swayAt(sway, gone + far, seed);
  return [0, 1, 2].map((j) => (held[j]! - here[j]!) * big + held[6 + j]! * x + held[9 + j]! * y - here[6 + j]! * hx - here[9 + j]! * hy) as unknown as Vec3;
}
/** Its rings, as seen from the tube's middle where the eye is: each one's middle, its side and over, into `out` (ROWS rows of RINGS.many, 4 numbers each). */
export function ringsOf(tunnel: Tunnel, { u, left, gone }: Along, sway: Sway, seed: number, out: Float32Array): void {
  // (What is left of the way, as long as it is to be: a copy of it, so many radii long.)
  const share = Math.max(1e-6, 1 - u);
  const big = left / share;
  const here = new Float64Array(12);
  placeAlong(tunnel, u, here);
  const [hx, hy] = swayAt(sway, gone, seed);
  const n = RINGS.many;
  for (let i = 0; i < n; i++) {
    const far = ringFar(i);
    placeAlong(tunnel, u + far / big, held);
    const [x, y] = swayAt(sway, gone + far, seed);
    for (let j = 0; j < 3; j++) {
      out[4 * i + j] = (held[j]! - here[j]!) * big + held[6 + j]! * x + held[9 + j]! * y - here[6 + j]! * hx - here[9 + j]! * hy;
      out[4 * (n + i) + j] = held[6 + j]!;
      out[4 * (2 * n + i) + j] = held[9 + j]!;
    }
    out[4 * i + 3] = far;
  }
}
