// How the DHD is seen as the dialling panel (features/DhdFace.tsx): on a computer by someone standing at it, the gate
// behind it; on a phone from straight above, as wide as the screen. The same view places the drawing (glDhd.ts) and the
// buttons over its keys. Pure.
import { HEAD, KEY_HEIGHT, OVAL, around, domeOutline, keyOutline, onOval, type DhdKey } from './layout.ts';
import { ARM_END, feetAt, rimAt } from './mesh.ts';
import type { Rect } from '../glSurface.ts';

type V3 = readonly [number, number, number];

/** An eye over the dial: `raised` above its plane (radians), so far from its middle (m); on the screen its middle and px a metre at one metre off. */
export type DhdView = { raised: number; distance: number; cx: number; cy: number; focal: number };

/** The panel: its height (px, the Show/Hide tab with it), how much of the drawing stands above it, the view in it, the drawing's box. */
export type DhdPanel = { width: number; height: number; over: number; view: DhdView; box: Rect };

/** What the eye looks at: the dial's middle, a little above the dish. */
const AT = 0.06;

/** The eye's place and its three ways: right, up, ahead. */
function eyeFrame(v: Pick<DhdView, 'raised' | 'distance'>) {
  const [s, c] = [Math.sin(v.raised), Math.cos(v.raised)];
  return { eye: [0, AT + s * v.distance, c * v.distance] as V3, up: [0, c, -s] as V3, ahead: [0, -s, -c] as V3 };
}
export const eyeAt = (v: DhdView): V3 => eyeFrame(v).eye;

/** Where a place of the DHD is on the panel, px. */
export function project(v: DhdView, [x, y, z]: V3): [number, number] {
  const { eye, up, ahead } = eyeFrame(v);
  const [dy, dz] = [y - eye[1], z - eye[2]];
  const far = dy * ahead[1] + dz * ahead[2];
  return [v.cx + (v.focal * x) / far, v.cy - (v.focal * (dy * up[1] + dz * up[2])) / far];
}

/** The same as a matrix (by columns) into the clip space of a layer laid at `box`. */
export function viewMatrix(v: DhdView, box: Rect): Float32Array {
  const { eye, up, ahead } = eyeFrame(v);
  const [near, far] = [0.3, 6];
  const [kx, ky] = [(2 * v.focal) / box.w, (2 * v.focal) / box.h];
  const mx = (2 * (v.cx - box.x)) / box.w - 1;
  const my = 1 - (2 * (v.cy - box.y)) / box.h;
  const kz = (far + near) / (far - near);
  // Each row: what a place's y and z count for, and the eye's own place taken off (x only counts across).
  const row = (x: number, y: number, z: number, w = 0) => [x, y, z, w - y * eye[1] - z * eye[2]];
  const rows = [row(kx, mx * ahead[1], mx * ahead[2]), row(0, ky * up[1] + my * ahead[1], ky * up[2] + my * ahead[2]), row(0, kz * ahead[1], kz * ahead[2], (-2 * far * near) / (far - near)), row(0, ahead[1], ahead[2])];
  return new Float32Array([0, 1, 2, 3].flatMap((c) => rows.map((r) => r[c]!)));
}

/** The page's narrow layout: a phone. */
const PHONE = 650;
/** The Show/Hide tab's height, px. */
export const TAB = 28;

const circle = (r: number, y: number, n = 48): V3[] => Array.from({ length: n }, (_, i) => {
  const [x, z] = around(r, (i / n) * 2 * Math.PI);
  return [x, y, z];
});
/** The rim's outline and the arms', from one arm's end to the other's; the dish's edge between them. */
const RIM: readonly V3[] = Array.from({ length: 61 }, (_, i) => {
  const r = rimAt((Math.PI - ARM_END) * (i / 30 - 1));
  const out = 1 + r.across / Math.hypot(r.x, r.z);
  return [0.6, -0.6].map((v): V3 => [r.x * out, r.y + v * r.up, r.z * out]);
}).flat();
const BACK: readonly V3[] = Array.from({ length: 13 }, (_, i) => {
  const [x, z] = onOval(OVAL.dish, Math.PI - 0.6 + i / 10);
  return [x, 0, z * 1.03];
});
const FEET: readonly V3[] = Array.from({ length: 24 }, (_, i) => feetAt((i / 24) * 2 * Math.PI));
/** The dial: what must all be on the screen. */
const DIAL: readonly V3[] = [...circle(HEAD.outer.r1 + 0.014, 0), ...circle(HEAD.outer.r1, HEAD.outer.y1 + KEY_HEIGHT), ...circle(HEAD.inner.r0, HEAD.inner.y0 + 0.05)];

