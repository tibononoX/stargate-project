// The puddle jumper of jumper.ts drawn for the 3D model viewer (models/ModelViewer.tsx), in the trees' painterly light (the owner's choice for
// the 3D world, 2026-12-10): soft and wrapped, warm where the sun is, cool and sky-lit in the shade, the ground's own light from under. Its
// plates are real relief; here its paint, after the show's films of the set piece, kept clean (`PAINT`, `METAL`): a little verdigris in places and rust in
// others, brushed on, grained, its own fine bumps, rubbed to a thin pale line along each plate's edge (`rubbed`), over a hammered ground in what is sunk in
// it (`hammered`); a wall darker to its foot. Its inside is drawn only from where it shows (jumper.ts `seen`); its picture from the sun kept while nothing moves.
// Its ramp is drawn turned about its hinge (`turn`), its pods' parts each where it is on its way out (`pods`, pods.ts). Its cabin and the ramp's inner side are lit by its own lamps (`power`, the cockpit's and the aft cabin's each apart, each room's kept in it: they, the console and
// the engines' faces glow; those on its walls light what is by them, room.ts) and by what reaches them of the day: the sky's and the ground's light as much as they see of it through the doorway over
// the ramp and through the windshield, or past the hull (each outline's own share of it, Lambert's), the sun where nothing stands in its way (a
// picture of the ship drawn from the sun, its depths). Its nozzles glow once its pods are out, a soft light round each seen from behind. The glass mirrors the sky more the flatter one looks along it. On the trees' grass, its
// shadow laid on it (planar, by the stencil).
// In Play in 3D (docs/jumper-plan/09-flight.md) it is drawn into the scene's own context (`inWorld`: `prepare`, `drawIn`, `cast`): where it is parked on the
// chart, no grass nor stencil of its own, its shadow in the land's maps; lit as the land is (docs/real-sky-plan/05; its program compiled with `WORLD`): what
// its colours reflect (sRGB made linear) under the world's light, the star's where it falls, the sky's as much as a face looks up, the sunlit ground's as
// much as it looks down, its own lamps and glows in lux and cd/m² as the eye is open (bright at night, faint by day), all through the eye's curve once a
// pixel (light.ts LAND_SEEN_GLSL `asSeen`). The viewer keeps its own fixed day.
import { requestProgram, type ProgramRef } from '../../lib/glProgram.ts';
import { GL_ATTRIBUTES, releaseSurface, surfaceFor, type Surface } from '../../lib/glSurface.ts';
import { viewMatrix, type TreeEye } from '../trees/glTrees.ts';
import { LEAF, LEAN, PASSAGE, THICK } from './bulkhead.ts';
import { BULKHEAD, FLOOR, LAMPS, SPOTS } from './cabin.ts';
import { DIMMERS } from './controls.ts';
import { dimmersAt } from './dash.ts';
import { ALL, HEADLIGHT, NONE, WINDSHIELD, leafAt, podAt, seen, type Jumper, type Seen } from './jumper.ts';
import { COLOURS, CORNERS, MAT, SPLIT, STRIDE, WORN, indexed } from './mesh.ts';
import { GLYPH_UP, glyphOutlines } from './windshield.ts';
import { LIGHTS } from './engine.ts';
import { across, podPlaces, type Place } from './pods.ts';
import { weaponAt } from './weapons.ts';
import { DOOR, RAMP, REAR_SUNK, TILE, doorway, rampAt, rearSurface } from './ramp.ts';
import { SHAPE, ends } from './shape.ts';
import { DITHER_GLSL } from '../camera/globeGlsl.ts';
import { LAND_SEEN_GLSL } from '../camera/light.ts';
import { GATE_LAMPS_GLSL } from '../camera/lamps.ts';
import { WORLD_CORNER_GLSL } from '../camera/glsl.ts';

type V3 = readonly [number, number, number];
type Part = { vao: WebGLVertexArrayObject; buffer: WebGLBuffer; order: WebGLBuffer; count: number };

/** The grass it stands on (camera/world.ts COLORS `grass`), its material, how far it reaches, m. */
const GRASS: V3 = [0.446, 0.529, 0.281];
const GROUND = 20;
const GROUND_REACH = 90;

const f = (v: number) => (Number.isInteger(v) ? `${v}.0` : `${v}`);
/**
 * How much its paint varies, of what it did after the show's films (the owner, 2026-12-13: "make the jumper's texture more uniform, clean", then "Just
 * add a bit more grain/roughness to it so it doesn't look fully flat and plain"): its broad patches gone green or rusty, its brushing, its grain (fine,
 * and a coarser one that still shows from a few metres), how much grimier it is low down; how much its plates' edges are rubbed and how unevenly; how
 * hammered what is sunk in it is; 1 each as it was. `rough`: how much its paint's own fine bumps turn the light (none before). `METAL`: the same of the
 * inside's plating ("And in the interior plating too").
 */
export const PAINT = { patches: 0.25, brush: 0.25, grain: 0.7, grime: 0.2, rubbed: 0.6, uneven: 0.4, hammered: 0.4, rough: 0.3 };
export const METAL = { patches: 0.2, brush: 0.3, grain: 0.6, rough: 0.15 };
/**
 * The picture of the glyphs raised on the windshield's frame (windshield.ts `glyphOutlines`), white where one is: the part of the face's plane it covers
 * (across, its port side +, and up it from the lip: m) and how many pixels across and up (some 1.2 mm each).
 */
const GLYPH_BOX = { x0: -1.26, v0: 1.6, wide: 2.52, high: 2.16, px: [2048, 1756] } as const;
function glyphPicture(): Uint8Array {
  const [w, h] = GLYPH_BOX.px;
  const canvas = new OffscreenCanvas(w, h);
  const c = canvas.getContext('2d')!;
  c.fillStyle = '#000';
  c.fillRect(0, 0, w, h);
  c.fillStyle = '#fff';
  const at = ([x, v]: readonly [number, number]): [number, number] => [((x - GLYPH_BOX.x0) / GLYPH_BOX.wide) * w, ((v - GLYPH_BOX.v0) / GLYPH_BOX.high) * h];
  for (const { outline, hole } of glyphOutlines()) {
    c.beginPath();
    for (const ring of hole ? [outline, hole] : [outline]) ring.forEach((p, k) => (k ? c.lineTo(...at(p)) : c.moveTo(...at(p))));
    c.fill('evenodd');
  }
  const rgba = c.getImageData(0, 0, w, h).data;
  return Uint8Array.from({ length: w * h }, (_, k) => rgba[k * 4]!);
}
const vec = (v: readonly number[]) => `vec${v.length}(${v.map(f).join(', ')})`;
/** The way's corners of an outline with cut upper corners: its foot, its sides, its head, the step in its middle left out. */
const six = <T,>(o: readonly T[]): T[] => [0, 1, 2, 3, 8, 9].map((i) => o[i]!);
const REAR = rearSurface();
/** The doorway, as light comes in by it; the windshield's opening; the hull's back, as the ramp under it sees it (its pods' panels, the hood). */
const OPENINGS = (() => {
  const e = ends();
  const way = six(doorway()).map(([x, v]) => REAR.at(x, v, -REAR_SUNK));
  const [deep, at] = [0.115, WINDSHIELD.origin];
  const pane = ([[-1.08, 2], [1.08, 2], [1.08, 2.9], [0.6, 3.5], [-0.6, 3.5], [-1.08, 2.9]] as const).map(([x, v]) => [x - deep * e.faceOut[0], at[1] + WINDSHIELD.up[1] * v - deep * e.faceOut[1], at[2] + WINDSHIELD.up[2] * v - deep * e.faceOut[2]]);
  const side = [[1.55, 0, e.rearAt(0)], [1.8, 0.63, e.rearAt(0.63) - 0.3], [1.72, 1.4, e.rearAt(1.4) - 0.1], [0.98, 2.46, e.rear]] as const;
  const back = [...side, [0, SHAPE.tall, e.rear] as const, ...[...side].reverse().map(([x, y, z]) => [-x, y, z] as const)];
  const list = (name: string, pts: readonly (readonly number[])[]) => `const vec3 ${name}[${pts.length}] = vec3[${pts.length}](${pts.map((p) => vec(p.map((c) => Number(c.toFixed(4))))).join(', ')});`;
  return [list('WAY', way), list('GLASS', pane), list('BACK', back), list('SPOT', SPOTS)].join('\n');
})();
/** The middles of the windshield's opening and of the doorway over the ramp, for what of the day comes in by each across the wall between its rooms. */
const [GLASS_MIDDLE, WAY_MIDDLE] = (() => {
  const e = ends();
  const at = WINDSHIELD.origin;
  const glass = [at[0] - 0.115 * e.faceOut[0], at[1] + WINDSHIELD.up[1] * 2.75 - 0.115 * e.faceOut[1], at[2] + WINDSHIELD.up[2] * 2.75 - 0.115 * e.faceOut[2]].map((c) => Number(c.toFixed(3)));
  const way = six(doorway()).map(([x, v]) => REAR.at(x, v, -REAR_SUNK));
  return [glass, [0, 1, 2].map((a) => Number((way.reduce((m, p) => m + p[a]!, 0) / way.length).toFixed(3)))];
})();
/** How wide the small lamps' beams are: 26° either side of straight down, dying out by 30. */
const BEAM = [30, 26].map((a) => Number(Math.cos((a * Math.PI) / 180).toFixed(4)));
/** The doorway's frame in the rear's own numbers: half its width, its foot, its head. */
const FRAME = (() => {
  const w = doorway();
  return { half: w[1]![0], foot: w[1]![1], head: w[3]![1] };
})();
/** The picture drawn from the sun: so many px square. */
const SUN_PX = 2048;
/**
 * The sun's picture of it (its depths): its lookup off the surface by 4 mm and so much more as the sun grazes it (m); drawn again in the scene only as the
 * sun's way in its own frame changes by more than `step` (each of its parts), not with every beat's last digits as the chart moves under it in flight (the
 * owner, 2026-12-14, flying to a moon: "lights flickering", its windshield frame's band lit and shaded from one frame to the next).
 */
export const SUN_SHADOW = { slope: 0.012, step: 1e-3 } as const;
const SUN_SLOPE = SUN_SHADOW.slope;

