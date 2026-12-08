// Rain, snow and hail drawn drop by drop (lib/drops.ts says how many, how big and how fast; lib/glGround.ts's `drops` pass draws
// them): in columns along their fall, each place down a column holding a drop or not by its own number, so more of them fall
// as more is filled; each column at its own pace. A drop of rain is a streak, bright at its head; a flake a soft disc, swaying; a
// hailstone a disc with a faint trail. Each is a small quad of its own (the owner, 2026-12-08: "my gpu is heating up"): before, each
// pixel of the view asked which of eight possible drops it was in, five times a frame, more than all the rest of a storm's scene.
// The same drops at the same places.
// As a gust changes its slant it is never turned: it would turn about the view's middle, what falls there standing still
// while the rest swings sideways (the owner's bug, 2026-12-07: a band across the view the wind didn't touch). It falls at
// set slants, the two nearest its own at once, the drops of one going as those of the next come (`slantsOf`).
// Its slant is each place's own: a gust crosses the view as a front (lib/gusts.ts), uneven, the air aloft a little ahead, small eddies
// tumbling in it, each layer a little apart. As it comes the drops lean, race and thicken; behind it they are fewer.
// What fills the air between them is laid over all of it (`FS_AIR`): the sheet of a front, a squall's threads; on the ground, the
// splashes and the spray. The gusts there are worked out on a coarse grid (`AIR_CELL`), not at each pixel: they change slowly.
import type { Rect } from './glGround.ts';
import { MOST_LATER, TRAIL, type Gusts } from './gusts.ts';

/** Layers a pass may have. */
export const DROP_LAYERS = 4;
/** The set slants, degrees apart. */
export const SLANT_STEP = 6;
/** The rows before a column's drops come again. */
export const DROP_ROWS = 256;
/** How long a splash lasts, s. */
export const SPLASH_S = 0.26;
/** The most set slants a layer falls at at once (from level one way to straight down), and the strips of the view each is looked for in. */
export const MOST_SLANTS = 16;
const STRIPS = 8;
/** The grid the gusts are worked out on for the air, px. */
export const AIR_CELL = 32;

/** The two set slants about `angle` (degrees), and the share of the drops at each: one alone near it, both half way between them. (As the shader works them out at each drop, VS_DROPS: here for the tests.) */
export function slantsOf(angle: number): { nth: number; angle: number; share: number }[] {
  const nth = Math.floor(angle / SLANT_STEP);
  const share = Math.min(1, Math.max(0, 2 * (angle / SLANT_STEP - nth) - 0.5));
  return [{ nth, angle: nth * SLANT_STEP, share: 1 - share }, { nth: nth + 1, angle: (nth + 1) * SLANT_STEP, share }];
}

/** How far a small eddy may take a gust from its own strength. */
const EDDY = 0.7;

/** The weakest and strongest the wind may be (1: the mean wind) from `left` to `right` (px from the view's middle), no farther than `tall` px over or under it, the gusts crossing it at `pace` (s a px), `shown` of them. */
export function gustsAcross({ at, lag }: Gusts, left: number, right: number, tall: number, pace: number, shown: number): [number, number] {
  if (shown <= 0.001) return [1, 1];
  const held = (later: number) => Math.min(MOST_LATER, Math.max(-MOST_LATER, later));
  const place = (later: number) => Math.min(TRAIL.count - 1, Math.max(0, ((held(later) + TRAIL.before) * 1000) / TRAIL.every + lag));
  const about = 0.0006 * tall + 0.35;
  let [lo, hi] = [Infinity, 0];
  for (let i = Math.floor(place(Math.min(-left * pace, -right * pace) - about)); i <= Math.ceil(place(Math.max(-left * pace, -right * pace) + about)); i++) {
    lo = Math.min(lo, at[i]!);
    hi = Math.max(hi, at[i]!);
  }
  const of = (g: number, eddy: number) => 1 + (Math.max(0.1, g * (1 + eddy * 0.5 * EDDY)) - 1) * shown;
  return [of(lo, -1), of(hi, 1)];
}

