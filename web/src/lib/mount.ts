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
  /** Platform, steps, rims, tufts: behind the gate (ramp) or in front of it (buried). */
  shapes: Shape[];
  /** True when it is drawn in front of the gate (a buried ring). */
  inFront: boolean;
};

/** The bottom of the ring in the gate art: its outer radius is 378 of 800, centred at 398. */
export const RING_BOTTOM = 776 / 800;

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

/** The near ground's top edge: `far` away from the gate, rising (or not) to `crest` around it. */
function groundEdge(width: number, gate: GateBox, far: number, crest: number, spread: number, random: () => number) {
  const points: [number, number][] = [];
  const step = Math.max(8, width / 64);
  for (let x = 0; x <= width + step; x += step) {
    const t = Math.min(1, Math.abs(x - gate.cx) / spread);
    const bell = (Math.cos(Math.PI * t) + 1) / 2;
    points.push([Math.min(x, width), far - (far - crest) * bell + (random() - 0.5) * gate.size * 0.008]);
  }
  return points;
}

export function buildMount(input: { seed: number; environment: Environment; gate: GateBox; width: number; height: number }): MountGeometry {
  const { gate, width, height } = input;
  const random = seededRandom(input.seed, 20);
  const s = gate.size;
  const base = gate.top + RING_BOTTOM * s;
  const shapes: Shape[] = [];
  const tufts = (points: [number, number][], every: number, h: number) =>
    points.filter((_, i) => i % every === 0).map(([x, y]) => tuft(x + (random() - 0.5) * 10, y + 1, h * (0.7 + random() * 0.6), random)).join('');
  const lush = !['volcanic', 'ice', 'crystal'].includes(input.environment.biome);

  if (input.environment.mount === 'buried') {
    // The ring sinks into a low rise of ground, as on so many planets of the show.
    const crest = base - 0.11 * s;
    const edge = groundEdge(width, gate, base + 0.07 * s, crest, 0.85 * s, random);
    const ground = [...edge, [width, height], [0, height]] as [number, number][];
    // A darker rim of disturbed earth where the ring goes in, and grass or stones along the crest.
    const rim = edge.filter(([x]) => Math.abs(x - gate.cx) < 0.5 * s);
    shapes.push({ d: `M${rim.map(([x, y]) => `${f(x)},${f(y + 2)}`).join('L')}`, stroke: 'f2', width: Math.max(2, s * 0.006), opacity: 0.8 });
    const near = edge.filter(([x]) => Math.abs(x - gate.cx) < 0.9 * s);
    if (lush) shapes.push({ d: tufts(near, 1, s * 0.022), fill: 'f0' });
    else shapes.push({ d: near.filter((_, i) => i % 2 === 0).map(([x, y]) => poly([[x - 6, y + 3], [x - 3, y - 4], [x + 4, y - 3], [x + 7, y + 3]])).join(''), fill: 'f2' });
    return { ground: clip(ground), shapes, inFront: true };
  }

  // A platform under the ring, steps down towards the viewer, side walls, all in the local stone.
  const platTop = base - 0.012 * s;
  const backTop = platTop - 0.03 * s;
  const half = 0.36 * s;
  const face = 0.05 * s;
  shapes.push({ d: poly([[gate.cx - half * 0.92, backTop], [gate.cx + half * 0.92, backTop], [gate.cx + half, platTop], [gate.cx - half, platTop]]), fill: 'stoneTop' });
  shapes.push({ d: poly([[gate.cx - half, platTop], [gate.cx + half, platTop], [gate.cx + half, platTop + face], [gate.cx - half, platTop + face]]), fill: 'stone' });
  // Blocks on the platform's face.
  let joints = `M${f(gate.cx - half)},${f(platTop + face / 2)}H${f(gate.cx + half)}`;
  for (let i = 1; i < 8; i++) {
    const x = gate.cx - half + ((2 * half) / 8) * i;
    joints += `M${f(x + (i % 2 ? 0 : 6))},${f(platTop)}v${f(face / 2)}M${f(x + (i % 2 ? 6 : 0))},${f(platTop + face / 2)}v${f(face / 2)}`;
  }
  shapes.push({ d: joints, stroke: 'stoneDark', width: 1, opacity: 0.6 });
  // A soft shadow where the ring meets the platform.
  shapes.push({ d: `M${f(gate.cx - 0.22 * s)},${f(platTop - 0.004 * s)}a${f(0.22 * s)},${f(0.012 * s)} 0 1,0 ${f(0.44 * s)},0a${f(0.22 * s)},${f(0.012 * s)} 0 1,0 ${f(-0.44 * s)},0Z`, fill: 'stoneDark', opacity: 0.45 });

  const steps = 6;
  const stairTop = platTop + face;
  const stairHeight = 0.2 * s;
  const stepH = stairHeight / steps;
  const stairHalf = (i: number) => 0.28 * s + (0.2 * s * i) / steps;
  const wall = 0.045 * s;
  for (let i = 0; i < steps; i++) {
    const y = stairTop + i * stepH;
    const w = stairHalf(i);
    const tread = stepH * 0.38;
    shapes.push({ d: poly([[gate.cx - w, y], [gate.cx + w, y], [gate.cx + w + 2, y + tread], [gate.cx - w - 2, y + tread]]), fill: 'stoneTop' });
    shapes.push({ d: poly([[gate.cx - w - 2, y + tread], [gate.cx + w + 2, y + tread], [gate.cx + w + 2, y + stepH], [gate.cx - w - 2, y + stepH]]), fill: 'stoneDark' });
  }
  const bottom = stairTop + stairHeight;
  // The side walls of the stair, sloping from the platform to the ground.
  for (const side of [-1, 1]) {
    const inner = (y: number, i: number) => gate.cx + side * (stairHalf(i) + 2);
    const outerTop = gate.cx + side * half;
    shapes.push({
      d: poly([[outerTop, stairTop], [inner(stairTop, 0), stairTop], [inner(bottom, steps), bottom], [inner(bottom, steps) + side * wall, bottom], [outerTop + side * wall * 0.4, stairTop]]),
      fill: 'stone',
    });
    shapes.push({ d: `M${f(outerTop + side * wall * 0.4)},${f(stairTop)}L${f(inner(bottom, steps) + side * wall)},${f(bottom)}`, stroke: 'stoneTop', width: Math.max(1.5, s * 0.004) });
  }
  const edge = groundEdge(width, gate, bottom + 0.02 * s, bottom - 0.004 * s, 0.9 * s, random);
  const ground = [...edge, [width, height], [0, height]] as [number, number][];
  const foot = edge.filter(([x]) => Math.abs(x - gate.cx) > stairHalf(steps) && Math.abs(x - gate.cx) < 0.95 * s);
  if (lush) shapes.push({ d: tufts(foot, 1, s * 0.028), fill: 'f0' });
  // Grass or dust at the foot of the platform, on each side of the stair.
  const platFoot: [number, number][] = [];
  for (let i = 0; i < 10; i++) {
    const side = i % 2 ? 1 : -1;
    platFoot.push([gate.cx + side * (half + random() * 0.08 * s), platTop + face - 1]);
  }
  if (lush) shapes.push({ d: tufts(platFoot, 1, s * 0.02), fill: 'f0' });
  return { ground: clip(ground), shapes, inFront: false };
}

function clip(points: [number, number][]): string {
  return `polygon(${points.map(([x, y]) => `${f(x)}px ${f(y)}px`).join(', ')})`;
}