const vsOf = (world: boolean) => `#version 300 es
precision highp float; precision highp int;
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec3 a_colour;
layout(location = 3) in vec4 a_local;
layout(location = 4) in vec3 a_how;
uniform mat4 u_view;
uniform mat4 u_light;
uniform int u_pass;
uniform vec3 u_sun;
uniform float u_lift;
// The ramp's hinge (how high, how far along), then the cosine and the sine of how far it is turned down (1 and 0 for all the rest).
uniform vec4 u_turn;
// Where a part of a pod is, from where it is shut (no elsewhere for all the rest).
uniform mat4 u_place;
// A nozzle's glow: a picture held up to the eye, its right and its up.
uniform vec3 u_right; uniform vec3 u_up;
out vec3 v_normal; out vec3 v_colour; out vec3 v_at; out vec3 v_hull; out vec3 v_world; out vec4 v_local; flat out vec3 v_how;
${world ? `// In the world: its own frame to the chart's (parkedMatrix), where it is there, and the air before it from the eye (glsl.ts round_).
uniform mat4 u_park;
out vec3 v_chart;
${WORLD_CORNER_GLSL}
` : ''}vec3 turned(vec3 d) { return vec3(d.x, d.y * u_turn.z + d.z * u_turn.w, d.z * u_turn.z - d.y * u_turn.w); }
void main() {
  v_normal = mat3(u_place) * turned(a_normal); v_colour = a_colour; v_at = a_at; v_local = a_local; v_how = a_how;
  vec3 hinge = vec3(0.0, u_turn.xy);
  v_hull = (u_place * vec4(hinge + turned(a_at - hinge), 1.0)).xyz;
  vec3 q = v_hull + vec3(0.0, a_how.x > ${GROUND - 0.5} ? 0.0 : u_lift, 0.0);
  if (u_pass == 4) q += u_right * a_local.x * a_local.z + u_up * a_local.y * a_local.w;
  v_world = q;
  // From the sun.
  if (u_pass == 3) { gl_Position = u_light * vec4(v_hull, 1.0); return; }
${world ? '  v_chart = (u_park * vec4(q, 1.0)).xyz;\n  round_(v_chart);\n' : ''}  // Its shadow: laid on the ground along the sun.
  if (u_pass == 1) q = vec3(q.x - u_sun.x / u_sun.y * q.y, 0.002, q.z - u_sun.z / u_sun.y * q.y);
  gl_Position = u_view * vec4(q, 1.0);
}`;

// Pass 0 its colours, 1 its shadow, 2 its glass, 3 its depths from the sun, 4 its nozzles' glow.
/** How much light its lamps overhead and those by them give, lux to a unit of their terms in the shader (some 300 lux on its floor, its beams' pools more). */
const LAMP_LUX = 1000;
/** How bright what glows of it is, cd/m²: its lamps' tubes and sheets, its beacon, its nozzles, its headlight (a lamp's diffuser to an LED's). */
const GLOWS = { lamp: 4000, beacon: 3000, engine: 20000, head: 20000 } as const;
/**
 * What of its lit parts goes with which of its lamps (camera/jumperHere.ts lampsAsked): over `roof` (m over its floor), with the lamps overhead of its room
 * (its hung lamps, its ceiling's); in the cockpit forward of `dash.along` (m from the bulkhead) and under `dash.high`, with its dashboard (its desks, its
 * console, the dash); the rest, its bays' lamps in both rooms and the cockpit's white panels on the walls, with its side lamps.
 */
export const COCKPIT_GLOWS = { roof: 1.75, dash: { along: 1.9, high: 1.1 } } as const;
/**
 * The side lamps a tad warmer (the owner, 2026-12-14: "make the side lights a tad warmer"): their light's colour (before, 1, 0.85, 0.65); their faces' own
 * colour (room.ts WARM, the white panels) times `face`.
 */
