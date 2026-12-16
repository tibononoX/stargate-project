// The place's lamps: every light of the world but the sky's bodies (whose light is the scene's `u_direct` and `u_ambient`), the same for everything drawn
// (docs/real-sky-plan/09: one light for everything). His flashlight (torch.ts) and the gate's own light; a lamp to come goes here, and every drawing has it
// at once (sceneLight.test.ts holds each of them to it). Each drawing keeps its own look of the sun and the sky.
//
// The gate's light is Play in 3D's own, in the scene's units as the sun's and the flashlight's (the owner, 2026-12-14: "redo the gate light with our latest
// light engine"; before, the 2D game's spill, lib/glSpill.ts, made as bright by a factor, gateWorld.ts spillExposure): the event horizon a disc of light as
// bright all over, HORIZON_CD, both its faces; the kawoosh a ball of the same light as it comes out; each lit chevron a small orange lamp. Their numbers
// in one block every program reads (`Gate_`), written once a frame (`GateBlock`), as the flashlight's: no program compiled again for them, none given
// them one by one. No shadows of their own but whoever walks before the disc (`hidden`).
// Pure but `GateBlock`.
import { HORIZON_RADIUS } from '../../lib/gateShine.ts';
import { PLUME_COLOR, SHIMMER, SPREADS, STRETCH } from '../../lib/gateSpill.ts';
import { CHEVRON_LIGHT } from '../../lib/gateLight.ts';
import { TORCH_GLSL } from './torch.ts';
import type { V3 } from './light.ts';

/** How far the gate's light goes, m (none past it; faded out from 60 % of it). */
export const GLOWS = 100;
/**
 * How bright the event horizon is, cd/m²: a big soft blue lamp, as bright as a daylit cloud (docs/real-sky-plan/05 phase 5). On what faces it, pi times
 * that times how much of the view the disc fills from there (R²/(R²+d²) straight before it): some 6,700 lux 5 m before it, 520 at 20 m; by day a blue cast
 * on what faces it, some 6 % of the sun's light 5 m off, plain in the shade; at night a bright pool the eye closes for.
 */
export const HORIZON_CD = 10_000;
/** The kawoosh as bright as the water it is thrown out of, cd/m², at its strongest (lib/vortex.ts plumeLamp's power 1). */
export const KAWOOSH_CD = HORIZON_CD;
/** A lit chevron's lamp, cd: its orange glass, some 0.04 m², as bright as a lamp's diffuser (4,000 cd/m², the puddle jumper's: ships/glShip.ts GLOWS). */
export const CHEVRON_CD = 150;
/** The points over the disc its light is summed from (a golden spiral); how soft it is close to one of them, m² (within some 0.7 m). */
export const GATE_POINTS = 12;
const SOFT = 0.5;
/** The Sun's light at the Earth, lux: what the scene's light counts in (light.ts starLight). */
export const SUN_LUX = 127_000;
/** The block's binding point (lib/glProgram.ts binds every program's `Gate_` there). */
export const GATE_BINDING = 3;
/** The most chevrons lit. */
const MOST = 9;
/** The most patches of molten rock lighting what is round the eye (lavaLight.ts); how far each does, m; how bright it is on the whole, cd/m² (firePaint.ts MOLTEN.mean). */
export const MOST_LAVA = 8;
export const LAVA_REACH = 140;
export const LAVA_CD = 3000;
const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(+v.toFixed(8)));
/** The waves' picture holds so many of the disc's radii round its middle (lib/glSpill.ts Waves). */
const WAVES_HOLD = 2;

/** Its colour made as bright as white (its luminance 1). */
const unit = (c: readonly number[]): V3 => {
  const l = Math.max(1e-6, 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!);
  return [c[0]! / l, c[1]! / l, c[2]! / l];
};
const CHEVRON_COLOR = unit(CHEVRON_LIGHT.split(',').map(Number));
const PLUME_LIGHT = unit(PLUME_COLOR);

