// The DHD standing in front of the gate (docs/DHD_PLAN.md phase 2): where, in the ground's metres (lib/character/ground.ts: x to the
// right from the gate's middle, y up, z towards the viewer), how it is seen there, what keeps clear of it, what the characters
// bump into and are hidden by. The same place for everyone; on a screen too narrow to show it there, nearer the middle. Pure.
import { scaleAt, seen, type Cover, type Eye, type Solid } from '../character/ground.ts';
import type { Rect } from '../glSurface.ts';
import type { DhdKey } from './layout.ts';
import { DHD_CORNER, LEAN, PART, STANDS, dhdMesh, feetAt, upright } from './mesh.ts';
import { posed, poseFrom, type Pose } from './pose.ts';
import { HEAD_OUTLINE } from './view.ts';

type V3 = readonly [number, number, number];

/** To the left of the steps and in front of them, past the wormhole's vortex; `turn`: how far it looks aside from the viewer, radians. */
const SPOT = { x: -2.8, z: 5, turn: 0.22 } as const;
/** Half its width with a little room, m; never nearer the way to the gate than this. */
const HALF = 0.8;
const NEAREST = 1.1;
/** The menu's buttons down the side of the window, px. */
const MENU = 40;

/** Where it stands; `y` the ground's height there. */
export type DhdPlace = { x: number; y: number; z: number; turn: number };

export function dhdPlace(eye: Eye, earth: (x: number, z: number) => number): DhdPlace {
  const x = -Math.min(-SPOT.x, Math.max(NEAREST, (eye.cx - MENU) / scaleAt(eye, SPOT.z) - HALF));
  return { x, y: earth(x, SPOT.z), z: SPOT.z, turn: SPOT.turn };
}

/** A way in the world, in the head's frame. */
export function toHead({ turn }: Pick<DhdPlace, 'turn'>, [x, y, z]: V3): V3 {
  const [c, s] = [Math.cos(turn), Math.sin(turn)];
  return upright([x * c - z * s, y, x * s + z * c]);
}

/** A place of the DHD's in the world. */
export function toWorld({ x, y, z, turn }: DhdPlace, [hx, hy, hz]: V3): V3 {
  const up = hy * Math.cos(LEAN) - hz * Math.sin(LEAN);
  const out = hy * Math.sin(LEAN) + hz * Math.cos(LEAN);
  const [c, s] = [Math.cos(turn), Math.sin(turn)];
  return [x + hx * c + out * s, y + STANDS + up, z - hx * s + out * c];
}

/** How the scene's eye sees it there. */
export function standingPose(eye: Eye, place: DhdPlace): Pose {
  const way = (v: V3) => toHead(place, v);
  const from = way([-place.x, eye.eye - place.y - STANDS, eye.distance - place.z]);
  return poseFrom(from, way([1, 0, 0]), way([0, 1, 0]), way([0, 0, -1]), eye.cx, eye.horizon, eye.focal);
}

const FEET: readonly V3[] = Array.from({ length: 12 }, (_, i) => feetAt((i / 12) * 2 * Math.PI));
/** What it takes of the screen. */
export const STANDING_OUTLINE: readonly V3[] = [...HEAD_OUTLINE, ...FEET];

/**
 * What keeps clear of it, px: nothing grows or lies from behind its feet (`foot`) to where one stands at it (`bottom`), and nothing nearer
 * than its feet rises before it (`shape`, what is seen of it).
 */
export type DhdClear = { x0: number; x1: number; foot: number; bottom: number; shape: Rect };

export function dhdClear(eye: Eye, place: DhdPlace): DhdClear {
  const pose = standingPose(eye, place);
  const points = STANDING_OUTLINE.map((p) => posed(pose, p));
  const xs = points.map((p) => p[0]);
  const ys = points.map((p) => p[1]);
  const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const ground = (z: number) => seen(eye, { x: place.x, y: place.y, z }).y;
  return { x0, x1, foot: ground(place.z - 0.5), bottom: ground(place.z + 1.2), shape: { x: x0, y: y0, w: x1 - x0, h: y1 - y0 } };
}

/** What someone bumps into: nobody gets up on it. */
export const dhdBlock = ({ x, z }: DhdPlace): Solid => ({ x0: x - 0.6, x1: x + 0.6, z0: z - 0.45, z1: z + 0.5, top0: 9, top1: 9 });

/** What of it hides someone behind it, and takes their shadow. */
export function dhdCover(place: DhdPlace, keys: readonly DhdKey[]): Cover {
  const mesh = dhdMesh(keys);
  const n = mesh.corners.length / DHD_CORNER;
  const corners = new Float32Array(n * 4);
  for (let i = 0; i < n; i++) {
    const c = i * DHD_CORNER;
    const part = mesh.corners[c + 6]!;
    corners.set([...toWorld(place, [mesh.corners[c]!, mesh.corners[c + 1]!, mesh.corners[c + 2]!]), part === PART.leg || part === PART.core || part === PART.under ? 0.2 : 1], i * 4);
  }
  return { corners, triangles: mesh.triangles.slice(0, mesh.solid) };
}

/** Whether someone there can use it: within reach, on any side. */
export const atDhd = (place: Pick<DhdPlace, 'x' | 'z'>, p: { x: number; y: number; z: number }) => p.y < 0.6 && Math.hypot(p.x - place.x, (p.z - place.z) * 1.1) < 1.35;
