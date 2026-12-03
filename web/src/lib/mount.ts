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
  /** Drawn in front of the gate (both mounts hide the ring's foot). */
  inFront: boolean;
  /** Everything it draws (ground and platform), as a clip-path polygon: where the gate's light falls on it. */
  lit: string;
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
    return { ground: clip(ground), shapes, inFront: true, lit: clip(ground), cut };
  }

  // A stone platform the ring is set into (its foot hidden behind the platform's top), steps down
  // towards the viewer, side walls, all in the local stone.
  const back = cut - 0.012 * s;
  const front = cut + 0.012 * s;
  const half = 0.52 * s;
  const face = 0.06 * s;
  shapes.push({ d: poly([[gate.cx - half * 0.97, back], [gate.cx + half * 0.97, back], [gate.cx + half, front], [gate.cx - half, front]]), fill: 'stoneTop' });
  shapes.push({ d: poly([[gate.cx - half, front], [gate.cx + half, front], [gate.cx + half, front + face], [gate.cx - half, front + face]]), fill: 'stone' });
  // Blocks on the platform's face.
  let joints = `M${f(gate.cx - half)},${f(front + face / 2)}H${f(gate.cx + half)}`;
  for (let i = 1; i < 10; i++) {
    const x = gate.cx - half + ((2 * half) / 10) * i;
    joints += `M${f(x + (i % 2 ? 0 : 8))},${f(front)}v${f(face / 2)}M${f(x + (i % 2 ? 8 : 0))},${f(front + face / 2)}v${f(face / 2)}`;
  }
  shapes.push({ d: joints, stroke: 'stoneDark', width: 1, opacity: 0.6 });
  // A thin shadow line where the ring goes into the platform.
  shapes.push({ d: `M${f(gate.cx - 0.47 * s)},${f(back + 1)}H${f(gate.cx + 0.47 * s)}`, stroke: 'stoneDark', width: Math.max(1.5, s * 0.004), opacity: 0.7 });

  const steps = 6;
  const stairTop = front + face;
  const stairHeight = 0.2 * s;
  const stepH = stairHeight / steps;
  const stairHalf = (i: number) => 0.3 * s + (0.16 * s * i) / steps;
  const wall = 0.045 * s;
  for (let i = 0; i < steps; i++) {
    const y = stairTop + i * stepH;
    const w = stairHalf(i);
    const tread = stepH * 0.38;
    shapes.push({ d: poly([[gate.cx - w, y], [gate.cx + w, y], [gate.cx + w + 2, y + tread], [gate.cx - w - 2, y + tread]]), fill: 'stoneTop' });
    shapes.push({ d: poly([[gate.cx - w - 2, y + tread], [gate.cx + w + 2, y + tread], [gate.cx + w + 2, y + stepH], [gate.cx - w - 2, y + stepH]]), fill: 'stoneDark' });
  }
  const bottom = stairTop + stairHeight;
  // The side walls of the stair, sloping from the platform's corners down to the ground.
  for (const side of [-1, 1]) {
    const inner = (i: number) => gate.cx + side * (stairHalf(i) + 2);
    const outerTop = gate.cx + side * half;
    shapes.push({
      d: poly([[outerTop, stairTop], [inner(0), stairTop], [inner(steps), bottom], [inner(steps) + side * wall, bottom], [outerTop, stairTop + face * 0.3]]),
      fill: 'stone',
    });
    shapes.push({ d: `M${f(outerTop)},${f(stairTop)}L${f(inner(steps) + side * wall)},${f(bottom)}`, stroke: 'stoneTop', width: Math.max(1.5, s * 0.004) });
  }
  const edge = groundEdge(width, gate, bottom + 0.02 * s, stairTop + 0.02 * s, 0.6 * s, 1.2 * s, random);
  const ground = [...edge, [width, height], [0, height]] as [number, number][];
  if (lush) {
    const foot = edge.filter(([x]) => Math.abs(x - gate.cx) > half && Math.abs(x - gate.cx) < 1.1 * s);
    shapes.push({ d: tufts(foot, 1, s * 0.026), fill: 'f0' });
  }
  const covered = ground.map(([x, y]) => [x, Math.abs(x - gate.cx) <= half + wall ? Math.min(y, back) : y] as [number, number]);
  return { ground: clip(ground), shapes, inFront: true, lit: clip(covered), cut };
}

function clip(points: [number, number][]): string {
  return `polygon(${points.map(([x, y]) => `${f(x)}px ${f(y)}px`).join(', ')})`;
}