/** The set slants (their numbers) that have any drops where the slant goes from `a` to `b` (degrees, either way round). */
export function slantsBetween(a: number, b: number): number[] {
  const [lo, hi] = [Math.min(a, b) / SLANT_STEP, Math.max(a, b) / SLANT_STEP];
  const out: number[] = [];
  // (+ 0: never -0.)
  for (let n = Math.ceil(lo - 0.75) + 0; n - 0.75 < hi; n++) if (n + 0.75 > lo) out.push(n);
  return out;
}

/** A part of the view: its middle, from the view's own, and how far it reaches (px). */
export type Part = { x: number; y: number; w: number; h: number };

/** The set slants a layer falls at in a part of the view, and where in it each may be: `slant`, its slant (degrees) in a wind. */
export function slantsIn(part: Part, winds: readonly (readonly [number, number])[], slant: (wind: number) => number): { nth: number; part: Part }[] {
  const found = new Map<number, [number, number]>();
  winds.forEach(([least, most], strip) => {
    for (const nth of slantsBetween(slant(least), slant(most))) found.set(nth, [found.get(nth)?.[0] ?? strip, strip + 1]);
  });
  const wide = (2 * part.w) / winds.length;
  return [...found].slice(0, MOST_SLANTS).map(([nth, [from, to]]) => ({ nth, part: { ...part, x: part.x - part.w + ((from + to) / 2) * wide, w: ((to - from) / 2) * wide } }));
}

/** The winds in each strip of a part of the view (`gustsAcross`). */
export const windsIn = ({ x, y, w, h }: Part, gusts: Gusts, pace: number, shown: number): [number, number][] =>
  Array.from({ length: shown > 0.001 ? STRIPS : 1 }, (_, i) => gustsAcross(gusts, x - w + (2 * w * i) / STRIPS, x - w + (2 * w * (i + 1)) / STRIPS, Math.abs(y) + h, pace, shown));

/** The places of a layer's drops at a set slant: its first column, how many columns, and the rows down each that cross a part of the view. */
export function placesAt(nth: number, column: number, period: number, { x, y, w, h }: Part): { first: number; columns: number; rows: number } {
  const angle = (nth * SLANT_STEP * Math.PI) / 180;
  const [cos, sin] = [Math.abs(Math.cos(angle)), Math.abs(Math.sin(angle))];
  // (A column's width more all round, as the shader's.)
  const [hx, hy] = [w + column + 2, h + column + 2];
  const across = hx * cos + hy * sin;
  const middle = (x * Math.cos(angle) + y * Math.sin(angle)) / column + 173 * nth;
  const first = Math.floor(middle - across / column);
  const along = Math.min(sin > 1e-4 ? (2 * hx) / sin : Infinity, cos > 1e-4 ? (2 * hy) / cos : Infinity);
  return { first, columns: Math.ceil(middle + across / column) - first, rows: Math.ceil(along / period) + 1 };
}