/** Its dimmers in its own frame, and their pointers' colour (a lit cream, as the desks' bright edges). */
const DIALS = dimmersAt(FLOOR, BULKHEAD);
const DIAL_POINTER: V3 = [0.95, 0.92, 0.8];
/** A dimmer set so (0 all down, 1 all up) as its pointer's turn, radians. */
export const dialTurn = (v: number) => DIMMERS.up + DIMMERS.sweep * (1 - Math.min(1, Math.max(0, v)));
export const SIDE_WARM = { light: [1, 0.8, 0.57] as V3, face: [1, 0.94, 0.84] as V3 } as const;
const fsOf = (world: boolean) => `#version 300 es
precision highp float; precision highp int; precision highp sampler2DShadow;
${world ? '#define WORLD' : ''}
in vec3 v_normal; in vec3 v_colour; in vec3 v_at; in vec3 v_hull; in vec3 v_world; in vec4 v_local; flat in vec3 v_how;
uniform int u_pass; uniform vec3 u_sun; uniform vec3 u_shipEye; uniform vec2 u_power; uniform vec2 u_panels; uniform float u_drive; uniform float u_glow; uniform float u_door; uniform float u_head; uniform float u_lift;
// The ramp's outline where it is now; what the sun sees of the ship (its depths), and how a place of the hull is put on that.
uniform vec3 u_lid[6]; uniform mat4 u_light; uniform sampler2DShadow u_lit; uniform vec4 u_turn;
// The picture of the windshield frame's glyphs.
uniform sampler2D u_glyphs;
uniform highp int u_zero;
#ifdef WORLD
// The world's light (light.ts starLight, groundLight), as the eye is open: the star's on a face turned to it, after the air; the whole sky's on level
// ground; what the sunlit ground round about sends up onto a face turned down; how much one cd/m² is of it (the eye's exposure: glSky360.ts SUN_CD).
uniform vec3 u_direct; uniform vec3 u_ambient; uniform vec3 u_groundLight; uniform float u_cd;
${LAND_SEEN_GLSL}
// Where a place of it is on the chart, and the air before it from the eye: what it leaves of the light by colour and what it adds, how much of the sun
// the land leaves there (glsl.ts round_).
in vec3 v_chart; in vec4 v_air; in vec4 v_shine;
uniform mat4 u_park; uniform vec3 u_eyeAt;
// (Far out, where the drawing's origin is on the chart: camera/farOrigin.ts. None near.)
uniform vec3 u_away;
${GATE_LAMPS_GLSL}
// The place's lamps on a face of it, as on all else (lamps.ts: his flashlight, the gate's light), the way it faces turned into the chart's; the gate's light
// where it truly is on the chart, far out too.
vec3 lamps_(vec3 n) { return lampsOn(v_chart + u_away, v_chart - u_eyeAt, mat3(u_park) * n, 0.0); }
// Through the air before it, as the land: what it leaves of its light and what it adds, then the eye's curve. Its second: how much of what is behind it
// it hides (the glass: what is seen through it has its own air already); what glows on its own, its air left out, as the gate's lights.
${DITHER_GLSL}vec3 seen_(vec3 x, float shows) { return dithered(asSeen(x * v_shine.rgb + v_air.rgb * shows)); }
// (Its lamps' light, lux, as the eye takes it; what glows, cd/m², the same.)
#define LUX(x) ((x) * ${f(LAMP_LUX / Math.PI)} * u_cd)
#define CD(x) ((x) * u_cd)
#else
// The day's light where it stands (1 each in the viewer: its own day) and how much of it comes from the sun (1: a clear day's share; 0: none).
uniform vec3 u_day; uniform float u_strong;
#endif
out vec4 o;
${OPENINGS}
float h(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float vn2(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h(i), h(i + vec2(1, 0)), f.x), mix(h(i + vec2(0, 1)), h(i + vec2(1, 1)), f.x), f.y); }
float fbm(vec2 p) { return 0.55 * vn2(p) + 0.3 * vn2(p * 2.03 + 7.1) + 0.15 * vn2(p * 4.1 + 3.3); }
float h3(vec3 p) { return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
float vn3(vec3 p) { vec3 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(h3(i), h3(i + vec3(1, 0, 0)), f.x), mix(h3(i + vec3(0, 1, 0)), h3(i + vec3(1, 1, 0)), f.x), f.y),
             mix(mix(h3(i + vec3(0, 0, 1)), h3(i + vec3(1, 0, 1)), f.x), mix(h3(i + vec3(0, 1, 1)), h3(i + vec3(1, 1, 1)), f.x), f.y), f.z); }
float fbm3(vec3 p) { return 0.55 * vn3(p) + 0.3 * vn3(p * 2.03 + 7.1) + 0.15 * vn3(p * 4.1 + 3.3); }
#ifdef WORLD
// The sky a way looks at, and the ground under the skyline, as bright as each lights level ground (a white ground's radiance: the sky's as even).
vec3 sky(vec3 d) { return mix(u_groundLight, u_ambient, smoothstep(-0.04, 0.04, d.y)); }
// The light a face open all round takes: the sky's as much as it looks up, the sunlit ground's as much as it looks down.
vec3 open_(vec3 n) { return u_ambient * (0.5 + 0.5 * n.y) + u_groundLight * (0.5 - 0.5 * n.y); }
// Its paint in the world's light: what it reflects of the sky's, the ground's and the star's where it falls, a dull gloss of the star and of the sky.
vec3 paint(vec3 col, vec3 n, float sheen) {
  vec3 v = normalize(u_shipEye - v_world);
  float nl = dot(n, u_sun);
  vec3 lit = reflects(col) * (open_(n) + u_direct * max(nl, 0.0) * v_shine.w + lamps_(n));
  lit += sheen * (u_direct * 0.07 * pow(max(dot(n, normalize(v + u_sun)), 0.0), 36.0) * step(0.0, nl) * v_shine.w + sky(reflect(-v, n)) * 0.25 * pow(1.0 - max(dot(n, v), 0.0), 5.0));
  return seen_(lit, 1.0);
}
#else
// The sky a way looks at, and the grass under the skyline.
vec3 sky(vec3 d) {
  return (d.y > 0.0 ? mix(vec3(0.8, 0.88, 0.95), vec3(0.4, 0.58, 0.9), pow(d.y, 0.6)) : mix(vec3(0.62, 0.68, 0.52), vec3(0.34, 0.41, 0.23), min(1.0, -d.y * 3.0))) * u_day;
}
// The day's light on a surface: the sun warm, the shade lit by the sky from above and by the ground from under.
vec3 paint(vec3 col, vec3 n, float sheen) {
  float nl = dot(n, u_sun);
  float d = u_strong * smoothstep(-0.08, 0.6, nl) * smoothstep(-0.05, 0.12, u_sun.y);
  vec3 around = mix(vec3(0.33, 0.33, 0.25), vec3(0.38, 0.47, 0.66), smoothstep(-0.7, 0.5, n.y));
  vec3 lit = mix(col * around, col * vec3(1.27, 1.2, 0.98), d) * u_day;
  vec3 v = normalize(u_shipEye - v_world);
  lit += sheen * (vec3(1.0, 0.96, 0.85) * pow(max(dot(n, normalize(v + u_sun)), 0.0), 36.0) * d * 0.2 * u_day + sky(reflect(-v, n)) * 0.09 * pow(1.0 - max(dot(n, v), 0.0), 3.0));
  float lum = dot(lit, vec3(0.3, 0.59, 0.11)); lit = mix(vec3(lum), lit, 1.08);
  return pow(max(lit, 0.0), vec3(0.9));
}
#endif
// Its cell's edges: a wall darker to its foot; on a face, shade at the foot of a wall, a plate's rim worn pale, a seam a thin line.
vec3 marked(vec3 col, float kind, float gap, float fine) {
  // (A carved line: dark at its bottom, a pale lip just beside it.)
  if (kind > 2.5) return col * (1.0 - 0.8 * fine * smoothstep(0.024, 0.01, gap)) * (1.0 + 0.14 * fine * smoothstep(0.024, 0.034, gap) * smoothstep(0.058, 0.034, gap));
  if (kind > 1.5) return col * (1.0 + 0.2 * mix(0.4, 1.0, fine) * smoothstep(0.028, 0.004, gap));
  if (kind > 0.5) return col * (1.0 - 0.46 * smoothstep(0.055, 0.0, gap));
  return col;
}
vec3 edged(vec3 col) {
  float f = v_how.y;
  if (f < -0.5) return col * mix(0.6, 0.95, clamp(v_local.y / max(v_local.w, 1e-4), 0.0, 1.0));
  float corners = floor(f / ${CORNERS}.0); f -= corners * ${CORNERS}.0;
  float way = floor(f / ${SPLIT}.0); f -= way * ${SPLIT}.0;
  vec2 at = v_local.xy, to = v_local.zw - v_local.xy;
  float across = way < 1.5 ? abs(at.x * v_local.w - at.y * v_local.z) : abs(at.x * v_local.w + at.y * v_local.z - v_local.z * v_local.w);
  float span = length(v_local.zw);
  float gap[5] = float[5](at.x, to.x, at.y, to.y, across / span);
  // (Thin lines fade where a pixel is wider than they are.)
  float fine = clamp(0.03 / max(fwidth(v_local.x) + fwidth(v_local.y), 1e-5), 0.0, 1.0);
  for (int k = 0; k < 5; k++) { col = marked(col, mod(f, 4.0), gap[k], fine); f = floor(f / 4.0); }
  // A slanted wall through a corner of the cell: bottom left, bottom right, top right, top left.
  float slant[4] = float[4](at.x * v_local.w + at.y * v_local.z, to.x * v_local.w + at.y * v_local.z, to.x * v_local.w + to.y * v_local.z, at.x * v_local.w + to.y * v_local.z);
  for (int k = 0; k < 4; k++) { col = marked(col, mod(corners, 4.0), slant[k] / span, fine); corners = floor(corners / 4.0); }
  return col;
}
// How big a pixel is on the ship here, m.
float pixel() { return max(length(dFdx(v_at)), length(dFdy(v_at))); }
// A grain, so much of it: a fine one close by, a coarser one that still shows from a few metres; each fading where a pixel is wider than it.
vec3 grained(vec3 col, float much) {
  float px = pixel();
  col *= 1.0 + 0.16 * much * (vn3(v_at * 60.0) - 0.5) * smoothstep(0.012, 0.004, px);
  return col * (1.0 + 0.07 * much * (vn3(v_at * 17.0 + 4.0) - 0.5) * smoothstep(0.04, 0.014, px));
}
// The hull's paint, as the show's films of the set piece have it, kept clean (\`PAINT\`): an olive brown gone a little verdigris in places and rusty in
// others, in broad soft patches, brushed on in smaller ones, grained; a little grimier low down.
vec3 worn(vec3 col) {
  float green = fbm3(v_at * 1.3 + 3.1), rust = fbm3(v_at * 1.7 + 17.3), brush = fbm3(v_at * vec3(6.0, 11.0, 7.0) + 5.0);
  col *= mix(vec3(1.0), vec3(0.87, 0.97, 0.95), ${f(PAINT.patches)} * smoothstep(0.44, 0.72, green + 0.4 * (brush - 0.5)));
  col *= mix(vec3(1.0), vec3(1.09, 1.0, 0.9), ${f(PAINT.patches)} * smoothstep(0.46, 0.72, rust + 0.5 * (brush - 0.5)));
  col *= 1.0 + ${f(0.32 * PAINT.brush)} * (brush - 0.5);
  col = grained(col, ${f(PAINT.grain)});
  return col * mix(${f(1 - 0.14 * PAINT.grime)}, 1.0, smoothstep(0.0, 1.1, v_at.y));
}
// The inside's metal, as the films of the set have it, kept clean (\`METAL\`): a dull bronze gone a little green in soft patches and golden in others,
// brushed on, grained.
vec3 patina(vec3 col) {
  float brush = fbm3(v_at * vec3(9.0, 15.0, 9.0) + 5.0), green = fbm3(v_at * 2.3 + 11.0) + 0.35 * (brush - 0.5), gold = fbm3(v_at * 2.9 + 23.0) + 0.4 * (brush - 0.5);
  col *= mix(vec3(1.0), vec3(0.89, 0.97, 0.94), ${f(METAL.patches)} * smoothstep(0.42, 0.7, green));
  col *= mix(vec3(1.0), vec3(1.08, 1.0, 0.87), ${f(METAL.patches)} * smoothstep(0.45, 0.72, gold));
  return grained(col * (1.0 + ${f(0.32 * METAL.brush)} * (brush - 0.5)), ${f(METAL.grain)});
}
// A plate's edge so far in from it (m): its paint rubbed off in a thin pale line, here more, there hardly, and thinner a little way in.
vec3 rubbed(vec3 paint, float in_) {
  float px = pixel(), much = mix(0.5, vn3(v_at * 5.0), ${f(PAINT.uneven)}), fine = mix(0.5, vn3(v_at * 45.0), ${f(PAINT.uneven)});
  float wide = mix(0.0015, 0.006, much * much) * (0.6 + 0.8 * fine);
  float line = smoothstep(wide + 0.5 * px, wide - 0.5 * px - 0.0005, in_) * min(1.0, 1.6 * wide / px);
  vec3 bare = vec3(0.6, 0.53, 0.39);
  return mix(paint, bare, ${f(PAINT.rubbed)} * clamp(line * (0.45 + 0.5 * much) + 0.16 * smoothstep(${f(WORN)}, 0.0, in_) * (0.3 + much), 0.0, 1.0));
}
// The ground of what is sunk in the hull: hammered, bumps of a centimetre or two (\`fine\` 1), or a paint's own, so many times smaller; so much. How high
// it is, then the way out of it.
float beaten(vec3 p) { return 0.65 * vn3(p * 62.0) + 0.35 * vn3(p * 125.0 + 9.0); }
vec3 hammered(vec3 n, float fine, float much) {
  float there = smoothstep(0.011 / fine, 0.003 / fine, pixel());
  if (there <= 0.0) return n;
  vec3 p = v_at * fine;
  float e = 0.004, at = beaten(p);
  vec3 slope = vec3(beaten(p + vec3(e, 0.0, 0.0)), beaten(p + vec3(0.0, e, 0.0)), beaten(p + vec3(0.0, 0.0, e))) - at;
  slope -= n * dot(slope, n);
  return normalize(n - slope * there * much);
}
// The light of an even sky over an outline seen from a place: one edge's part of it, then how much of all that a surface faces that is, 0 to 1
// (where the outline dips under what it faces, as a ball as big would, cut by its horizon).
vec3 edgeLight(vec3 a, vec3 b) { a = normalize(a); b = normalize(b); float c = clamp(dot(a, b), -0.9999, 0.9999); return cross(a, b) * (acos(c) / (6.2832 * sqrt(1.0 - c * c))); }
float faced(vec3 light, vec3 n) { float l = length(light); return max((l * l + dot(light, n)) / (l + 1.0), 0.0); }
vec3 through(int which, vec3 p) {
  vec3 sum = vec3(0.0), mid = vec3(0.0); int n = which == 2 ? 9 : 6;
  for (int k = 0; k < n + u_zero; k++) {
    int j = (k + 1) % n;
    vec3 a = which == 0 ? WAY[k] : which == 1 ? GLASS[k] : which == 2 ? BACK[k] : u_lid[k], b = which == 0 ? WAY[j] : which == 1 ? GLASS[j] : which == 2 ? BACK[j] : u_lid[j];
    sum += edgeLight(a - p, b - p); mid += a - p;
  }
  return dot(sum, mid) < 0.0 ? -sum : sum;
}
// How much of the sun reaches a place inside or on the ramp, past the ship itself: soft over a centimetre or two, and none by the half of it that is
// in a corner, where what it is seen beside can't be told from what is over it. (What touches it, or is 2 mm behind it, is over it too: else a thin
// bright line runs down each corner.) Off the surface the more as the sun grazes it (its slope's), else a face nearly along its light flickers lit and
// shaded from one picture to the next (in flight, seen by its windshield's frame: "lights flickering").
// The top of one of its dimmers: dark, its pointer bright where it is turned to (u_dials, radians from across the desk; controls.ts DIMMERS).
uniform vec3 u_dials;
vec3 dialTop(vec3 col, vec3 p) {
  vec3 at_[3] = vec3[3](${DIALS.map((d) => vec(d.at)).join(', ')});
  vec3 out_[3] = vec3[3](${DIALS.map((d) => vec(d.out)).join(', ')});
  vec3 across_[3] = vec3[3](${DIALS.map((d) => vec(d.across)).join(', ')});
  for (int k = 0; k < 3; k++) {
    vec3 d = p - at_[k];
    if (dot(d, d) > ${f(DIMMERS.r * DIMMERS.r * 1.5)}) continue;
    float x = dot(d, across_[k]), y = dot(d, cross(out_[k], across_[k]));
    float off = abs(mod(atan(y, x) - u_dials[k] + 3.14159265, 6.2831853) - 3.14159265);
    float pointer = (1.0 - smoothstep(0.16, 0.3, off)) * smoothstep(${f(DIMMERS.r * 0.2)}, ${f(DIMMERS.r * 0.35)}, length(vec2(x, y)));
    return mix(col, ${vec(DIAL_POINTER)}, pointer);
  }
  return col;
}
float sunny(vec3 p, vec3 n) {
  float graze = sqrt(max(0.0, 1.0 - dot(n, u_sun) * dot(n, u_sun)));
  vec3 q = (u_light * vec4(p + n * (0.004 + ${f(SUN_SLOPE)} * graze), 1.0)).xyz * 0.5 + 0.5;
  float sum = 0.0;
  for (int k = 0; k < 9; k++) sum += texture(u_lit, vec3(q.xy + vec2(k % 3 - 1, k / 3 - 1) * ${f(1.6 / SUN_PX)}, q.z + 0.0002));
  return clamp(sum / 3.6 - 1.5, 0.0, 1.0);
}
// Its place in the rear's own numbers: across, up it, out of it.
vec3 onRear(vec3 p) { vec3 d = p - ${vec(REAR.at(0, 0, 0))}; return vec3(p.x, dot(d, ${vec(REAR.at(0, 1, 0).map((c, i) => c - REAR.at(0, 0, 0)[i]!))}), dot(d, ${vec(REAR.out(0, 0))})); }
// How far fore of the middle of the wall between its two rooms a place is.
float fore(vec3 p) { return (p.z + ${f(LEAN)} * (p.y - ${f(FLOOR)}) - ${f(Number((BULKHEAD + PASSAGE.high * LEAN - THICK / 2).toFixed(4)))}) * ${f(Number((1 / Math.hypot(1, LEAN)).toFixed(4)))}; }
// How much a place facing \`n\` sees of what is on the other side of that wall: all on its own side, else only through its doorway, as far as its door is open
// (its leaves slide apart from the middle). In the wall (its lining, its leaves) the side it faces is the side it is on. Each room keeps its own light.
float side(vec3 p, vec3 n) { float a = fore(p); return abs(a) < ${f(Number((THICK / 2 + 0.01).toFixed(4)))} ? dot(n, ${vec([0, Number((LEAN / Math.hypot(1, LEAN)).toFixed(4)), Number((1 / Math.hypot(1, LEAN)).toFixed(4))])}) : a; }
// How far the lamps of the room a place is in are lit: the cockpit's, or the aft cabin's (and what is aft of that, the ramp).
float mine(vec3 p, vec3 n) { return side(p, n) >= 0.0 ? u_power.x : u_power.y; }
// How far its side lamps (the lamps of its bays and their grooves, in both rooms; the cockpit's white panels) and its dashboard (its desks, its console,
// the dash) are lit, apart from its lamps overhead (ShipLook panels; the owner: "Side lamps from the aft should be part of the same group as cockpit side
// lights"); the aft cabin has no dashboard: its pale light, as its own lamps overhead.
vec2 panels(vec3 p, vec3 n) { return side(p, n) >= 0.0 ? u_panels : vec2(u_panels.x, u_power.y); }
// The second channel of the light near the walls: in the cockpit its desks' pale blue; in the aft cabin its grooves', warm, with its lamps overhead.
vec3 paleOf(vec3 p, vec3 n) { return side(p, n) >= 0.0 ? vec3(0.72, 0.95, 1.1) : vec3(1.0, 0.9, 0.74); }
// How far what glows there is lit: up in its roof with the lamps overhead of its room; in the cockpit low and forward with its dashboard; else with its
// side lamps.
float glowing(vec3 p, vec3 n) {
  bool fore = side(p, n) >= 0.0;
  if (p.y > ${f(Number((FLOOR + COCKPIT_GLOWS.roof).toFixed(4)))}) return fore ? u_power.x : u_power.y;
  return fore && p.z > ${f(Number((BULKHEAD + COCKPIT_GLOWS.dash.along).toFixed(4)))} && p.y < ${f(Number((FLOOR + COCKPIT_GLOWS.dash.high).toFixed(4)))} ? u_panels.y : u_panels.x;
}
// The side lamps' light: a warm white, warmer than the lamps overhead (the owner: "make the side lights a tad warmer").
const vec3 SIDE_WARM = ${vec(SIDE_WARM.light)};
// What glows there tinted: the side lamps' warmer, the rest as they are.
vec3 glowTint(vec3 p, vec3 n) {
  bool fore = side(p, n) >= 0.0;
  bool roof = p.y > ${f(Number((FLOOR + COCKPIT_GLOWS.roof).toFixed(4)))};
  bool dash = fore && p.z > ${f(Number((BULKHEAD + COCKPIT_GLOWS.dash.along).toFixed(4)))} && p.y < ${f(Number((FLOOR + COCKPIT_GLOWS.dash.high).toFixed(4)))};
  return roof || dash ? vec3(1.0) : ${vec(SIDE_WARM.face)};
}
float across(vec3 p, vec3 n, vec3 to) {
  float a = fore(p), b = fore(to);
  if (side(p, n) * b >= 0.0) return 1.0;
  vec3 by = mix(p, to, clamp(a / (a - b), 0.0, 1.0));
  float gap = clamp(${f(LEAF.slide)} * u_door - ${f(LEAF.seam)}, 0.0, ${f(PASSAGE.half)});
  return smoothstep(0.02, -0.02, abs(by.x) - gap) * smoothstep(0.02, -0.02, by.y - ${f(Number((FLOOR + PASSAGE.high).toFixed(4)))});
}
// How much of a lamp in its aft cabin a place sees: all inside, outside only through the doorway.
float seen(vec3 lamp) {
  vec3 at = onRear(v_hull), to = onRear(lamp), by = mix(at, to, clamp(at.z / (at.z - to.z), 0.0, 1.0));
  float way = smoothstep(0.08, -0.08, abs(by.x) - ${f(FRAME.half)}) * smoothstep(-0.08, 0.08, by.y - ${f(FRAME.foot)}) * smoothstep(0.08, -0.08, by.y - ${f(FRAME.head)});
  return mix(way, 1.0, smoothstep(0.03, ${f(-REAR_SUNK + 0.01)}, at.z));
}
// Its lamps overhead, fore and aft, as far as a place inside sees them, the other room's through the door between them, or one outside through the doorway.
float lamps(vec3 n, float inside) {
  float l = 0.0;
  for (int k = 0; k < 2; k++) {
    vec3 lamp = k == 0 ? ${vec(LAMPS[0]!)} : ${vec(LAMPS[1]!)};
    vec3 d = lamp - v_hull;
    l += (k == 0 ? u_power.x : u_power.y) * seen(lamp) * across(v_hull, n, lamp) * (0.25 * inside + 0.75 * max(dot(n, normalize(d)), 0.0)) / (0.7 + 0.3 * dot(d, d));
  }
  return l;
}
// The small lamps hung overhead, each a beam straight down: the cockpit's two, the two by the ramp; each room's in the other only through the door between them.
float beams(vec3 n) {
  float l = 0.0;
  for (int k = 0; k < 4; k++) {
    vec3 d = SPOT[k] - v_hull; float far = dot(d, d), down = d.y / sqrt(far);
    if (down < ${f(BEAM[0]!)}) continue;
    float see = (k > 1 ? u_power.y * seen(SPOT[k]) : u_power.x) * across(v_hull, n, SPOT[k]);
    l += (k > 1 ? 1.3 : 0.6) * see * smoothstep(${f(BEAM[0]!)}, ${f(BEAM[1]!)}, down) * max(dot(n, d), 0.0) / sqrt(far) / (0.1 + far);
  }
  return l;
}
// How much of the headlight's beam falls on the ground so far from under its middle: within its cone, as square to it as it falls, the less the further.
float pool(vec3 g) {
  vec3 d = g - (${vec(HEADLIGHT.at.map((c) => Number(c.toFixed(3))))} + vec3(0.0, u_lift, 0.0));
  float far = length(d);
  return u_head * smoothstep(${f(Number(HEADLIGHT.cone[0].toFixed(4)))}, ${f(Number(HEADLIGHT.cone[1].toFixed(4)))}, dot(d / far, ${vec(HEADLIGHT.way.map((c) => Number(c.toFixed(4))))})) * max(-d.y / far, 0.0) * 4.5 / (1.0 + 0.25 * far * far);
}
// What can be shut in, the cabin and the ramp's inner side: the day as far as it reaches, and the lamps, those overhead and those near by. On the ramp, the
// open sky but for what the hull's back hides of it, and none once it is shut.
vec3 within(vec3 col, vec3 n, bool ramp, float sheen, vec2 near) {
  float outside = ramp ? smoothstep(${f(-REAR_SUNK)}, 0.12, onRear(v_hull).z) : 0.0;
  float day = 0.8 * faced(through(1, v_hull), n) * across(v_hull, n, ${vec(GLASS_MIDDLE)});
  if (ramp) day += outside * (1.0 - faced(through(2, v_hull), n));
  else day += max(faced(through(0, v_hull), n) - faced(through(3, v_hull), n), 0.0) * across(v_hull, n, ${vec(WAY_MIDDLE)});
#ifdef WORLD
  // (The sky's and the ground's light as much as it sees of them through the openings; the star's where it falls through them, as square as it falls;
  // its lamps', lux.)
  float nl = dot(n, u_sun), sun = nl > 0.0 ? nl * sunny(v_hull, n) * v_shine.w : 0.0;
  vec3 v = normalize(u_shipEye - v_world);
  vec3 lamp = vec3(1.0, 0.9, 0.74) * (0.68 * lamps(n, 1.0 - outside) + beams(n)) + SIDE_WARM * (1.5 * near.x) * panels(v_hull, n).x + paleOf(v_hull, n) * near.y * panels(v_hull, n).y;
  vec3 lit = reflects(col) * (open_(n) * min(day, 1.0) + u_direct * sun + LUX(lamp) + lamps_(n));
  lit += sheen * (u_direct * 0.07 * pow(max(dot(n, normalize(v + u_sun)), 0.0), 36.0) * sun + sky(reflect(-v, n)) * 0.25 * min(day, 1.0) * pow(1.0 - max(dot(n, v), 0.0), 5.0));
  return seen_(lit, 1.0);
#else
  vec3 around = mix(vec3(0.33, 0.33, 0.25), vec3(0.38, 0.47, 0.66), smoothstep(-0.7, 0.5, n.y));
  float sun = u_strong * smoothstep(-0.08, 0.6, dot(n, u_sun)) * smoothstep(-0.05, 0.12, u_sun.y);
  if (sun > 0.0) sun *= sunny(v_hull, n);
  vec3 lit = mix(col * around * min(day, 1.0), col * vec3(1.27, 1.2, 0.98), sun) * u_day;
  vec3 v = normalize(u_shipEye - v_world);
  lit += sheen * (vec3(1.0, 0.96, 0.85) * pow(max(dot(n, normalize(v + u_sun)), 0.0), 36.0) * sun * 0.2 * u_day + sky(reflect(-v, n)) * 0.09 * day * pow(1.0 - max(dot(n, v), 0.0), 3.0));
  lit += col * (vec3(1.0, 0.9, 0.74) * (0.68 * lamps(n, 1.0 - outside) + beams(n)) + SIDE_WARM * (1.5 * near.x) * panels(v_hull, n).x + paleOf(v_hull, n) * near.y * panels(v_hull, n).y);
  return pow(max(lit, 0.0), vec3(0.9));
#endif
}
// How much of a pixel so wide lies on the bars of a grid, one unit apart, so wide themselves.
float bars(float x, float wide, float px) {
  float w = max(px, 1e-4);
  vec2 e = vec2(x - 0.5 * w, x + 0.5 * w), on = floor(e) * wide + min(fract(e), vec2(wide));
  return (on.y - on.x) / w;
}
// A lamp behind a sheet full of holes, row over row; at: along it from its post and round it, m; how long it is. White hot in its middle, dying out aft.
vec3 grille(vec3 col, vec2 at, float span) {
  vec2 q = at / vec2(0.0037, 0.0043), px = fwidth(q);
  float u = clamp(at.x / span, 0.0, 1.0);
  float glow = mix(0.34, 1.0, smoothstep(1.0, 0.6, u)) * mix(0.8, 1.0, smoothstep(0.0, 0.3, u));
  vec3 light = mix(col * 0.75, vec3(1.0, 0.92, 0.74), glow * glow) * (0.3 + 0.82 * glow);
  return light * (1.0 - vec3(0.5, 0.58, 0.68) * bars(q.y, 0.17, px.y)) * (1.0 - vec3(0.16, 0.22, 0.3) * bars(q.x, 0.3, px.x));
}
// A rubber mat in tiles, full of holes set in fives; at: across it and along it, m. (Its holes run into one grey where they are too small to see.)
vec3 holed(vec3 col, vec2 at) {
  vec2 tile = mod(at, ${f(TILE)}), q = (tile - 0.0125) / 0.035;
  float px = max(length(dFdx(at)), length(dFdy(at))) / 0.035;
  vec2 a = abs(fract(q) - 0.25), b = abs(fract(q) - 0.75); a = min(a, 1.0 - a); b = min(b, 1.0 - b);
  float hole = smoothstep(0.31 + 0.5 * px, 0.31 - 0.5 * px, min(length(a), length(b))) * step(0.0, min(q.x, q.y)) * step(max(q.x, q.y), 8.0);
  hole = mix(hole, 0.5, smoothstep(0.45, 1.1, px));
  vec2 side = min(tile, ${f(TILE)} - tile);
  float seam = smoothstep(0.004 + px * 0.02, 0.002, min(side.x, side.y)) * (1.0 - smoothstep(0.45, 1.1, px));
  return col * (1.0 - 0.88 * hole) * (1.0 - 0.45 * seam);
}
void main() {
  if (u_pass == 1 || u_pass == 3) { o = vec4(0, 0, 0, 1); return; }
  if (u_pass == 4 && int(v_how.x + 0.5) == ${MAT.head}) {
    // (The headlight's: seen the more the further in front of it one is, warm white.)
    float far = length(v_local.xy), ahead = dot(normalize(v_normal), normalize(u_shipEye - v_world));
    vec3 glow = vec3(1.0, 0.95, 0.84) * pow(max(1.0 - far, 0.0), 2.0) * smoothstep(-0.1, 0.7, ahead) * u_head * 0.8;
#ifdef WORLD
    glow = seen_(CD(reflects(glow) * ${f(GLOWS.head)}), 0.0);
#endif
    o = vec4(glow, 0.0); return;
  }
  if (u_pass == 4) {
    // (Seen the more the further behind it one is; from in front not at all.)
    float far = length(v_local.xy), behind = dot(normalize(v_normal), normalize(u_shipEye - v_world));
    float light = pow(max(1.0 - far, 0.0), 2.0) * smoothstep(-0.05, 0.8, behind) * u_glow;
    vec3 glow = mix(vec3(0.2, 0.42, 1.0), vec3(0.75, 0.87, 1.0), pow(max(1.0 - far, 0.0), 2.5)) * light * 0.85;
#ifdef WORLD
    glow = seen_(CD(reflects(glow) * ${f(GLOWS.engine)}), 0.0);
#endif
    o = vec4(glow, 0.0); return;
  }
  int mat = int(v_how.x + 0.5);
  vec3 n = normalize(v_normal);
  vec3 col = v_colour;
  // (A dimmer's top: its pointer on it, then lit as the desk's lit faces are.)
  if (mat == ${MAT.dial}) {
    col = dialTop(col, v_hull);
    mat = ${MAT.lamp};
  }
  if (u_pass == 2) {
    // The glass: the sky in it, the more the flatter one looks along it; a faint tint of its own.
    vec3 v = normalize(u_shipEye - v_world);
    float c = max(dot(n, v), 0.0);
    float mirror = 0.05 + 0.95 * pow(1.0 - c, 5.0);
    vec3 r = reflect(-v, n);
    float tint = 0.2;
#ifdef WORLD
    // (The sky and the ground in it as bright as they light level ground; the star's glint as a mirror's, a rough one's; its own tint lit by the sky.)
    vec3 seen = sky(r) + u_direct * pow(max(dot(r, u_sun), 0.0), 400.0) * 64.0 * v_shine.w;
    float shows = mirror + tint * (1.0 - mirror);
    o = vec4(seen_(seen * mirror + reflects(col) * (open_(n) + lamps_(n)) * tint * (1.0 - mirror), shows), shows);
#else
    vec3 seen = sky(r) + vec3(1.0, 0.95, 0.8) * pow(max(dot(r, u_sun), 0.0), 400.0) * 3.0 * u_strong * u_day;
    o = vec4(seen * mirror + col * tint * (1.0 - mirror), mirror + tint * (1.0 - mirror));
#endif
    return;
  }
  if (mat == ${GROUND}) {
    col *= 0.8 + 0.3 * fbm(v_at.xz * 1.4); col = mix(col, vec3(0.5, 0.42, 0.28), smoothstep(0.62, 0.75, fbm(v_at.xz * 0.6 + 4.0)) * 0.5);
    o = vec4(paint(col, n, 0.0) + col * vec3(1.0, 0.95, 0.82) * pool(v_at), 1.0); return;
  }
#ifdef WORLD
  if (mat == ${MAT.head}) { o = vec4(seen_(reflects(col) * ((open_(n) + lamps_(n)) * 0.5 + CD(vec3(${f(GLOWS.head)})) * u_head), 1.0), 1.0); return; }
#else
  if (mat == ${MAT.head}) { o = vec4(col * (0.16 + 1.1 * u_head), 1.0); return; }
#endif
  if (mat == ${MAT.floor}) {
    // (Ribbed along the ship, as the set's.)
    float px = fwidth(v_at.x) / 0.042;
    col *= 1.0 - 0.22 * (0.5 + 0.5 * cos(v_at.x * ${f(Number(((2 * Math.PI) / 0.042).toFixed(4)))})) * smoothstep(0.7, 0.25, px);
  }
  // (Its dashboard's paint, a grey rather blue, is plain.)
  if (mat == ${MAT.cabin} && col.r > col.b) { col = patina(col); n = hammered(n, 3.0, ${f(METAL.rough)}); }
  if (mat == ${MAT.cabin} || mat == ${MAT.seat} || mat == ${MAT.floor}) { o = vec4(within(col, n, false, 0.0, v_local.x < 400.0 ? v_local.xy : vec2(0.0)), 1.0); return; }
  if (mat == ${MAT.deck}) { o = vec4(within(worn(col), n, true, 1.0, vec2(0.0)), 1.0); return; }
  if (mat == ${MAT.leaf}) {
    // (Shut, an edge of the hull like the others; as it opens, the ramp's own light.)
    float open = smoothstep(0.02, 0.3, u_turn.w);
    vec3 shut = open < 1.0 ? paint(worn(edged(col)), n, 1.0) : vec3(0.0), down = open > 0.0 ? within(worn(col), n, true, 1.0, vec2(0.0)) : vec3(0.0);
    o = vec4(mix(shut, down, open), 1.0); return;
  }
  if (mat == ${MAT.rubber}) { o = vec4(within(holed(col, v_local.xy), n, v_hull.z < ${f(RAMP.hinge[1])}, 2.0, vec2(0.0)), 1.0); return; }
  if (mat == ${MAT.grille}) col = grille(col, v_local.xy, v_local.z);
#ifdef WORLD
  // (Out, as what is by them; lit, their own light.)
  if (mat == ${MAT.lamp} || mat == ${MAT.grille}) { vec3 r = reflects(col); o = vec4(seen_(r * (0.22 * (u_ambient + lamps_(n)) + CD(${f(GLOWS.lamp)} * glowing(v_hull, n)) * glowTint(v_hull, n)), 1.0), 1.0); return; }
  if (mat == ${MAT.beacon}) { vec3 r = reflects(col); o = vec4(seen_(r * (open_(n) + lamps_(n) + CD(${f(GLOWS.beacon)} * u_drive)), 1.0), 1.0); return; }
#else
  if (mat == ${MAT.lamp} || mat == ${MAT.grille}) { o = vec4(col * (0.22 + 0.95 * glowing(v_hull, n) * glowTint(v_hull, n)), 1.0); return; }
  if (mat == ${MAT.beacon}) { o = vec4(col * (0.25 + 0.9 * u_drive), 1.0); return; }
#endif
  if (mat == ${MAT.engine}) {
    // (A nozzle's light, white in its middle, blue to its edge, as the show's film of it flying off; a dark glass while it is out.)
    vec2 off = abs(v_local.xy - 0.5) * 2.0;
    float middle = (1.0 - smoothstep(0.3, 1.1, off.x)) * (1.0 - smoothstep(0.55, 1.05, off.y));
#ifdef WORLD
    o = vec4(seen_(reflects(col * 0.1) * (open_(n) + lamps_(n)) + CD(reflects(mix(vec3(0.36, 0.6, 1.0), vec3(1.0), middle) * (0.85 + 0.3 * middle)) * ${f(GLOWS.engine)} * u_glow), 1.0), 1.0); return;
#else
    o = vec4(mix(col * 0.1, mix(vec3(0.36, 0.6, 1.0), vec3(1.0), middle) * (0.85 + 0.3 * middle), u_glow), 1.0); return;
#endif
  }
  if (mat == ${MAT.bezel} && v_local.x < 400.0 && abs(v_how.y) < 0.5) {
    // The windshield's frame, its glyphs raised on it from their picture (the owner's word, 2026-12-13: "These can be just a texture, with the depth illusion
    // with parallax or something"): the way one looks at it, through as high as they stand, the top of one, its side where the look goes down past its edge,
    // or the frame between them. (Its place on the face's plane is what it was laid with; its walls are not it.)
    vec3 v = normalize(u_shipEye - v_world);
    vec3 up = ${vec(WINDSHIELD.up.map((c) => Number(c.toFixed(5))))}, face = ${vec(ends().faceOut.map((c) => Number(c.toFixed(5))))};
    vec2 shift = vec2(v.x, dot(v, up)) / max(dot(v, face), 0.25) * ${f(GLYPH_UP)};
    vec2 size = ${vec([GLYPH_BOX.wide, GLYPH_BOX.high])}, corner = ${vec([GLYPH_BOX.x0, GLYPH_BOX.v0])};
    vec2 texel = fwidth(v_local.xy) / size * ${vec([...GLYPH_BOX.px])};
    float lod = log2(max(max(texel.x, texel.y), 1.0));
    #define GLYPH(q) textureLod(u_glyphs, ((q) - corner) / size, lod).r
    float top = smoothstep(0.35, 0.65, GLYPH(v_local.xy + shift));
    float side = 0.0; vec2 at = v_local.xy;
    for (int k = 1; k <= 6; k++) {
      vec2 q = v_local.xy + shift * (1.0 - float(k) / 6.0);
      if (GLYPH(q) > 0.5) { side = 1.0; at = q; break; }
    }
    vec2 e = vec2(0.0025, 0.0);
    vec2 g = vec2(GLYPH(at + e.xy) - GLYPH(at - e.xy), GLYPH(at + e.yx) - GLYPH(at - e.yx));
    #undef GLYPH
    vec3 gold = ${vec(COLOURS[MAT.tile]!)};
    vec3 wall = normalize(-(g.x * vec3(1.0, 0.0, 0.0) + g.y * up) * 4.0 + face * 0.3);
    vec3 under = side > 0.5 ? paint(mix(gold, worn(gold), 0.5) * 0.5, length(g) > 1e-3 ? wall : n, 1.0) : paint(worn(col), n, 1.0);
    o = vec4(mix(under, paint(mix(gold, worn(gold), 0.5), n, 1.0), top), 1.0); return;
  }
  if (mat != ${MAT.gap}) col = edged(col);
  bool painted = mat == ${MAT.hull} || mat == ${MAT.bezel} || mat == ${MAT.rim} || mat == ${MAT.rough} || mat == ${MAT.tile};
  if (painted) col = mat == ${MAT.tile} ? mix(col, worn(col), 0.5) : worn(col);
  if (mat == ${MAT.rim}) col = rubbed(col, v_local.x);
  if (mat == ${MAT.hull} && v_how.y < -0.5) col = rubbed(col, max(v_local.w - v_local.y, 0.0));
  if (mat == ${MAT.rough}) n = hammered(n, 1.0, ${f(PAINT.hammered)});
  else if (painted) n = hammered(n, 3.0, ${f(PAINT.rough)});
  o = vec4(paint(col, n, painted ? 1.0 : 0.3), 1.0);
}`;
/** Its programs: the viewer's, its own day; Play in 3D's, the world's light. */
const VS = vsOf(false);
const FS = fsOf(false);
export const WORLD_VS = vsOf(true);
export const WORLD_FS = fsOf(true);