/** The gate's lamps now, on its chart (m: its foot at 0, its front towards +z). */
export type GateLampsNow = {
  /** The disc's middle over its ground; how low it shows (none of it under that: what it stands on). */
  centre: number;
  low: number;
  /** The event horizon: how strong now, 0 to 1 (its flicker, lib/horizonGlow.ts), its colour (any brightness); none: shut. */
  horizon: { level: number; color: readonly number[] } | null;
  /** The kawoosh: how far out its middle is, its size, m; how strong (lib/vortex.ts plumeLamp). None: not out. */
  plume: { z: number; r: number; power: number } | null;
  /** Each lit chevron's lamp. */
  chevrons: readonly V3[];
  /** How much its waves show on what it lights: 1 as they are (lib/gateLighting.ts). */
  waves: number;
};

/**
 * The block's numbers (std140, `Gate_`): on, its waves' share, how low the disc shows, its middle's height; the disc's light by colour (cd/m² in the
 * scene's units: as open as the eye is, `open`, over pi and the Sun's lux, as torch.ts counts its candela) and its radius; the kawoosh's middle and size,
 * its light; the chevrons' light each and how many, then where each is. All 0 while it is dark or not on this chart (`g` none). Then what is molten round the eye (`lava`: where from it, how much, m²).
 */
export function gateNumbers(g: GateLampsNow | null, open = Math.PI * SUN_LUX, lava: readonly (readonly [number, number, number, number])[] = []): Float32Array {
  const out = new Float32Array(4 * (6 + MOST + MOST_LAVA));
  const at = 4 * (5 + MOST);
  out.set([Math.min(MOST_LAVA, lava.length), open], at);
  lava.slice(0, MOST_LAVA).forEach((v, i) => out.set(v, at + 4 + 4 * i));
  if (!g || (!g.horizon && !g.chevrons.length)) return out;
  const k = open / (Math.PI * SUN_LUX);
  out.set([1, g.waves, g.low, g.centre], 0);
  const h = g.horizon ? unit(g.horizon.color).map((c) => c * HORIZON_CD * g.horizon!.level * k) : [0, 0, 0];
  out.set([...h, HORIZON_RADIUS], 4);
  if (g.horizon && g.plume) {
    out.set([g.plume.z, g.plume.r, 0, 0], 8);
    out.set(PLUME_LIGHT.map((c) => c * KAWOOSH_CD * g.plume!.power * k), 12);
  }
  const lit = g.chevrons.slice(0, MOST);
  out.set([...CHEVRON_COLOR.map((c) => c * CHEVRON_CD * k), lit.length], 16);
  lit.forEach((at, i) => out.set(at, 20 + 4 * i));
  return out;
}

/**
 * GLSL, once a shader (guarded): the gate's light at a place `at` (m, on its chart) facing `n`, its blue (the event horizon's and the kawoosh's, which its
 * waves are thrown over: `shimmer`) and its orange (the chevrons'), in the scene's light before the eye's curve; none while it is dark or past its reach.
 */