// What both programs know of the wind: the same numbers at a place.
const WIND = `
// How much it comes in sheets, how far they have swept by; the splashes, the spray.
uniform vec4 u_air;
// The ground's far edge and the horizon (px), the splashes' moment, the time (s).
uniform vec4 u_ground;
// The mean wind's slant (its tangent), how much later each px takes a gust (s), how much of the gusts shows; the gusts about now.
uniform vec4 u_wind;
uniform float u_gusts[${TRAIL.count}];
// The view's middle.
uniform vec2 u_mid;

float hash2(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}
float vnoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), f.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), f.x), f.y);
}
`;
const GUSTS = `
// The gusts, so many seconds later.
float gustAt(float later) {
  float x = clamp((later + ${TRAIL.before.toFixed(1)}) * ${(1000 / TRAIL.every).toFixed(1)} + u_wind.w, 0.0, ${(TRAIL.count - 1.001).toFixed(3)});
  int i = int(x);
  return mix(u_gusts[i], u_gusts[i + 1], x - float(i));
}
// The wind at a place (1: the mean), how gathered what falls is there (ahead of a front, thinned out behind it), and how thick with its sheets.
vec3 windAt(vec2 pos) {
  vec2 d = pos - u_mid;
  float gust = 1.0;
  float gathered = 1.0;
  if (u_wind.z > 0.001) {
    float ragged = vnoise(vec2(pos.y / 150.0, 0.21 * u_air.y)) - 0.5;
    float later = clamp(-d.x * u_wind.y - 0.0006 * d.y + 0.7 * ragged, -${MOST_LATER.toFixed(1)}, ${MOST_LATER.toFixed(1)});
    float eddy = vnoise(vec2(pos.x / 290.0 - 1.31 * u_air.y, pos.y / 230.0 + 0.17 * u_ground.w)) - 0.5;
    gust = mix(1.0, max(0.1, gustAt(later) * (1.0 + ${EDDY.toFixed(2)} * eddy)), u_wind.z);
    gathered = 1.0 + u_wind.z * clamp(2.4 * (gustAt(later + 0.35) - gustAt(later - 0.35)) * (1.0 + 0.8 * eddy), -0.45, 1.3);
  }
  float sheet = gathered * (u_air.x > 0.01 ? mix(1.0, 0.3 + 1.4 * vnoise(vec2(pos.x / 380.0 - u_air.y, pos.y / 1400.0 + 0.3 * u_air.y)), u_air.x) : 1.0);
  return vec3(gust, gathered, sheet);
}
`;