function groundCorners(): Float32Array {
  const out: number[] = [];
  const N = 96;
  for (let i = 0; i < N; i++) {
    const [a, b] = [(i / N) * Math.PI * 2, ((i + 1) / N) * Math.PI * 2];
    for (const [x, z] of [[0, 0], [Math.cos(b) * GROUND_REACH, Math.sin(b) * GROUND_REACH], [Math.cos(a) * GROUND_REACH, Math.sin(a) * GROUND_REACH]] as const) out.push(x, 0, z, 0, 1, 0, ...GRASS, 500, 500, 1000, 1000, GROUND, 0, 0);
  }
  return new Float32Array(out);
}

/** What the sun can light of it but its skin, from one corner to the other: its cabin, and its ramp's inner side once that is turned down so far. */
function lightable(turn: number): readonly [V3, V3] {
  const up = REAR.at(0, RAMP.long, 0).map((v, i) => v - REAR.at(0, 0, 0)[i]!);
  const [c, s] = [Math.cos(turn), Math.sin(turn)];
  const end = [RAMP.hinge[0] + up[1]! * c + up[2]! * s, RAMP.hinge[1] + up[2]! * c - up[1]! * s] as const;
  return turn > 0 ? [[-1.3, Math.min(0.1, end[0] - 0.15), Math.min(-3.8, end[1] - 0.2)], [1.3, 2.5, 3.4]] : [[-1.3, 0.1, -3.8], [1.3, 2.5, 3.4]];
}
/**
 * What puts a place of the hull on the picture drawn from the sun: straight along its light, as wide and as high as what it can light inside, as deep as the
 * sphere that holds the ship.
 */