export const GATE_LIGHT_GLSL = `
#ifndef GATE_LIGHT_ONCE
#define GATE_LIGHT_ONCE
layout(std140) uniform Gate_ {
  highp vec4 gateOn_;
  highp vec4 gateDisc_;
  highp vec4 gatePlume_;
  highp vec4 gatePlumeLight_;
  highp vec4 gateChevrons_;
  highp vec4 gateLamps_[${MOST}];
  // What is molten round the eye (lavaLight.ts): how many, how open the eye is; each, from the eye, and how much of it, m².
  highp vec4 lavaOn_;
  highp vec4 lavaAt_[${MOST_LAVA}];
};
// Whoever walks: where their feet are (glTrial.ts gives every program of the scene the same; the DHD's, lib/dhd/glDhd.ts, has it already).
#ifndef STANDS_DECLARED
uniform vec3 u_stands;
#endif
// The event horizon's waves as it throws them (gateWorld.ts WAVES_UNIT).
uniform sampler2D u_gateWaves;
// How much of the event horizon whoever walks hides from there: its light is broad, their shadow softer and fainter the farther it falls.
float hidden(vec3 at) {
  vec3 to = vec3(0.0, gateOn_.w, 0.0) - at;
  vec2 far = u_stands.xz - at.xz;
  if (at.y - u_stands.y > 0.5 && length(far) < 0.6) return 0.0;
  float k = clamp(dot(far, to.xz) / max(dot(to.xz, to.xz), 0.01), 0.0, 1.0);
  float off = length(far - to.xz * k);
  float soft = 0.05 + length(to.xz) * k * 2.6 / max(length(u_stands.xz), 2.0);
  float high = at.y + to.y * k - u_stands.y;
  return min(0.85, 0.3 / (0.2 + soft)) * (1.0 - smoothstep(0.24 - soft, 0.24 + soft, off)) * (1.0 - smoothstep(1.75 - soft, 1.75 + soft, high)) * step(-0.5, high);
}
// The event horizon's waves, thrown from it, broader the farther: about 1 (as the 2D game's, lib/glSpill.ts).
float shimmer(vec3 p) {
  float wide = 1.0 + abs(p.z) / ${SPREADS.toFixed(1)};
  vec2 q = vec2(p.x, p.y - gateOn_.w) / (${HORIZON_RADIUS.toFixed(3)} * wide);
  float by = gateOn_.y * ${SHIMMER.toFixed(2)} * min(1.0, abs(p.z) / 1.6) / (1.0 + abs(p.z) / 22.0) * (1.0 - smoothstep(0.7, 2.1, length(q)));
  q.y += ${(SPREADS / HORIZON_RADIUS / STRETCH).toFixed(3)} * log(wide);
  return 1.0 + by * (2.0 * textureLod(u_gateWaves, q / ${(2 * WAVES_HOLD).toFixed(1)} + 0.5, 0.0).r - 1.0);
}
void gateOn(vec3 at, vec3 n, out vec3 blue, out vec3 orange) {
  blue = vec3(0.0);
  orange = vec3(0.0);
  float off = length(at);
  if (gateOn_.x < 0.5 || off > ${GLOWS}.0) return;
  // (The disc: what of it is over what it stands on, each point of it as bright, both its faces; on a face as square as it is to it, as square as the disc
  // is to the way between them, over the square of their distance. At most as much as a sky of it would give.)
  float e = 0.0;
  for (int i = 0; i < ${GATE_POINTS}; i++) {
    float r = sqrt((float(i) + 0.5) / ${GATE_POINTS}.0) * gateDisc_.w;
    float a = float(i) * 2.39996;
    vec3 v = vec3(cos(a) * r, gateOn_.w + sin(a) * r, 0.0);
    float shows = step(gateOn_.z, v.y);
    v -= at;
    float d2 = dot(v, v) + ${SOFT.toFixed(1)};
    e += shows * max(0.0, dot(n, v)) * abs(v.z) / (d2 * d2);
  }
  blue = gateDisc_.rgb * min(3.1415927, e * 3.1415927 * gateDisc_.w * gateDisc_.w / ${GATE_POINTS}.0);
  // (The kawoosh: a big soft ball of the same light, a little round what faces away; the ring and its disc hide half of it from behind them.)
  if (gatePlume_.y > 0.0) {
    vec3 v = vec3(0.0, gateOn_.w, gatePlume_.x) - at;
    float d2 = dot(v, v);
    float faces = max(0.0, (dot(n, v) / sqrt(d2 + 0.01) + 0.25) / 1.25);
    blue += gatePlumeLight_.rgb * faces * 3.1415927 * gatePlume_.y * gatePlume_.y / (gatePlume_.y * gatePlume_.y + d2) * (at.z < 0.0 ? 0.5 : 1.0);
  }
  blue *= (1.0 - hidden(at)) * (1.0 - smoothstep(${(GLOWS * 0.6).toFixed(1)}, ${GLOWS}.0, off));
  // (Each lit chevron: a small lamp, its candela over the square of the distance.)
  for (int i = 0; i < ${MOST}; i++) {
    if (float(i) >= gateChevrons_.w) break;
    vec3 v = gateLamps_[i].xyz - at;
    float d2 = dot(v, v);
    orange += gateChevrons_.rgb * max(0.0, dot(n, v) / sqrt(d2 + 0.01)) / (d2 + 0.05);
  }
}
// Molten rock's light at rel from the eye on what faces n (lavaLight.ts): each a patch of it, its light on what is turned to it, some round what faces away.
vec3 lavaLit(vec3 rel, vec3 n, float wrap) {
  float e = 0.0;
  for (int i = 0; i < ${MOST_LAVA}; i++) {
    if (float(i) >= lavaOn_.x) break;
    vec3 v = lavaAt_[i].xyz - rel;
    float d2 = dot(v, v);
    e += lavaAt_[i].w * clamp((dot(n, v) / sqrt(d2 + 0.01) + 0.35 + wrap) / (1.35 + wrap), 0.0, 1.0) / (d2 + 0.3183 * lavaAt_[i].w + 1.0) * (1.0 - smoothstep(${f(LAVA_REACH * 0.5)}, ${f(LAVA_REACH)}, sqrt(d2)));
  }
  return vec3(1.0, 0.36, 0.08) * (${f(LAVA_CD / (Math.PI * SUN_LUX))} * lavaOn_.y * e);
}
#endif
`;

