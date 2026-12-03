// What the gate stands on, so it doesn't float over the landscape: a stone platform with steps down to
// the ground (a ramp), or the planet's ground itself, the bottom of the ring buried in it. Both rest on
// a stretch of near ground, the planet's ground colour from the gate's foot to the bottom of the screen.
// Drawn around the gate's real position on the page (`GateBox`), in the scene's pixels.
import { seededRandom, type Biome, type Environment, type Rgb } from '@stargate/shared';
import type { Shape } from './scene.ts';

export type GateBox = {
  /** Centre of the gate, px. */
  cx: number;
  /** Top of the gate art (800 × 800 viewBox), px. */
  top: number;
  /** Its width and height, px. */
  size: number;
};

export type MountGeometry = {
  /** The near ground, as a clip-path polygon (filled with the planet's ground colour). */
  ground: string;
  /** Platform, steps, rims, tufts, drawn in front of the gate's foot. */
  shapes: Shape[];
  /** What lies behind the ring's plane (the platform's top behind it), drawn behind the gate. */
  behind: Shape[];
  /** Drawn in front of the gate (both mounts hide the ring's foot). */
  inFront: boolean;
  /** The level where the ring meets it, px. */
  cut: number;
};

/** The bottom of the ring in the gate art: its outer radius is 378 of 800, centred at 398. */
export const RING_BOTTOM = 776 / 800;
/**
 * Where the ground or the platform's top cuts the gate, from its top, in gate sizes: 58 % of the
 * ring's radius below its centre (the owner's ruler, 2026-12-03), hiding the bottom fifth of the ring.
 */
export const GROUND_LINE = (398 + 0.58 * 378) / 800;

/** The ring's outer diameter, metres (the show's gate). */
export const RING_METRES = 6.7;

/**
 * The platform, in metres: a landing deep enough to step out of the gate, stairs at a comfortable rise and
 * going (about 17 cm by 30 cm), wide enough for a team abreast, and cheek walls along them.
 */
export const PLATFORM = { width: 7.6, height: 1.02, landing: 1.6, stairWidth: 4, rise: 0.17, tread: 0.3, wall: 0.35 };

/** Where the platform is seen from: a person's eyes (1.7 m above the ground), 12 m in front of the gate. */
export const VIEW = { eye: 1.7, distance: 12 };

/** Stone that suits the ground: sandstone on deserts, basalt on volcanic worlds... */
export const STONE: Record<Biome, string> = {
  desert: '#b59a6e',
  forest: '#8a877f',
  jungle: '#7f7f72',
  plains: '#8d8a82',
  ice: '#a9b4bf',
  ocean: '#9a958a',
  volcanic: '#4a4440',
  rocky: '#857c70',
  crystal: '#857a92',
  swamp: '#6f6e62',
};