// A drop: the place its number gives it, its quad there, or nowhere (outside the view) when that place holds none.
export const VS_DROPS = `#version 300 es
precision highp float;
precision highp int;
layout(location = 0) in vec2 a_unit;
uniform vec4 u_box;
// 0 rain, 1 snow, 2 hail.
uniform int u_what;
// The layer: its columns, its drops' spacing, a drop's length and half width (px); the share of its places filled, its
// opacity, its own number, how far apart from the others the wind takes it.
uniform vec4 u_layer;
uniform vec4 u_drop;
// Each set slant it falls at: its cos and sin, its number; its drops' length against the layer's. Its places: the first column, the rows
// down each, its first drop; the part of the view they are in (its middle, how far it reaches, px). How far its four sorts of column have fallen there (px).
uniform int u_slants;
uniform vec4 u_turns[${MOST_SLANTS}];
uniform vec4 u_places[${MOST_SLANTS}];
uniform vec4 u_parts[${MOST_SLANTS}];
uniform vec4 u_fallen[${MOST_SLANTS}];
uniform float u_dpr;
${WIND}${GUSTS}
out vec2 v_at;
// Its half width, its length (a flake's: half of it), how opaque it is.
flat out vec3 v_drop;

void main() {
  gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
  v_at = vec2(0.0);
  v_drop = vec3(0.0);
  vec4 l = u_layer;
  vec4 q = u_drop;
  int s = 0;
  for (int i = 1; i < u_slants; i++) if (float(gl_InstanceID) >= u_places[i].z) s = i;
  vec4 turn = u_turns[s];
  vec4 places = u_places[s];
  vec4 part = u_parts[s];
  int nthDrop = gl_InstanceID - int(places.z);
  int rows = int(places.y);
  float c = places.x + float(nthDrop / rows);
  // (Other drops at each slant: those of two never cross at the view's middle.)
  float left = (c - 173.0 * turn.z) * l.x;
  vec2 across = turn.xy;
  vec2 along = vec2(-turn.y, turn.x);
  // The stretch of this column within that part.
  vec2 reach = part.zw + l.x + 2.0;
  vec2 from = (left + 0.5 * l.x) * across - part.xy;
  vec2 lean = mix(vec2(1.0), sign(along), abs(sign(along))) * max(abs(along), vec2(0.00001));
  vec2 one = (-reach - from) / lean;
  vec2 two = (reach - from) / lean;
  float top = max(min(one.x, two.x), min(one.y, two.y));
  float end = min(max(one.x, two.x), max(one.y, two.y));
  if (top >= end) return;
  float sorted = 4.0 * hash2(vec2(c, q.z));
  vec4 fell = u_fallen[s];
  float fallen = sorted < 1.0 ? fell.x : sorted < 2.0 ? fell.y : sorted < 3.0 ? fell.z : fell.w;
  float moved = l.y * floor(64.0 * fract(sorted)) + l.y * hash2(vec2(c, q.z + 3.0)) - fallen;
  float row = floor((top + moved) / l.y) + float(nthDrop % rows);
  float start = row * l.y - moved;
  if (start > end) return;
  vec2 id = vec2(c, mod(row, ${DROP_ROWS}.0) + 7.31 * q.z);
  float own = hash2(id);
  // (As many as there can be anywhere.)
  if (own >= q.x * 3.95) return;
  float at = hash2(id + 11.7);
  float big = 0.6 + 0.8 * hash2(id + 23.1);
  float r = l.w * (u_what == 0 ? mix(0.85, 1.15, big - 0.4) : big);
  float x = mix(r + 1.0, l.x - r - 1.0, hash2(id + 5.3));
  // Where it is down its place, its quad about there (px: its half width, over it, under it).
  float y;
  float len;
  vec3 quad;
  if (u_what == 0) {
    // (No longer in a gust: there are more of them, they are not bigger. The owner, 2026-12-07.)
    len = l.z * big * turn.w;
    y = mix(min(len, l.y - 2.0), l.y - 1.0, at);
    quad = vec3(r + 0.6 / u_dpr, len, 0.8);
  } else {
    // (A flake sways as it drifts; driven by a gale it is a streak, its middle the brightest.)
    len = u_what == 1 ? 0.5 * l.z : l.z;
    float stem = u_what == 1 ? len : 0.0;
    x += u_what == 1 && l.z < 1.0 ? sin(u_ground.w * (0.6 + 0.8 * at) + 40.0 * big) * 0.16 * l.x : 0.0;
    x = clamp(x, r + 0.5, l.x - r - 0.5);
    y = mix(r + stem + 1.0, l.y - r - stem - 1.0, at);
    quad = vec3(r + 0.7, stem + r + 0.7, stem + r + 0.7);
    if (u_what == 2) quad.y = max(quad.y, len);
  }
  vec2 p = vec2(left + x, start + y);
  vec3 wind = windAt(u_mid + p.x * across + (p.y - (u_what == 0 ? 0.5 * len : 0.0)) * along);
  // The slant there (in set ones): how much of this one it has.
  float slant = atan(u_wind.x * wind.x * (1.0 + u_wind.z * q.w)) * ${(180 / Math.PI / SLANT_STEP).toFixed(5)};
  float nth = floor(slant);
  float next = clamp(2.0 * (slant - nth) - 0.5, 0.0, 1.0);
  float share = abs(turn.z - nth) < 0.5 ? 1.0 - next : abs(turn.z - nth - 1.0) < 0.5 ? next : 0.0;
  // (Each of its drops comes and goes at its own share of this slant.)
  float shown = share > 0.0 && own < q.x * wind.z ? clamp(8.0 * (1.125 * share - own / max(q.x * wind.z, 0.0001)), 0.0, 1.0) : 0.0;
  if (shown <= 0.0) return;
  v_at = vec2(mix(-quad.x, quad.x, a_unit.x), mix(-quad.y, quad.z, a_unit.y));
  v_drop = vec3(r, len, shown * min(1.0, q.y * mix(1.0, wind.y, 0.1)));
  vec2 pos = u_mid + (p.x + v_at.x) * across + (p.y + v_at.y) * along;
  pos = (pos - u_box.xy) / u_box.zw * 2.0 - 1.0;
  gl_Position = vec4(pos.x, -pos.y, 0.0, 1.0);
}`;