/** The sun's way, each part rounded to SUN_SHADOW.step and made a unit again. */
export function steadyWay(way: V3): V3 {
  const r = way.map((v) => Math.round(v / SUN_SHADOW.step) * SUN_SHADOW.step) as [number, number, number];
  const l = Math.hypot(...r) || 1;
  return [r[0] / l, r[1] / l, r[2] / l];
}
function sunView(sun: V3, ship: Jumper | null, turn: number): Float32Array {
  const [c, r] = [ship?.centre ?? [0, 0, 0], (ship?.radius ?? 1) * 1.01];
  const flat = Math.hypot(sun[0], sun[2]);
  const right: V3 = flat > 1e-3 ? [sun[2] / flat, 0, -sun[0] / flat] : [1, 0, 0];
  const up: V3 = [sun[1] * right[2] - sun[2] * right[1], sun[2] * right[0] - sun[0] * right[2], sun[0] * right[1] - sun[1] * right[0]];
  const rows = [right, up, [-sun[0], -sun[1], -sun[2]] as const];
  const box = lightable(turn);
  const m = new Float32Array(16);
  for (const [i, row] of rows.entries()) {
    const [lo, hi] = [0, 1].map((e) => row.reduce((s, v, k) => s + v * box[v > 0 === (e > 0) ? 1 : 0][k]!, 0)) as [number, number];
    const [mid, half] = i < 2 ? [(lo + hi) / 2, (hi - lo) / 2] : [row.reduce((s, v, k) => s + v * c[k]!, 0), r];
    for (let k = 0; k < 3; k++) m[k * 4 + i] = row[k]! / half;
    m[12 + i] = -mid / half;
  }
  m[15] = 1;
  return m;
}