export function stonePalette(biome: Biome): { stone: Rgb; stoneTop: Rgb; stoneDark: Rgb } {
  const n = parseInt(STONE[biome].slice(1), 16);
  const stone = { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
  const k = (f: number): Rgb => ({ r: Math.min(255, stone.r * f), g: Math.min(255, stone.g * f), b: Math.min(255, stone.b * f) });
  return { stone, stoneTop: k(1.22), stoneDark: k(0.62) };
}

const f = (n: number) => Math.round(n * 10) / 10;
const poly = (points: [number, number][]) => `M${points.map(([x, y]) => `${f(x)},${f(y)}`).join('L')}Z`;

function tuft(x: number, y: number, h: number, random: () => number): string {
  let d = '';
  const blades = 3 + Math.floor(random() * 3);
  for (let i = 0; i < blades; i++) {
    const bx = x + (i - (blades - 1) / 2) * 2.2;
    const lean = (i - (blades - 1) / 2) * h * 0.28 + (random() - 0.5) * h * 0.2;
    d += poly([[bx - 1.4, y + 1], [bx + lean, y - h * (0.6 + random() * 0.4)], [bx + 1.4, y + 1]]);
  }
  return d;
}

/** The near ground's top edge: level at `crest` within `flat` of the gate, easing to `far` by `spread`. */
function groundEdge(width: number, gate: GateBox, far: number, crest: number, flat: number, spread: number, random: () => number) {
  const points: [number, number][] = [];
  const step = Math.max(8, width / 80);
  for (let x = 0; x <= width + step; x += step) {
    const t = Math.min(1, Math.max(0, Math.abs(x - gate.cx) - flat) / (spread - flat));
    const bell = (Math.cos(Math.PI * t) + 1) / 2;
    points.push([Math.min(x, width), far - (far - crest) * bell + (random() - 0.5) * gate.size * 0.004]);
  }
  return points;
}

export function buildMount(input: { seed: number; environment: Environment; gate: GateBox; width: number; height: number }): MountGeometry {
  const { gate, width, height } = input;
  const random = seededRandom(input.seed, 20);
  const s = gate.size;
  // Where the ground (or the platform's top) cuts the ring: the owner's ruler, the bottom fifth of the ring hidden.
  const cut = gate.top + GROUND_LINE * s;
  const shapes: Shape[] = [];
  const tufts = (points: [number, number][], every: number, h: number) =>
    points.filter((_, i) => i % every === 0).map(([x, y]) => tuft(x + (random() - 0.5) * 10, y + 1, h * (0.7 + random() * 0.6), random)).join('');
  const lush = !['volcanic', 'ice', 'crystal'].includes(input.environment.biome);

  if (input.environment.mount === 'buried') {
    // Level ground across the whole ring, easing down a little away from it.
    const edge = groundEdge(width, gate, cut + 0.06 * s, cut, 0.58 * s, 1.25 * s, random);
    const ground = [...edge, [width, height], [0, height]] as [number, number][];
    // A darker rim of disturbed earth where the ring goes in, and grass or stones along it.
    const rim = edge.filter(([x]) => Math.abs(x - gate.cx) < 0.5 * s);
    shapes.push({ d: `M${rim.map(([x, y]) => `${f(x)},${f(y + 2)}`).join('L')}`, stroke: 'f2', width: Math.max(2, s * 0.006), opacity: 0.8 });
    const near = edge.filter(([x]) => Math.abs(x - gate.cx) < 0.9 * s);
    if (lush) shapes.push({ d: tufts(near, 1, s * 0.022), fill: 'f0' });
    else shapes.push({ d: near.filter((_, i) => i % 2 === 0).map(([x, y]) => poly([[x - 6, y + 3], [x - 3, y - 4], [x + 4, y - 3], [x + 7, y + 3]])).join(''), fill: 'f2' });
    return { ground: clip(ground), shapes, behind: [], inFront: true, cut };
  }

  // A stone platform the ring is set into, built to human measures and seen as a person standing in front
  // of it would: true perspective from eye height. x across, h above the ground, z towards the viewer, metres.
  const m = (0.945 * s) / RING_METRES; // px per metre in the ring's plane
  const H = PLATFORM.height;
  const { eye, distance: D } = VIEW;
  const P = (x: number, h: number, z: number): [number, number] => {
    const k = D / (D - z);
    return [gate.cx + x * m * k, cut + m * D * ((eye - h) / (D - z) - (eye - H) / D)];
  };
  const quad = (a: [number, number], b: [number, number], c: [number, number], d: [number, number]) => poly([a, b, c, d]);
  const line = (a: [number, number], b: [number, number]) => `M${f(a[0])},${f(a[1])}L${f(b[0])},${f(b[1])}`;
  const { width: W, landing: L, stairWidth: Ws, rise: R, tread: T, wall: Wc } = PLATFORM;
  const steps = Math.round(H / R);
  const behind: Shape[] = [];

  // The top behind the ring (drawn behind the gate), then the landing in front of the event horizon.
  behind.push({ d: quad(P(-W / 2, H, -1.4), P(W / 2, H, -1.4), P(W / 2, H, 0), P(-W / 2, H, 0)), fill: 'stoneTop' });
  behind.push({ d: line(P(-W / 2, H, -1.4), P(W / 2, H, -1.4)), stroke: 'stoneDark', width: 1, opacity: 0.5 });
  shapes.push({ d: quad(P(-W / 2, H, 0), P(W / 2, H, 0), P(W / 2, H, L), P(-W / 2, H, L)), fill: 'stoneTop' });
  // Flagstones on the landing.
  let flags = line(P(-W / 2, H, L / 2), P(W / 2, H, L / 2));
  for (let x = -W / 2 + 0.95; x < W / 2; x += 0.95) flags += line(P(x, H, 0), P(x, H, L));
  shapes.push({ d: flags, stroke: 'stoneDark', width: 1, opacity: 0.35 });
  // A shadow line where the ring goes into the platform.
  shapes.push({ d: `M${f(gate.cx - 0.47 * s)},${f(cut + 1)}H${f(gate.cx + 0.47 * s)}`, stroke: 'stoneDark', width: Math.max(1.5, s * 0.004), opacity: 0.7 });

  // The front face, solid from the landing's edge down to the ground, in courses of blocks.
  shapes.push({ d: quad(P(-W / 2, H, L), P(W / 2, H, L), P(W / 2, 0, L), P(-W / 2, 0, L)), fill: 'stone' });
  const courses = 3;
  let joints = '';
  for (let c = 1; c < courses; c++) {
    const h = H - (H / courses) * c;
    joints += line(P(-W / 2, h, L), P(W / 2, h, L));
  }
  for (let c = 0; c < courses; c++) {
    const top = H - (H / courses) * c;
    for (let x = -W / 2 + (c % 2 ? 0.45 : 0.9); x < W / 2; x += 0.9) joints += line(P(x, top, L), P(x, top - H / courses, L));
  }
  shapes.push({ d: joints, stroke: 'stoneDark', width: 1, opacity: 0.45 });
  shapes.push({ d: line(P(-W / 2, H, L), P(W / 2, H, L)), stroke: 'stoneTop', width: Math.max(1.5, s * 0.003) });
  // A little shade along the foot of the face.
  shapes.push({ d: quad(P(-W / 2, 0.12, L), P(W / 2, 0.12, L), P(W / 2, 0, L), P(-W / 2, 0, L)), fill: 'stoneDark', opacity: 0.35 });

  // The stairs: risers and treads, from the landing down to the ground, nearest drawn last.
  const stairsFrom = shapes.length;
  for (let i = 0; i < steps; i++) {
    const z = L + i * T;
    const h = H - i * R;
    shapes.push({ d: quad(P(-Ws / 2, h, z), P(Ws / 2, h, z), P(Ws / 2, h - R, z), P(-Ws / 2, h - R, z)), fill: 'stone' });
    shapes.push({ d: line(P(-Ws / 2, h - 0.01, z), P(Ws / 2, h - 0.01, z)), stroke: 'stoneDark', width: 1.5, opacity: 0.55 });
    if (i < steps - 1) shapes.push({ d: quad(P(-Ws / 2, h - R, z), P(Ws / 2, h - R, z), P(Ws / 2, h - R, z + T), P(-Ws / 2, h - R, z + T)), fill: 'stoneTop' });
  }
  const end = L + steps * T;

  // Cheek walls on each side, sloping with the stairs, solid down to the ground. Their inner faces show
  // above the stairs (in perspective, from the middle), so they are drawn first, stepped like the stairs.
  for (const side of [-1, 1]) {
    const inner = (side * Ws) / 2;
    const outer = side * (Ws / 2 + Wc);
    const top0 = H + 0.12;
    const top1 = 0.3;
    const profile: [number, number][] = [P(inner, H, L)];
    for (let i = 0; i < steps; i++) profile.push(P(inner, H - (i + 1) * R, L + i * T), P(inner, H - (i + 1) * R, L + (i + 1) * T));
    shapes.splice(stairsFrom, 0, { d: poly([P(inner, top0, L), P(inner, top1, end), P(inner, 0, end), ...profile.reverse()]), fill: 'stoneDark' });
    shapes.push({ d: quad(P(inner, top0, L), P(outer, top0, L), P(outer, top1, end), P(inner, top1, end)), fill: 'stoneTop' });
    shapes.push({ d: quad(P(inner, top1, end), P(outer, top1, end), P(outer, 0, end), P(inner, 0, end)), fill: 'stone' });
    shapes.push({ d: line(P(inner, top0, L), P(inner, top1, end)), stroke: 'stoneDark', width: 1.2, opacity: 0.5 });
  }

  // The ground meets the platform's foot; the stairs come forward over it.
  const foot = P(0, 0, L)[1];
  const edge = groundEdge(width, gate, foot + 0.02 * s, foot, (W / 2) * m, (W / 2) * m + 0.5 * s, random);
  const ground = [...edge, [width, height], [0, height]] as [number, number][];
  if (lush) {
    const besides = edge.filter(([x]) => Math.abs(x - gate.cx) > (W / 2) * m * 0.97 && Math.abs(x - gate.cx) < (W / 2) * m + 0.4 * s);
    shapes.push({ d: tufts(besides, 1, s * 0.026), fill: 'f0' });
    shapes.push({ d: tufts([-1, 1].map((side) => P(side * (Ws / 2 + Wc + 0.15), 0, end)), 1, s * 0.022), fill: 'f0' });
  }
  return { ground: clip(ground), shapes, behind, inFront: true, cut };
}

function clip(points: [number, number][]): string {
  return `polygon(${points.map(([x, y]) => `${f(x)}px ${f(y)}px`).join(', ')})`;
}
