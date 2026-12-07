// How the DHD is seen as the dialling panel (features/DhdFace.tsx): on a computer by someone standing at it, the gate
// behind it; on a phone from straight above, as wide as the screen. The same view places the drawing (pose.ts, glDhd.ts)
// and the buttons over its keys. Pure.
import { HEAD, KEY_HEIGHT, OVAL, around, domeOutline, keyOutline, onOval, type DhdKey } from './layout.ts';
import { ARM_END, feetAt, rimAt } from './mesh.ts';
import { poseFrom, type Pose } from './pose.ts';
import type { Rect } from '../glSurface.ts';

type V3 = readonly [number, number, number];

/** An eye over the dial: `raised` above its plane (radians), so far from its middle (m); on the screen its middle and px a metre at one metre off. */
export type DhdView = { raised: number; distance: number; cx: number; cy: number; focal: number };

/** The address book's place in the panel: from its left edge, and the air kept round it, px. */
export type Book = { left: number; width: number; air: number };

/**
 * The panel: its height (px, the Show/Hide tab with it), how much of the drawing stands above it, the view in it, the drawing's box; where the
 * address book is, on the DHD's left (null: a phone, no room there, it is over the DHD).
 */
export type DhdPanel = { width: number; height: number; over: number; view: DhdView; box: Rect; book: Book | null };

/** What the eye looks at: the dial's middle, a little above the dish. */
const AT = 0.06;

/** The eye's place and its three ways: right, up, ahead. */
function eyeFrame(v: Pick<DhdView, 'raised' | 'distance'>) {
  const [s, c] = [Math.sin(v.raised), Math.cos(v.raised)];
  return { eye: [0, AT + s * v.distance, c * v.distance] as V3, up: [0, c, -s] as V3, ahead: [0, -s, -c] as V3 };
}
/** The panel's DHD as a pose (px from the panel's top left). */
export function panelPose(v: DhdView): Pose {
  const { eye, up, ahead } = eyeFrame(v);
  return poseFrom(eye, [1, 0, 0], up, ahead, v.cx, v.cy, v.focal);
}

/** Where a place of the DHD is on the panel, px. */
export function project(v: DhdView, [x, y, z]: V3): [number, number] {
  const { eye, up, ahead } = eyeFrame(v);
  const [dy, dz] = [y - eye[1], z - eye[2]];
  const far = dy * ahead[1] + dz * ahead[2];
  return [v.cx + (v.focal * x) / far, v.cy - (v.focal * (dy * up[1] + dz * up[2])) / far];
}

/** The page's narrow layout: a phone. */
export const PHONE = 650;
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
/** The line round the head. */
export const HEAD_OUTLINE: readonly V3[] = [...RIM, ...BACK, [0, HEAD.inner.y0 + 0.09, 0]];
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

/** The address book (features/AddressBook.tsx): its width at least and at most, the air round it at least and at most (more where there is more room), px; what
 * it takes at least. */
const BOOK = { least: 210, most: 1100, air: [10, 36] } as const;
export const BESIDE = BOOK.least + 2 * BOOK.air[0];
/** The menu's left column (app.css .navMenu): how far down its buttons go when it is at the window's top, and how wide they are, px: a low window's book is beside them. */
const NAV = { down: 150, width: 32 } as const;
/**
 * Earth's grid of glyphs (app.css .buttonList): eleven buttons a row, each this big at most and at least, what is between two, and the rest of
 * the drawer's height, the red button in it, px.
 */
const GRID = { across: 11, rows: 4, key: [40, 60], gap: 8, rest: 102 } as const;

/** How big the grid's buttons are: as in the live app, smaller in a low window, so the drawer keeps to two fifths of it with its red button whole. */
export const gridKey = (height: number) => Math.floor(Math.min(GRID.key[1], Math.max(GRID.key[0], (0.4 * height - GRID.rest) / GRID.rows - GRID.gap)));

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
  const nav = height - room < NAV.down ? NAV.width : 0;
  const taken = BESIDE + nav;
  const wide = (width - (phone ? 4 : taken + 12)) / (dial.x1 - dial.x0);
  const tall = (foot: number) => (room - above - below) / (foot - dial.y0);
  let focal = Math.min(wide, tall(dial.y1));
  if (!phone) {
    // On a computer, the oval rim in front of the dial and the legs: all of them where there is room, else their tops, the
    // window's foot cutting them, rather than small keys.
    const front = bounds(RIM.map((p) => project(unit, p))).y1;
    const feet = bounds(FEET.map((p) => project(unit, p))).y1;
    focal = Math.min(wide, Math.max(tall(feet), Math.min(KEYS_WIDE / (dial.x1 - dial.x0), tall(front + LEGS_SHOWN * (feet - front)))));
  }
  // In the middle, but for the address book on its left: in a narrow window it makes room for it, its rim at least, else its dial.
  const half = focal * bounds(RIM.map((p) => project(unit, p))).x1;
  const cx = phone || width / 2 - half >= taken ? width / 2 : Math.min(taken + half, (taken + width) / 2);
  const view: DhdView = { ...how, focal, cx, cy: above - dial.y0 * focal };
  const all = bounds([...RIM, ...BACK, ...FEET].map((p) => project(view, p)));
  // (The shade round its feet with them.)
  const x = Math.max(0, Math.floor(all.x0) - 2);
  const y = Math.floor(all.y0) - 2;
  const box = { x, y, w: Math.min(width, Math.ceil(all.x1) + 2) - x, h: Math.min(room, Math.ceil(all.y1 + (phone ? 2 : 0.2 * focal))) - y };
  return { width, height: room, over: Math.max(0, -y), view, box, book: phone ? null : bookIn(Math.max(taken, cx - half), nav) };
}

/** Where the address book goes in the `free` px on the left, `nav` of them the menu's: as much of them as it can use, against what is on its right. */
export function bookIn(free: number, nav = 0): Book {
  const air = Math.round(Math.min(BOOK.air[1], Math.max(BOOK.air[0], 0.04 * free)));
  const width = Math.min(BOOK.most, Math.floor(free) - nav - 2 * air);
  return { left: Math.floor(free) - air - width, width, air };
}

/** The address book beside the grid of glyphs (Earth's), and where the grid begins when it must make room for it (null: in the middle, as ever); null on a phone. */
export function besideGrid(width: number, height: number): { book: Book; from: number | null } | null {
  if (width < PHONE) return null;
  const free = (width - GRID.across * (gridKey(height) + GRID.gap)) / 2 - 6;
  return { book: bookIn(Math.max(free, BESIDE)), from: free < BESIDE ? BESIDE : null };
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