/**
 * How it is shown: so far over the ground, m; its cockpit's lamps lit and its aft cabin's, each apart (0 to 1), its engines' faces and the lamps under it lit; its ramp turned down so
 * far (radians; 0: shut; ramp.ts `rampDown`); its pods so much of the way out (0 in, 1 out; pods.ts); the door between its rooms so far open (0 shut, 1 open;
 * bulkhead.ts `leaf`); its headlight lit (0 to 1; jumper.ts `HEADLIGHT`); its weapon bays so much of the way out (0 in, 1 out; weapons.ts).
 */
export type ShipLook = {
  lift: number;
  power: { cockpit: number; aft: number };
  /**
   * How lit its side lamps (its bays' lamps and their grooves in both rooms, the cockpit's white panels) and its cockpit's dashboard (its desks, its
   * console, the dash) are, apart from its lamps overhead (none: as the cockpit's, `power.cockpit`): coming on one after the other as one goes in
   * (camera/jumperHere.ts lampsAsked), flown at night these alone.
   */
  panels?: { sides: number; dash: number };
  /** Its dimmers (controls.ts DIMMERS), each 0 all down to 1 all up: their pointers turned so; none, all up. */
  dials?: readonly [number, number, number];
  drive: number;
  turn: number;
  pods: number;
  door: number;
  head: number;
  weapons: number;
};
/** A nozzle's glow, round its light: a picture so wide and so high either way (m), facing aft. */
const GLOW: readonly [number, number] = [0.5, 0.72];
const glowAt = (at: V3, way: V3 = [0, 0, -1], size: readonly [number, number] = GLOW, mat: number = MAT.engine) => new Float32Array([[-1, -1], [1, -1], [1, 1], [-1, -1], [1, 1], [-1, 1]].flatMap(([x, y]) => [...at, ...way, 1, 1, 1, x!, y!, ...size, mat, 0, 0]));
/** The headlight's glow: so wide and so high either way (m), a little out of its slot, facing ahead. */
const HEAD_GLOW: readonly [number, number] = [1.0, 0.3];
/** A part's place, as the shader takes it. */
const matrix = ({ x, y, z, at }: Place) => new Float32Array([...x, 0, ...y, 0, ...z, 0, ...at, 1]);
const HERE = matrix({ x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1], at: [0, 0, 0] });
/**
 * Where it stands in a world (Play in 3D: docs/jumper-plan/09-flight.md): the place on the chart under its own frame's foot (its ground, m), and how far
 * it is turned about the upright (radians: 0 its nose along +z, π along -z).
 */
/**
 * Where it stands on the chart, and how it is turned: round (`yaw`); in flight its whole turn too (`m`: its own x, y and z on the chart, column by column,
 * camera/jumperFly.ts), `yaw` then the way its nose points round.
 */
export type Parked = { at: V3; yaw: number; m?: readonly number[] };
/** Its turn, column by column (its own x, y, z on the chart). */
export const turnOf = ({ yaw, m }: Parked): readonly number[] => m ?? [Math.cos(yaw), 0, -Math.sin(yaw), 0, 1, 0, Math.sin(yaw), 0, Math.cos(yaw)];
/** Its own frame to the chart's (column by column). */
export function parkedMatrix(p: Parked): number[] {
  const r = turnOf(p);
  return [r[0]!, r[1]!, r[2]!, 0, r[3]!, r[4]!, r[5]!, 0, r[6]!, r[7]!, r[8]!, 0, p.at[0], p.at[1], p.at[2], 1];
}
/** A place on the chart in its own frame; a way (`way`: no place) the same. */
export function intoShip(p: Parked, q: V3, way = false): V3 {
  const r = turnOf(p);
  const [dx, dy, dz] = way ? q : [q[0] - p.at[0], q[1] - p.at[1], q[2] - p.at[2]];
  return [r[0]! * dx + r[1]! * dy + r[2]! * dz, r[3]! * dx + r[4]! * dy + r[5]! * dz, r[6]! * dx + r[7]! * dy + r[8]! * dz];
}
/** A place in its own frame on the chart. */
export function outOfShip(p: Parked, q: V3): V3 {
  const r = turnOf(p);
  return [p.at[0] + r[0]! * q[0] + r[3]! * q[1] + r[6]! * q[2], p.at[1] + r[1]! * q[0] + r[4]! * q[1] + r[7]! * q[2], p.at[2] + r[2]! * q[0] + r[5]! * q[1] + r[8]! * q[2]];
}
/** a times b, 4 by 4, column by column. */
const times = (a: readonly number[], b: readonly number[]) => Float32Array.from({ length: 16 }, (_, k) => [0, 1, 2, 3].reduce((m, i) => m + a[i * 4 + (k % 4)]! * b[Math.floor(k / 4) * 4 + i]!, 0));
/**
 * The world's light where it stands (light.ts LandLight, as the eye is open: the star's on a face turned to it, the sky's on level ground, the sunlit
 * ground's onto a face turned down once known), how the eye has adapted (glSky360.ts: 1 by day), and how much of that light one cd/m² is (0: the eye not
 * open yet).
 */
export type WorldLight = { direct: V3; ambient: V3; ground?: V3; adapt: number; cd: number };
/** The texture units it reads its sun's picture and its glyphs from: in its own canvas, the first two; in Play in 3D's, two the scene leaves free (glTrial.ts, glSky360.ts, glLandOnce.ts, forest.ts). */
const UNITS = { own: [0, 1], world: [28, 29] } as const;

export class ShipRenderer {
  /** Its own canvas's (none: drawn into a scene's, Play in 3D's). */
  private readonly surface: Surface | null;
  private readonly gl: WebGL2RenderingContext;
  private readonly units: readonly [number, number];
  private readonly ref: ProgramRef;
  private readonly ground: Part;
  private readonly parts = new Map<Float32Array, Part>();
  /** What the sun's picture holds (`draw`): drawn again only when that changes. */
  private sunKey = '';
  private readonly ships = new WeakMap<Jumper, number>();
  private count = 0;
  /** Which ship this is, each one made (a level of detail is one) its own number. */
  private made(ship: Jumper): number {
    const n = this.ships.get(ship) ?? ++this.count;
    this.ships.set(ship, n);
    return n;
  }
  private readonly glows: { part: keyof typeof LIGHTS; side: 1 | -1; mesh: Part }[];
  private readonly headGlow: Part;
  /** The ship's depths seen from the sun, and what they are drawn into. */
  private readonly depths: WebGLTexture;
  private readonly glyphs: WebGLTexture;
  private readonly sunward: WebGLFramebuffer;