/**
 * GLSL, once a shader (guarded): the place's lamps on a face, in the scene's light before the eye's curve (what the face reflects times it, with the
 * sun's and the sky's). `rel`: where it is from the eye (m, the chart's axes); `n`: which way it faces; `wrap`: how much of the light what faces away
 * still has (a blade or a leaf, lit through: 0 for what is solid); `gate`: the gate's light there, as the drawing has it (gateLight), or none.
 */
export const LAMPS_GLSL = `${TORCH_GLSL}
#ifndef LAMPS_ONCE
#define LAMPS_ONCE
vec3 lampsOn(vec3 rel, vec3 n, float wrap, vec3 gate) {
#if defined(GATE_LIGHT_ONCE) && !defined(OWN_LAVA_LIGHT)
  if (lavaOn_.x > 0.0) return torchOn(rel, n, wrap) + gate + lavaLit(rel, n, wrap);
#endif
  return torchOn(rel, n, wrap) + gate;
}
#endif
`;

/**
 * GLSL, once a shader (guarded): the gate's light at a place `at` (on its chart) facing `n`, worked out there or from what its corners had of it
 * (glsl.ts GATE_CORNER_GLSL's v_blue and v_orange), the waves thrown over its blue; then the place's lamps with the gate's worked out there.
 */
export const GATE_LAMPS_GLSL = `${GATE_LIGHT_GLSL}${LAMPS_GLSL}
#ifndef GATE_LAMPS_ONCE
#define GATE_LAMPS_ONCE
vec3 gateLight(vec3 at, vec3 blue, vec3 orange) { return gateOn_.x > 0.5 && length(at) < ${GLOWS}.0 ? blue * shimmer(at) + orange : vec3(0.0); }
vec3 gateLight(vec3 at, vec3 n) {
  if (gateOn_.x < 0.5 || length(at) > ${GLOWS}.0) return vec3(0.0);
  vec3 blue, orange;
  gateOn(at, n, blue, orange);
  return blue * shimmer(at) + orange;
}
vec3 lampsOn(vec3 at, vec3 rel, vec3 n, float wrap) { return lampsOn(rel, n, wrap, gateLight(at, n)); }
#endif
`;