function bounds(points: readonly (readonly [number, number])[]) {
  const xs = points.map((p) => p[0]);
  const ys = points.map((p) => p[1]);
  return { x0: Math.min(...xs), x1: Math.max(...xs), y0: Math.min(...ys), y1: Math.max(...ys) };
}

/** On a computer, how wide the dial is kept before the legs are all shown, px; how much of them is always shown. */
const KEYS_WIDE = 400;
const LEGS_SHOWN = 0.32;

/** The DHD laid out in a window of this size. */
export function panelOf(width: number, height: number): DhdPanel {
  const phone = width < PHONE;
  const how = phone ? { raised: 1.5, distance: 2.4 } : { raised: 0.84, distance: 1.85 };
  // A phone: the dial as wide as the screen, but never more than half its height. A computer: half the window, more of
  // a low one, so the keys stay big enough to click.
  const room = phone ? Math.min(width - 4, Math.round(height * 0.5)) + TAB : Math.round(Math.min(760, Math.max(height * 0.5, Math.min(420, height * 0.56), Math.min(290, height * 0.72))));
  const unit: DhdView = { ...how, cx: 0, cy: 0, focal: 1 };
  const dial = bounds(DIAL.map((p) => project(unit, p)));
  const below = 4;
  // (On a computer the tab stands over the arms' ends: app.css.)
  const above = phone ? TAB : 16;
  const wide = (width - (phone ? 4 : 24)) / (dial.x1 - dial.x0);
  const tall = (foot: number) => (room - above - below) / (foot - dial.y0);
  let focal = Math.min(wide, tall(dial.y1));
  if (!phone) {
    // On a computer, the oval rim in front of the dial and the legs: all of them where there is room, else their tops, the
    // window's foot cutting them, rather than small keys.
    const front = bounds(RIM.map((p) => project(unit, p))).y1;
    const feet = bounds(FEET.map((p) => project(unit, p))).y1;
    focal = Math.min(wide, Math.max(tall(feet), Math.min(KEYS_WIDE / (dial.x1 - dial.x0), tall(front + LEGS_SHOWN * (feet - front)))));
  }
  const view: DhdView = { ...how, focal, cx: width / 2, cy: above - dial.y0 * focal };
  const all = bounds([...RIM, ...BACK, ...FEET].map((p) => project(view, p)));
  // (The shade round its feet with them.)
  const x = Math.max(0, Math.floor(all.x0) - 2);
  const y = Math.floor(all.y0) - 2;
  const box = { x, y, w: Math.min(width, Math.ceil(all.x1) + 2) - x, h: Math.min(room, Math.ceil(all.y1 + (phone ? 2 : 0.2 * focal))) - y };
  return { width, height: room, over: Math.max(0, -y), view, box };
}

/** A button over a part of the DHD: its box in the panel (px) and the shape it is clicked in, from the box's corner. */
export type Spot = { left: number; top: number; width: number; height: number; shape: string };

export function spotOf(view: DhdView, outline: readonly V3[]): Spot {
  const points = outline.map((p) => project(view, p));
  const b = bounds(points);
  const px = (v: number) => `${Math.round(v * 10) / 10}px`;
  return { left: b.x0, top: b.y0, width: b.x1 - b.x0, height: b.y1 - b.y0, shape: `polygon(${points.map(([x, y]) => `${px(x - b.x0)} ${px(y - b.y0)}`).join(', ')})` };
}

/** Each key's button: all it takes of its ring, so no click falls between two. */
export const keySpots = (view: DhdView, keys: readonly DhdKey[]): Spot[] => keys.map((k) => spotOf(view, keyOutline(k)));
export const domeSpot = (view: DhdView): Spot => spotOf(view, domeOutline());