  static create(target: HTMLCanvasElement | Surface): ShipRenderer | null {
    // (Its own depth and stencil: the ship in depth, its shadow laid once on the grass.)
    const surface = surfaceFor(target, { ...GL_ATTRIBUTES, alpha: false, antialias: true, depth: true, stencil: true });
    return surface && new ShipRenderer(surface, surface.gl, UNITS.own);
  }
  /** One drawn into a scene's context (Play in 3D's, glTrial.ts): `prepare`, then `drawIn` as a part of its picture. */
  static inWorld(gl: WebGL2RenderingContext): ShipRenderer {
    return new ShipRenderer(null, gl, UNITS.world);
  }

  private constructor(surface: Surface | null, gl: WebGL2RenderingContext, units: readonly [number, number]) {
    this.surface = surface;
    this.gl = gl;
    this.units = units;
    this.ref = requestProgram(this.gl, surface ? VS : WORLD_VS, surface ? FS : WORLD_FS);
    this.ground = this.upload(groundCorners());
    this.glows = ([1, -1] as const).flatMap((side) => (['engine', 'half'] as const).map((part) => ({ part, side, mesh: this.upload(glowAt([side * LIGHTS[part][0], LIGHTS[part][1], LIGHTS[part][2]])) })));
    const ahead = ends().faceOut;
    this.headGlow = this.upload(glowAt([HEADLIGHT.at[0] + ahead[0] * 0.04, HEADLIGHT.at[1] + ahead[1] * 0.04, HEADLIGHT.at[2] + ahead[2] * 0.04], ahead, HEAD_GLOW, MAT.head));
    this.depths = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, this.depths);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, SUN_PX, SUN_PX);
    for (const [key, value] of [
      [gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE],
      [gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE], [gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL],
    ] as const) gl.texParameteri(gl.TEXTURE_2D, key, value);
    gl.bindTexture(gl.TEXTURE_2D, null);
    this.glyphs = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, this.glyphs);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, GLYPH_BOX.px[0], GLYPH_BOX.px[1], 0, gl.RED, gl.UNSIGNED_BYTE, glyphPicture());
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4);
    gl.generateMipmap(gl.TEXTURE_2D);
    for (const [key, value] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const)
      gl.texParameteri(gl.TEXTURE_2D, key, value);
    gl.bindTexture(gl.TEXTURE_2D, null);
    this.sunward = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.sunward);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, this.depths, 0);
    gl.drawBuffers([gl.NONE]);
    gl.readBuffer(gl.NONE);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  }

  get failed() {
    return this.ref.failed;
  }

  /** A part on the graphics card: each corner once, the triangles as which corners they are (mesh.ts `indexed`). */
  private upload(data: Float32Array): Part {
    const gl = this.gl;
    const { corners, triangles } = indexed(data);
    const vao = gl.createVertexArray()!;
    const [buffer, order] = [gl.createBuffer()!, gl.createBuffer()!];
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, corners, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, order);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, triangles, gl.STATIC_DRAW);
    for (const [at, n, from] of [[0, 3, 0], [1, 3, 3], [2, 3, 6], [3, 4, 9], [4, 3, 13]] as const) {
      gl.enableVertexAttribArray(at);
      gl.vertexAttribPointer(at, n, gl.FLOAT, false, STRIDE * 4, from * 4);
    }
    gl.bindVertexArray(null);
    return { vao, buffer, order, count: triangles.length };
  }

  private part(data: Float32Array): Part {
    let p = this.parts.get(data);
    if (!p) this.parts.set(data, (p = this.upload(data)));
    return p;
  }

  private pass(u: Record<string, WebGLUniformLocation | null>, n: number, part: Part) {
    const gl = this.gl;
    gl.uniform1i(u.u_pass!, n);
    gl.bindVertexArray(part.vao);
    gl.drawElements(gl.TRIANGLES, part.count, gl.UNSIGNED_INT, 0);
  }
  private still(u: Record<string, WebGLUniformLocation | null>) {
    this.gl.uniform4f(u.u_turn!, 0, 0, 1, 0);
  }
  private here(u: Record<string, WebGLUniformLocation | null>) {
    this.gl.uniformMatrix4fv(u.u_place!, false, HERE);
  }
  /** All of it but its glass: its hull and what of its cabin is asked (all of it unless), its ramp turned down, its pods' parts where they are, its weapon bays', its door's leaves. */
  private whole(u: Record<string, WebGLUniformLocation | null>, n: number, { outside, fore, aft, ramp, pods, weapons, leaves }: Jumper, look: ShipLook, places: ReturnType<typeof podPlaces>, rooms: Seen = ALL) {
    const gl = this.gl;
    const pass = (n: number, part: Part) => this.pass(u, n, part);
    this.still(u);
    this.here(u);
    pass(n, this.part(outside));
    if (rooms.fore) pass(n, this.part(fore));
    if (rooms.aft) pass(n, this.part(aft));
    gl.uniform4f(u.u_turn!, ...RAMP.hinge, Math.cos(look.turn), Math.sin(look.turn));
    pass(n, this.part(ramp));
    this.still(u);
    for (const pod of pods) {
      gl.uniformMatrix4fv(u.u_place!, false, matrix(podAt(pod, places)));
      pass(n, this.part(pod.data));
    }
    for (const { side, data } of leaves) {
      gl.uniformMatrix4fv(u.u_place!, false, matrix({ x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1], at: leafAt(side, look.door) }));
      pass(n, this.part(data));
    }
    for (const { part, side, data } of weapons) {
      gl.uniformMatrix4fv(u.u_place!, false, matrix({ x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1], at: weaponAt(part, side, look.weapons) }));
      pass(n, this.part(data));
    }
    this.here(u);
  }

  /** What `prepare` was last given, for `drawIn`: the ship, where it stands, the sun's way in its own frame, how it is shown, its picture from the sun. */
  private world: { ship: Jumper; parked: Parked; way: V3; look: ShipLook; light: Float32Array } | null = null;
  /**
   * In a scene's context (`inWorld`), before its picture is drawn: what of it is shown, where it stands, the way to the sun (or the moon that lights it)
   * on the chart; its picture from the sun made again if what it holds has changed. Leaves no frame buffer bound, the scene's state as it was.
   */
  prepare(ship: Jumper, parked: Parked, sun: V3, look: ShipLook) {
    const gl = this.gl;
    const program = this.ref.get();
    this.world = null;
    if (!program || gl.isContextLost()) return;
    const own = intoShip(parked, sun, true);
    const l = Math.hypot(...own) || 1;
    const way: V3 = [own[0] / l, own[1] / l, own[2] / l];
    // (Its picture from the sun by its way rounded, the same till that moves: SUN_SHADOW. From any side, as in flight or in space it may light it from
    // under its floor; under the horizon parked, it lights nothing.)
    const steady = steadyWay(way);
    const light = sunView(steady, ship, look.turn);
    this.world = { ship, parked, way, look, light };
    const sunKey = [this.made(ship), ...steady, look.turn, look.pods, look.door, look.weapons].join();
    if (sunKey === this.sunKey) return;
    this.sunKey = sunKey;
    const u = program.u;
    const [cull, mode, blend, stencil, depth] = [gl.isEnabled(gl.CULL_FACE), gl.getParameter(gl.CULL_FACE_MODE) as number, gl.isEnabled(gl.BLEND), gl.isEnabled(gl.STENCIL_TEST), gl.isEnabled(gl.DEPTH_TEST)];
    gl.useProgram(program.program);
    // (Nothing it reads is what it draws into.)
    gl.activeTexture(gl.TEXTURE0 + this.units[0]);
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(u.u_lit!, this.units[0]);
    gl.uniform1i(u.u_glyphs!, this.units[1]);
    gl.uniformMatrix4fv(u.u_light!, false, light);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.sunward);
    gl.viewport(0, 0, SUN_PX, SUN_PX);
    gl.enable(gl.CULL_FACE);
    gl.cullFace(gl.FRONT);
    gl.disable(gl.BLEND);
    gl.disable(gl.STENCIL_TEST);
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    this.whole(u, 3, ship, look, podPlaces(look.pods));
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindVertexArray(null);
    gl.cullFace(mode);
    if (!cull) gl.disable(gl.CULL_FACE);
    if (blend) gl.enable(gl.BLEND);
    if (stencil) gl.enable(gl.STENCIL_TEST);
    if (!depth) gl.disable(gl.DEPTH_TEST);
  }

  /**
   * In a scene's context, into one of its shadows' maps (its frame buffer bound, depth alone): the ship `prepare` was given, seen from the sun through
   * `see` (the chart to the map, column by column). Its inside only once its ramp is down: shut, nothing of it reaches past the hull's own shadow.
   */
  cast(see: readonly number[]) {
    const gl = this.gl;
    const program = this.ref.get();
    const w = this.world;
    if (!program || !w || gl.isContextLost()) return;
    const u = program.u;
    const [cull, mode] = [gl.isEnabled(gl.CULL_FACE), gl.getParameter(gl.CULL_FACE_MODE) as number];
    gl.useProgram(program.program);
    gl.uniform1i(u.u_lit!, this.units[0]);
    gl.uniform1i(u.u_glyphs!, this.units[1]);
    // (Lifted in its own frame, as it is drawn: turned in flight, up its own up.)
    const lifted = parkedMatrix({ ...w.parked, at: outOfShip(w.parked, [0, w.look.lift, 0]) });
    gl.uniformMatrix4fv(u.u_light!, false, times(see, lifted));
    // (What turns its back on the sun: as its own picture from the sun.)
    gl.enable(gl.CULL_FACE);
    gl.cullFace(gl.FRONT);
    this.whole(u, 3, w.ship, w.look, podPlaces(w.look.pods), w.look.turn > 0 ? ALL : NONE);
    // (Its own picture from the sun reads it again: `drawIn`.)
    gl.uniformMatrix4fv(u.u_light!, false, w.light);
    gl.bindVertexArray(null);
    gl.cullFace(mode);
    if (!cull) gl.disable(gl.CULL_FACE);
  }

  /**
   * In a scene's context, into what it draws now (its frame buffer, its view, its depth range): the ship `prepare` was given, seen through `see` (the
   * chart to the window, column by column) by an eye there (`at`, its right and up: the chart's), in the world's light (`WorldLight`). Its cabin only
   * where it shows. The scene's state as it was but for its program and its vertex array (none).
   */
  /**
   * In the scene, through `see`, from `eye`, in its light. Far out, all of it given from the drawing's origin `away` (camera/farOrigin.ts): its place where it
   * was prepared, `see` and `eye` so too; the gate's light from where it truly is.
   */
  drawIn(see: readonly number[], eye: { at: V3; right: V3; up: V3 }, lit: WorldLight, away: V3 | null = null) {
    const gl = this.gl;
    const program = this.ref.get();
    const w = this.world;
    if (!program || !w || gl.isContextLost()) return;
    const { ship, parked, way, look, light } = w;
    const u = program.u;
    const [cull, mode, blend] = [gl.isEnabled(gl.CULL_FACE), gl.getParameter(gl.CULL_FACE_MODE) as number, gl.isEnabled(gl.BLEND)];
    gl.useProgram(program.program);
    gl.uniform1i(u.u_zero!, 0);
    // (Its eye as it is given here, the scene's own near; the drawing's origin, none near: camera/farOrigin.ts.)
    if (u.u_eyeAt) gl.uniform3fv(u.u_eyeAt, eye.at);
    if (u.u_away) gl.uniform3fv(u.u_away, away ?? [0, 0, 0]);
    gl.uniform1i(u.u_lit!, this.units[0]);
    gl.uniform1i(u.u_glyphs!, this.units[1]);
    gl.activeTexture(gl.TEXTURE0 + this.units[0]);
    gl.bindTexture(gl.TEXTURE_2D, this.depths);
    gl.activeTexture(gl.TEXTURE0 + this.units[1]);
    gl.bindTexture(gl.TEXTURE_2D, this.glyphs);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniformMatrix4fv(u.u_light!, false, light);
    gl.uniformMatrix4fv(u.u_view!, false, times(see, parkedMatrix(parked)));
    gl.uniform3fv(u.u_lid!, six(DOOR).flatMap(([x, v]) => rampAt(REAR.at(x, v, -REAR_SUNK), look.turn)));
    gl.uniform3fv(u.u_sun!, way);
    const at = intoShip(parked, eye.at);
    gl.uniform3fv(u.u_shipEye!, at);
    gl.uniformMatrix4fv(u.u_park!, false, parkedMatrix(parked));
    gl.uniform1f(u.u_lift!, look.lift);
    gl.uniform2f(u.u_power!, look.power.cockpit, look.power.aft);
    if (u.u_panels) gl.uniform2f(u.u_panels, look.panels?.sides ?? look.power.cockpit, look.panels?.dash ?? look.power.cockpit);
    if (u.u_dials) gl.uniform3f(u.u_dials, ...((look.dials ?? [1, 1, 1]).map(dialTurn) as [number, number, number]));
    gl.uniform1f(u.u_door!, look.door);
    gl.uniform1f(u.u_head!, look.head);
    gl.uniform1f(u.u_drive!, look.drive);
    const glow = look.drive * Math.max(0, Math.min(1, look.pods * 2.5 - 1.5));
    gl.uniform1f(u.u_glow!, glow);
    gl.uniform3fv(u.u_right!, intoShip(parked, eye.right, true));
    gl.uniform3fv(u.u_up!, intoShip(parked, eye.up, true));
    gl.uniform3fv(u.u_direct!, lit.direct);
    gl.uniform3fv(u.u_ambient!, lit.ambient);
    gl.uniform3fv(u.u_groundLight!, lit.ground ?? [0, 0, 0]);
    gl.uniform1f(u.u_cd!, lit.cd);
    // (The eye's curve, as the sky's and the land's take it: glSky360.ts, how bright a unit of light is, cd/m²; none while it is not open.)
    gl.uniform2f(u.u_adapted!, lit.adapt, lit.cd > 0 ? 1 / lit.cd : 0);
    const places = podPlaces(look.pods);
    gl.enable(gl.CULL_FACE);
    gl.cullFace(gl.BACK);
    gl.disable(gl.BLEND);
    gl.depthMask(true);
    this.whole(u, 0, ship, look, places, seen(ship, [at[0], at[1] - look.lift, at[2]], look));
    gl.depthMask(false);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    this.pass(u, 2, this.part(ship.glass));
    gl.disable(gl.CULL_FACE);
    for (const { part, side, mesh } of glow > 0 ? this.glows : []) {
      gl.uniformMatrix4fv(u.u_place!, false, matrix(side > 0 ? places[part] : across(places[part])));
      this.pass(u, 4, mesh);
    }
    this.here(u);
    if (look.head > 0) this.pass(u, 4, this.headGlow);
    gl.depthMask(true);
    gl.bindVertexArray(null);
    if (!blend) gl.disable(gl.BLEND);
    gl.cullFace(mode);
    if (cull) gl.enable(gl.CULL_FACE);
    else gl.disable(gl.CULL_FACE);
  }

  /** Draws the ship (none: the grass alone) seen by `eye` on a stage so big (px), lit from `sun` (a way to it). */
  draw(ship: Jumper | null, eye: TreeEye, stage: { width: number; height: number }, dpr: number, sun: V3, look: ShipLook) {
    const gl = this.gl;
    const program = this.ref.get();
    if (!program || gl.isContextLost()) return;
    const [w, h] = [Math.round(stage.width * dpr), Math.round(stage.height * dpr)];
    const l = Math.hypot(sun[0], sun[1], sun[2]) || 1;
    const way: V3 = [sun[0] / l, sun[1] / l, sun[2] / l];
    const u = program.u;
    const pass = (n: number, part: Part) => this.pass(u, n, part);
    const still = () => this.still(u);
    const here = () => this.here(u);
    const places = podPlaces(look.pods);
    const whole = (n: number, ship: Jumper, rooms: Seen = ALL) => this.whole(u, n, ship, look, places, rooms);
    const light = sunView(way, ship, look.turn);
    gl.useProgram(program.program);
    gl.uniform1i(u.u_zero!, 0);
    gl.uniform1i(u.u_lit!, 0);
    gl.uniform1i(u.u_glyphs!, 1);
    gl.uniform3f(u.u_day!, 1, 1, 1);
    gl.uniform1f(u.u_strong!, 1);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, this.glyphs);
    gl.uniformMatrix4fv(u.u_light!, false, light);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, null);
    // (Made again only when what it is made of changes: the sun, the ship or the level it is drawn at, where its ramp, pods, door and weapon bays are.)
    const sunKey = ship && way[1] > -0.05 ? [this.made(ship), ...light, look.turn, look.pods, look.door, look.weapons].join() : '';
    if (sunKey && sunKey !== this.sunKey) {
      // How far from the sun what turns its back on it is: of a wall, its other side (its near one would shade itself).
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.sunward);
      gl.viewport(0, 0, SUN_PX, SUN_PX);
      gl.enable(gl.CULL_FACE);
      gl.cullFace(gl.FRONT);
      gl.disable(gl.BLEND);
      gl.disable(gl.STENCIL_TEST);
      gl.enable(gl.DEPTH_TEST);
      gl.depthMask(true);
      gl.clear(gl.DEPTH_BUFFER_BIT);
      whole(3, ship!);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    }
    this.sunKey = sunKey;
    if (!this.surface) return;
    this.surface.place(w, h, { x: 0, y: 0, w: stage.width, h: stage.height });
    this.surface.bind();
    gl.clearColor(0.72, 0.84, 0.95, 1);
    gl.clearStencil(0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT | gl.STENCIL_BUFFER_BIT);
    gl.disable(gl.CULL_FACE);
    gl.disable(gl.BLEND);
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.bindTexture(gl.TEXTURE_2D, this.depths);
    gl.uniformMatrix4fv(u.u_view!, false, viewMatrix(eye, stage));
    gl.uniform3fv(u.u_lid!, six(DOOR).flatMap(([x, v]) => rampAt(REAR.at(x, v, -REAR_SUNK), look.turn)));
    gl.uniform3fv(u.u_sun!, way);
    gl.uniform3fv(u.u_shipEye!, eye.eye);
    gl.uniform1f(u.u_lift!, look.lift);
    gl.uniform2f(u.u_power!, look.power.cockpit, look.power.aft);
    if (u.u_panels) gl.uniform2f(u.u_panels, look.panels?.sides ?? look.power.cockpit, look.panels?.dash ?? look.power.cockpit);
    if (u.u_dials) gl.uniform3f(u.u_dials, ...((look.dials ?? [1, 1, 1]).map(dialTurn) as [number, number, number]));
    gl.uniform1f(u.u_door!, look.door);
    gl.uniform1f(u.u_head!, look.head);
    gl.uniform1f(u.u_drive!, look.drive);
    // (Their engines light as they come up.)
    const glow = look.drive * Math.max(0, Math.min(1, look.pods * 2.5 - 1.5));
    gl.uniform1f(u.u_glow!, glow);
    gl.uniform3fv(u.u_right!, eye.right);
    gl.uniform3fv(u.u_up!, eye.up);
    still();
    here();
    pass(0, this.ground);
    if (ship) {
      if (way[1] > 0.08) {
        // Its shadow, cool, each pixel of the grass darkened once.
        gl.depthMask(false);
        gl.disable(gl.DEPTH_TEST);
        gl.enable(gl.STENCIL_TEST);
        gl.stencilFunc(gl.EQUAL, 0, 0xff);
        gl.stencilOp(gl.KEEP, gl.KEEP, gl.INCR);
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.ZERO, gl.CONSTANT_COLOR);
        gl.blendColor(0.42, 0.55, 0.76, 1);
        // (Its ramp shut, nothing of its inside reaches past its hull's own shadow.)
        whole(1, ship, look.turn > 0 ? ALL : NONE);
        gl.disable(gl.BLEND);
        gl.disable(gl.STENCIL_TEST);
        gl.enable(gl.DEPTH_TEST);
        gl.depthMask(true);
      }
      // (Every face is wound to be seen from outside it: the cabin's walls from within.)
      gl.enable(gl.CULL_FACE);
      gl.cullFace(gl.BACK);
      whole(0, ship, seen(ship, [eye.eye[0], eye.eye[1] - look.lift, eye.eye[2]], look));
      gl.depthMask(false);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      pass(2, this.part(ship.glass));
      for (const { part, side, mesh } of glow > 0 ? this.glows : []) {
        gl.uniformMatrix4fv(u.u_place!, false, matrix(side > 0 ? places[part] : across(places[part])));
        gl.disable(gl.CULL_FACE);
        pass(4, mesh);
      }
      here();
      if (look.head > 0) {
        gl.disable(gl.CULL_FACE);
        pass(4, this.headGlow);
      }
      gl.disable(gl.BLEND);
      gl.depthMask(true);
      gl.disable(gl.CULL_FACE);
    }
    gl.bindVertexArray(null);
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.activeTexture(gl.TEXTURE0);
  }

  /** Its program as the scene gives every program of it the same light each beat (glTrial.ts, docs/real-sky-plan/09); none till it is ready. */
  get lit(): { p: WebGLProgram; u: Record<string, WebGLUniformLocation> } | null {
    const program = this.ref.get();
    return program ? { p: program.program, u: program.u as Record<string, WebGLUniformLocation> } : null;
  }

  dispose() {
    this.gl.deleteFramebuffer(this.sunward);
    this.gl.deleteTexture(this.depths);
    this.gl.deleteTexture(this.glyphs);
    for (const p of [...this.parts.values(), this.ground, this.headGlow, ...this.glows.map((g) => g.mesh)]) {
      this.gl.deleteVertexArray(p.vao);
      this.gl.deleteBuffer(p.buffer);
      this.gl.deleteBuffer(p.order);
    }
    this.parts.clear();
    if (this.surface) releaseSurface(this.surface);
  }
}