export const FS_DROPS = `#version 300 es
precision highp float;
precision highp int;
in vec2 v_at;
flat in vec3 v_drop;
uniform int u_what;
uniform vec3 u_color;
uniform float u_dpr;
out vec4 o;
void main() {
  float r = v_drop.x;
  float len = v_drop.y;
  vec2 e = v_at;
  float drop;
  if (u_what == 0) {
    drop = clamp((r - abs(e.x)) * u_dpr + 0.5, 0.0, 1.0) * min(1.0, 2.0 * r * u_dpr) * smoothstep(-len, -0.15 * len, e.y) * (1.0 - smoothstep(-0.8, 0.8, e.y));
  } else {
    float stem = u_what == 1 ? len : 0.0;
    drop = (1.0 - smoothstep(r * (u_what == 1 ? 0.35 : 0.8), r + 0.7, length(vec2(e.x, max(0.0, abs(e.y) - stem))))) * (1.0 - 0.7 * min(1.0, abs(e.y) / (stem + r)) * step(1.0, stem));
    if (u_what == 2) drop = max(drop, 0.32 * clamp((0.8 * r * (1.0 + e.y / len) - abs(e.x)) * u_dpr + 0.5, 0.0, 1.0) * step(e.y, 0.0) * step(-len, e.y));
  }
  float a = drop * v_drop.z;
  if (a < 0.003) discard;
  o = vec4(u_color * a, a);
}`;

// The air over a grid of small cells: the gusts at their corners.
export const VS_AIR = `#version 300 es
precision highp float;
precision highp int;
layout(location = 0) in vec2 a_unit;
uniform vec4 u_box;
uniform vec4 u_rect;
// The grid's columns and rows.
uniform vec2 u_cells;
// How much of a violent storm's streaks (DropsLook.whips); 1 where drops fall, 0 on the ground.
uniform vec2 u_whips;
${WIND}${GUSTS}
out vec2 v_pos;
// The wind, how thick what falls is; a front's sheet, a squall's threads.
out vec4 v_wind;
void main() {
  int wide = int(u_cells.x);
  vec2 cell = vec2(float(gl_InstanceID % wide), float(gl_InstanceID / wide));
  v_pos = u_rect.xy + (cell + a_unit) / u_cells * u_rect.zw;
  vec2 d = v_pos - u_mid;
  v_wind = vec4(0.0);
  if (u_whips.y < 0.5) v_wind.xy = windAt(v_pos).xz;
  else {
    float passing = clamp(-d.x * u_wind.y - 0.0006 * d.y + 0.5 * (vnoise(vec2(v_pos.y / 520.0, 0.13 * u_air.y)) - 0.5), -${(MOST_LATER - 0.6).toFixed(1)}, ${(MOST_LATER - 0.6).toFixed(1)});
    v_wind.z = 0.13 * u_air.x * u_wind.z * clamp(0.7 * (gustAt(passing + 0.9) - gustAt(passing - 0.9)), 0.0, 1.0);
    v_wind.w = u_whips.x * u_air.x * u_wind.z * smoothstep(1.0, 2.1, 0.5 * (gustAt(passing - 0.45) + gustAt(passing + 0.45)));
  }
  vec2 p = (v_pos - u_box.xy) / u_box.zw * 2.0 - 1.0;
  gl_Position = vec4(p.x, -p.y, 0.0, 1.0);
}`;