/** The gate's light at `at` facing `n`, as GATE_LIGHT_GLSL's gateOn has it from the block's numbers, its waves and whoever walks left out (the tests', the eye's meter). */
export function gateLightAt(numbers: Float32Array, at: V3, n: V3): { blue: V3; orange: V3 } {
  const blue = [0, 0, 0];
  const orange = [0, 0, 0];
  const off = Math.hypot(...at);
  if (numbers[0]! < 0.5 || off > GLOWS) return { blue: [0, 0, 0], orange: [0, 0, 0] };
  const [centre, low, R] = [numbers[3]!, numbers[2]!, numbers[7]!];
  const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
  let e = 0;
  for (let i = 0; i < GATE_POINTS; i++) {
    const r = Math.sqrt((i + 0.5) / GATE_POINTS) * R;
    const a = i * 2.39996;
    const p = [Math.cos(a) * r, centre + Math.sin(a) * r, 0];
    const shows = p[1]! >= low ? 1 : 0;
    const v = [p[0]! - at[0], p[1]! - at[1], p[2]! - at[2]];
    const d2 = dot(v, v) + SOFT;
    e += (shows * Math.max(0, dot(n, v)) * Math.abs(v[2]!)) / (d2 * d2);
  }
  const disc = Math.min(Math.PI, (e * Math.PI * R * R) / GATE_POINTS);
  for (let c = 0; c < 3; c++) blue[c] = numbers[4 + c]! * disc;
  if (numbers[9]! > 0) {
    const v = [-at[0], centre - at[1], numbers[8]! - at[2]];
    const d2 = dot(v, v);
    const faces = Math.max(0, (dot(n, v) / Math.sqrt(d2 + 0.01) + 0.25) / 1.25);
    const r2 = numbers[9]! ** 2;
    for (let c = 0; c < 3; c++) blue[c]! += (numbers[12 + c]! * faces * Math.PI * r2) / (r2 + d2) * (at[2] < 0 ? 0.5 : 1);
  }
  const fade = 1 - smooth(GLOWS * 0.6, GLOWS, off);
  for (let c = 0; c < 3; c++) blue[c]! *= fade;
  for (let i = 0; i < numbers[19]!; i++) {
    const v = [numbers[20 + 4 * i]! - at[0], numbers[21 + 4 * i]! - at[1], numbers[22 + 4 * i]! - at[2]];
    const d2 = dot(v, v);
    const k = Math.max(0, dot(n, v) / Math.sqrt(d2 + 0.01)) / (d2 + 0.05);
    for (let c = 0; c < 3; c++) orange[c]! += numbers[16 + c]! * k;
  }
  return { blue: blue as unknown as V3, orange: orange as unknown as V3 };
}
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/** The gate's numbers in their block, at GATE_BINDING, for every program of the scene. */
export class GateBlock {
  private readonly buffer: WebGLBuffer;
  private last = '';
  constructor(private readonly gl: WebGL2RenderingContext) {
    this.buffer = gl.createBuffer()!;
    gl.bindBufferBase(gl.UNIFORM_BUFFER, GATE_BINDING, this.buffer);
    gl.bufferData(gl.UNIFORM_BUFFER, gateNumbers(null), gl.DYNAMIC_DRAW);
  }

  /** Its numbers now (nothing sent when they are the same as last time: dark, most of the time). */
  set(g: GateLampsNow | null, open: number, lava: readonly (readonly [number, number, number, number])[] = []) {
    const numbers = gateNumbers(g, open, lava);
    const key = numbers.join();
    if (key === this.last) return;
    this.last = key;
    const { gl } = this;
    gl.bindBuffer(gl.UNIFORM_BUFFER, this.buffer);
    gl.bufferSubData(gl.UNIFORM_BUFFER, 0, numbers);
  }
}