export const FS_AIR = `#version 300 es
precision highp float;
in vec2 v_pos;
in vec4 v_wind;
uniform vec3 u_color;
${WIND}
out vec4 o;

void main() {
  vec2 d = v_pos - u_mid;
  // So many drops in a front's sheet that the fine ones run together: the air pales as it crosses, with no edge to it.
  float a = v_wind.z;
  // A violent storm's squall: all the while it blows the rain is far denser, so many fine drops driven flat that they are a mist of threads, each thinner than any near drop.
  float whip = v_wind.w;
  if (whip > 0.01) {
    // (All of them one way, the squall's: turned by the gust of each place they would wind about.)
    float lean = u_wind.x * 2.6;
    vec2 w = vec2(d.x + d.y * lean, d.y - d.x * lean) / sqrt(1.0 + lean * lean);
    float race = 6.5 * abs(u_air.y);
    float threads = smoothstep(0.58, 0.95, vnoise(vec2(w.x / 1.3, w.y / 95.0 - race))) + 0.7 * smoothstep(0.6, 0.95, vnoise(vec2(w.x / 1.1 + 57.0, w.y / 62.0 - 1.17 * race)));
    a += (1.0 - a) * whip * (0.04 + 0.23 * threads * (0.8 + 0.4 * vnoise(vec2(w.x / 420.0, w.y / 1100.0 - 0.12 * race))));
  }
  // On the ground's plane (its depth, its cells): each a splash now and then, a little crown opening as it goes.
  // (Not up by the horizon, where its depth no longer changes from a pixel to the next: a row of dashes there, the owner's bug, 2026-12-08.)
  if (u_air.z > 0.003 && v_pos.y > max(u_ground.x, u_ground.y + 60.0)) {
    float z = 620.0 / max(60.0, v_pos.y - u_ground.y);
    vec2 g = vec2(d.x * z / 30.0, z * 21.0);
    vec2 cell = floor(g);
    float own = hash2(cell + 3.1);
    float moment = u_ground.z + own;
    float life = fract(moment);
    vec2 id = cell + 0.37 * mod(floor(moment), 97.0);
    if (hash2(id) < 0.14 * u_air.z * v_wind.y) {
      vec2 e = (g - cell - 0.3 - 0.4 * vec2(hash2(id + 9.0), own)) * vec2(30.0 / z, -29.5 / (z * z));
      float r = (1.2 + 4.5 * life) / z;
      float ring = abs(length(e * vec2(1.0, 2.2)) - r);
      float jet = step(abs(e.x), 0.8 / z) * step(-5.0 / z * (1.0 - life), e.y) * step(e.y, 0.0);
      a += (1.0 - a) * (1.0 - life) * max(0.55 * smoothstep(0.9, 0.2, ring), 0.5 * jet);
    }
  }
  // The spray a downpour raises, half a metre deep over the ground: the farther, the more of it one looks through; its
  // top billowing past over the far edge.
  if (u_air.w > 0.01) {
    float billow = 0.65 * vnoise(vec2(v_pos.x / 210.0 - 1.4 * u_air.y, 0.11 * u_ground.w)) + 0.35 * vnoise(vec2(v_pos.x / 75.0 - 2.2 * u_air.y, 9.0 + 0.2 * u_ground.w));
    float deep = 1.0 - exp(-68.0 / max(40.0, v_pos.y - u_ground.y + 20.0));
    // (A squall tears more of it off, and thins it out behind.)
    float lifts = mix(1.0, clamp(v_wind.x, 0.5, 1.7), 0.7 * u_wind.z);
    float tatters = mix(1.0, 0.75 + 0.5 * vnoise(vec2(v_pos.x / 420.0 - 4.0 * u_air.y, v_pos.y / 26.0 + 3.0 * billow)), clamp(lifts - 1.0, 0.0, 1.0));
    a += (1.0 - a) * min(0.85, u_air.w * lifts) * deep * (0.7 + 0.5 * billow) * tatters * smoothstep(-16.0 - 85.0 * billow * min(1.1, lifts), 14.0, v_pos.y - u_ground.x);
  }
  if (a < 0.003) discard;
  o = vec4(u_color * a, a);
}`;

/** How many cells the air's grid has over a box. */
export const airCells = (box: Rect): [number, number] => [Math.max(1, Math.ceil(box.w / AIR_CELL)), Math.max(1, Math.ceil(box.h / AIR_CELL))];

/** Whether the gusts now leave anything in the air between the drops: a front's sheet (they rise anywhere), a squall's threads. */
export function airShows({ at }: Gusts, sheets: number, shown: number, whips: number): boolean {
  if (sheets * shown < 0.001) return false;
  // (A front's sheet under 0.3 % is not drawn.)
  for (let i = 1; i < at.length; i++) if (0.13 * 0.7 * sheets * shown * (Math.max(...at.slice(i, i + 9)) - at[i - 1]!) > 0.003) return true;
  return whips > 0.01 && Math.max(...at) > 1;
}
