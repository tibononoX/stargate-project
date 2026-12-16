// His flashlight, in Play in 3D (the owner's request, 2026-12-13: "Add a flashlight to the player, toggle with Flashlight keybind, T by default"; the key:
// lib/character/useKey.ts). A lamp on his vest's right shoulder strap, as a soldier carries one: its beam where he looks through his own eyes, where he faces
// from behind him (as high as the view looks), easing after either. Its light is the only one it adds (docs/LOOK_RULES.md: no light from nowhere): on the
// land, the grass, the trees, the rocks, the gate, the DHD, him, each lit by its own colour, faint by day (the eye has the sun's light to take in), a beam
// by night or in a cave.
//
// It reaches every program of the scene as the world's numbers do (worldGlsl.ts): one small block that each reads (TORCH_GLSL), written once a frame
// (`TorchBlock`), so that no program is compiled again for it nor any uniform set program by program. No shadow of its own: the lamp is a hand's
// breadth from the eye, and what it lights hides its own shadow from there; a shadow map of its own would draw the near scene once more each frame.
// Pure but `TorchBlock`.
import type { V3 } from './light.ts';

/** The Sun's light at the Earth, lux: what the scene's light counts in (1: a white matte ground under it, over pi, times the eye). */
const SUN_LUX = 127_000;

/** The block's binding point (lib/glProgram.ts binds every program's `Torch_` there; the world's numbers are at 0). */
export const TORCH_BINDING = 1;

/**
 * The lamp and its beam. `onBody`: where it is on the average man standing straight (lib/character/rig/skeleton.ts REFERENCE: x to his left, y up, z
 * ahead, m), on his upper chest's bone: his right shoulder strap, the lens a little proud of the vest. `aim`: through his own eyes, the beam crosses
 * the view's middle so far ahead (m). `candela`: how bright its beam's middle is, cd (a tactical light's, some 600 lumens: 890 lux on what faces it
 * 3 m off; docs/real-sky-plan/05 phase 5), its colour a white LED's, some 5,500 K: lit by it as by the sun and the sky, through the same eye, faint
 * by day, a beam by night or in a cave, with no night of its own. `lower`: from behind him, so many degrees under where the view looks (a lamp on
 * the chest lights the ground before him). `hot`, `spill`: the beam's bright middle and the broad faint light round it, their half-angles where they
 * are full and where they are gone (degrees: a tactical light's, some 5° and 25°); `spillShare`: how bright the spill is against the middle.
 * `reach`: past it nothing, m (fading from half of it: at 100 m it gives as much as a full moon). `soft`: the square of a distance (m) added to its
 * own, the lens's breadth: what is right before it not lit past what it can give. `eases`: how long the beam takes to follow the view, s (docs:
 * sticky, not rigid).
 */
export const TORCH = {
  onBody: [-0.12, 1.4, 0.16] as V3,
  aim: 12,
  lower: 8,
  candela: 8000,
  color: [1, 0.96, 0.9] as V3,
  hot: [10, 4],
  spill: [28, 12],
  spillShare: 0.3,
  reach: 200,
  soft: 1,
  eases: 0.06,
} as const;

const unit = (v: V3): V3 => {
  const n = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};

/** The way the eye looks, from its turn and how far down it looks (radians, as glTrial.ts turns the view: pitch above 0 down). */
export const lookOf = (yaw: number, pitch: number): V3 => [-Math.sin(yaw) * Math.cos(pitch), -Math.sin(pitch), -Math.cos(yaw) * Math.cos(pitch)];

/**
 * Which way the beam goes from the lamp `at`: through his own eyes (`eyes`), to the point `TORCH.aim` ahead of the eye in the middle of the view;
 * from behind him, where he faces (`facing`: the character's, his way `[sin, cos]`), a little under where the view looks.
 */
export function beamOf(at: V3, eye: { x: number; y: number; z: number; yaw: number; pitch: number }, facing: number, eyes: boolean): V3 {
  const look = lookOf(eye.yaw, eye.pitch);
  if (eyes) return unit([eye.x + look[0] * TORCH.aim - at[0], eye.y + look[1] * TORCH.aim - at[1], eye.z + look[2] * TORCH.aim - at[2]]);
  const pitch = Math.asin(Math.max(-1, Math.min(1, -look[1]))) + (TORCH.lower * Math.PI) / 180;
  return unit([Math.sin(facing) * Math.cos(pitch), -Math.sin(pitch), Math.cos(facing) * Math.cos(pitch)]);
}

/** The beam eased towards where it is to go, over `dt` s. */
export function easedBeam(was: V3 | null, to: V3, dt: number): V3 {
  if (!was) return to;
  const k = 1 - Math.exp(-dt / TORCH.eases);
  return unit([was[0] + (to[0] - was[0]) * k, was[1] + (to[1] - was[1]) * k, was[2] + (to[2] - was[2]) * k]);
}

/**
 * His flashlight's pool on the land before him, as the eye's meter takes it (glSky360.ts), as a share of the Sun's light from the Earth, by colour: its light
 * where its beam meets the view's middle (TORCH.aim), its middle's and its spill's, on half of the land in view. What the eye closes for, looking into it.
 */
export function torchPool(on: boolean, lamp: Lamp = TORCH, far: number = TORCH.aim): V3 {
  const k = on ? ((lamp.candela * (0.5 + 0.5 * lamp.spillShare)) / (far * far) / SUN_LUX) * 0.5 : 0;
  return [lamp.color[0] * k, lamp.color[1] * k, lamp.color[2] * k];
}

/** A lamp's beam as `TORCH` gives his flashlight's: another lamp's (the puddle jumper's headlight, jumperHere.ts HEADLAMP). */
export type Lamp = { candela: number; color: V3; hot: readonly [number, number]; spill: readonly [number, number]; spillShare: number; reach: number; soft: number };
const cos = (deg: number) => Math.cos((deg * Math.PI) / 180);
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
/**
 * A lamp's pool far off (a headlight's, jumperHere.ts HEADLAMP), as the eye's meter takes it: its beam read all over, `rings` of them (degrees off its middle) `round` ways
 * each, each ray's light where it meets the land on as much of the view as it lights (`view`: how wide the view is, steradians), fading towards its reach as it is drawn. So
 * many of them a frame (`each`), the others as last read; eased over `eases` s by how many times (`least`: lux as good as none), at once as it comes on (`first` s). Before, by two rays alone: as the jumper levelled, hovering, one met the
 * land all at once and the whole night round it darkened by some 40 % (the owner's video, 2026-12-16).
 */
export const BEAM = { rings: [2, 5, 9, 14, 20, 26], edges: [0, 3.5, 7, 11.5, 17, 23, 30], round: 8, view: 1.3, each: 4, eases: 1, first: 0.5, least: 0.01 } as const;
type Ray = { way: V3; share: number };
/** Its rays from its middle (its way z, up y), one ring then another, so that a few of them already say how it lies; how much of the view each lights. */
const RAYS: readonly Ray[] = Array.from({ length: BEAM.rings.length * BEAM.round }, (_, n) => {
  const [ring, k] = [(n * 5) % BEAM.rings.length, (Math.floor(n / BEAM.rings.length) * 3) % BEAM.round];
  const [off, round] = [(BEAM.rings[ring]! * Math.PI) / 180, (2 * Math.PI * (k + (ring % 2) / 2)) / BEAM.round];
  return { way: [Math.sin(off) * Math.cos(round), Math.sin(off) * Math.sin(round), Math.cos(off)], share: (2 * Math.PI * (cos(BEAM.edges[ring]!) - cos(BEAM.edges[ring + 1]!))) / BEAM.round / BEAM.view };
});
/** One ray's light where it meets the land (`ground`, the chart's height), lux times its share of the view; none where it meets none within the lamp's reach. */
function rayLux(lamp: Lamp, at: V3, to: V3, ground: (x: number, z: number) => number, r: Ray): number {
  const flat = Math.hypot(to[0], to[2]) || 1e-6;
  const right: V3 = [to[2] / flat, 0, -to[0] / flat];
  const up: V3 = [to[1] * right[2] - to[2] * right[1], to[2] * right[0] - to[0] * right[2], to[0] * right[1] - to[1] * right[0]];
  const way = [0, 1, 2].map((i) => right[i]! * r.way[0] + up[i]! * r.way[1] + to[i]! * r.way[2]) as unknown as V3;
  const middle = r.way[2];
  const candela = lamp.candela * (lamp.spillShare * smooth(cos(lamp.spill[0]), cos(lamp.spill[1]), middle) + (1 - lamp.spillShare) * smooth(cos(lamp.hot[0]), cos(lamp.hot[1]), middle));
  let last = 1;
  for (let d = 1; d <= lamp.reach; d *= 1.12) {
    if (at[1] + way[1] * d <= ground(at[0] + way[0] * d, at[2] + way[2] * d)) {
      // (Between its last two steps, so that it never jumps from one to the next as it turns.)
      const over = (t: number) => at[1] + way[1] * t - ground(at[0] + way[0] * t, at[2] + way[2] * t);
      const [a, b] = [Math.max(0, over(last)), Math.min(0, over(d))];
      const met = last + (d - last) * (a - b > 1e-6 ? a / (a - b) : 1);
      return (candela * r.share * (1 - smooth(0.5 * lamp.reach, lamp.reach, met))) / (met * met + lamp.soft);
    }
    last = d;
  }
  return 0;
}
const asSun = (lamp: Lamp, lux: number): V3 => [(lamp.color[0] * lux) / SUN_LUX, (lamp.color[1] * lux) / SUN_LUX, (lamp.color[2] * lux) / SUN_LUX];
/** Its pool read all at once, as a share of the Sun's light from the Earth, by colour. */
export const beamPool = (lamp: Lamp, at: V3, to: V3, ground: (x: number, z: number) => number): V3 => asSun(lamp, RAYS.reduce((sum, r) => sum + rayLux(lamp, at, to, ground, r), 0));
/** The same, a few rays a frame, eased (`BEAM`). */
export class BeamMeter {
  private readonly read = new Float64Array(RAYS.length).fill(-1);
  private next = 0;
  private lit = 0;
  private lux = 0;
  /** Its pool now, `dt` s after the last; `on`: whether it is lit at all. */
  pool(on: boolean, lamp: Lamp, at: V3, to: V3, ground: (x: number, z: number) => number, dt: number): V3 {
    if (!on) {
      this.read.fill(-1);
      [this.lit, this.lux] = [0, 0];
      return [0, 0, 0];
    }
    for (let k = 0; k < BEAM.each; k++) {
      this.read[this.next] = rayLux(lamp, at, to, ground, RAYS[this.next]!);
      this.next = (this.next + 1) % RAYS.length;
    }
    // (Those not read yet, as the others on the whole.)
    let [sum, of, all] = [0, 0, 0];
    for (const [k, r] of RAYS.entries()) {
      all += r.share;
      if (this.read[k]! >= 0) [sum, of] = [sum + this.read[k]!, of + r.share];
    }
    const now = (sum * all) / of;
    // (By how many times, as an eye takes it: from the ground just under it as it takes off, hundreds of times the light farther up, the night would stay black for seconds.)
    const [from, to_] = [Math.log(this.lux + BEAM.least), Math.log(now + BEAM.least)];
    this.lux = Math.exp(from + (to_ - from) * (1 - Math.exp(-dt / (this.lit < BEAM.first ? 0.1 : BEAM.eases)))) - BEAM.least;
    this.lit += dt;
    return asSun(lamp, this.lux);
  }
}

/** The lamp now: where it is, from the eye (m, the chart's axes), the way its beam goes; on (1) or off (0); its beam, his flashlight's unless given. */
export type TorchNow = { at: V3; to: V3; seen: number; lamp?: Lamp };

/**
 * The block's numbers (std140: five vec4: where the lamp is from the eye and its softening, 0 off; its beam's way and its reach; its light; its cones; its
 * spill's share), from the eye at `eye`, the eye as open as `open` (its exposure times its adaptation; the default: its light in lux).
 */
export function torchNumbers(t: TorchNow | null, eye: V3, open = Math.PI * SUN_LUX): Float32Array {
  const out = new Float32Array(20);
  if (!t || t.seen <= 0) return out;
  const l = t.lamp ?? TORCH;
  // (Its candela as the scene's light: lux over the Sun's from the Earth, over pi, times the eye's opening, as the sun's and the sky's are: light.ts starLight.)
  const k = (l.candela * t.seen * open) / (Math.PI * SUN_LUX);
  out.set([t.at[0] - eye[0], t.at[1] - eye[1], t.at[2] - eye[2], l.soft], 0);
  out.set([...t.to, l.reach], 4);
  out.set([l.color[0] * k, l.color[1] * k, l.color[2] * k, 0], 8);
  out.set([cos(l.spill[0]), cos(l.spill[1]), cos(l.hot[0]), cos(l.hot[1])], 12);
  out[16] = l.spillShare;
  return out;
}

/**
 * GLSL, once a shader (guarded): his flashlight's light at a place `rel` from the eye (m, the chart's axes) facing `n`, in the scene's light before the eye's
 * curve (what it reflects times it, with the sun's and the sky's); `wrap`: how much of it what faces away still has (a blade or a leaf, lit through: 0 for
 * what is solid). Its beam's middle and spill, as bright as the square of the distance has it, softer within a metre or so of the lens (TORCH.soft); nothing
 * within 15 cm (his own chest, his arms).
 */
export const TORCH_GLSL = `
#ifndef TORCH_ONCE
#define TORCH_ONCE
layout(std140) uniform Torch_ {
  highp vec4 torchAt_;
  highp vec4 torchTo_;
  highp vec4 torchLight_;
  highp vec4 torchCone_;
  highp vec4 torchMore_;
};
vec3 torchOn(vec3 rel, vec3 n, float wrap) {
  if (torchAt_.w <= 0.0) return vec3(0.0);
  vec3 v = rel - torchAt_.xyz;
  float d2 = dot(v, v);
  if (d2 >= torchTo_.w * torchTo_.w) return vec3(0.0);
  float d = sqrt(d2);
  vec3 l = v / max(d, 1e-4);
  float a = dot(l, torchTo_.xyz);
  float cone = torchMore_.x * smoothstep(torchCone_.x, torchCone_.y, a) + (1.0 - torchMore_.x) * smoothstep(torchCone_.z, torchCone_.w, a);
  float faces = clamp((wrap - dot(n, l)) / (1.0 + wrap), 0.0, 1.0);
  vec3 lit = torchLight_.rgb * (cone * faces * (1.0 - smoothstep(0.5 * torchTo_.w, torchTo_.w, d)) * smoothstep(0.15, 0.4, d) / (d2 + torchAt_.w));
  return lit;
}
#endif
`;

/** The same as TORCH_GLSL's torchOn, from the block's numbers (the tests' and the benches'). */
export function torchLightAt(numbers: Float32Array, rel: V3, n: V3, wrap = 0): V3 {
  if (numbers[3]! <= 0) return [0, 0, 0];
  const v: V3 = [rel[0] - numbers[0]!, rel[1] - numbers[1]!, rel[2] - numbers[2]!];
  const d2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
  const reach = numbers[7]!;
  if (d2 >= reach * reach) return [0, 0, 0];
  const d = Math.sqrt(d2);
  const l = v.map((c) => c / Math.max(d, 1e-4));
  const a = l[0]! * numbers[4]! + l[1]! * numbers[5]! + l[2]! * numbers[6]!;
  const spill = numbers[16]!;
  const cone = spill * smooth(numbers[12]!, numbers[13]!, a) + (1 - spill) * smooth(numbers[14]!, numbers[15]!, a);
  const faces = Math.min(1, Math.max(0, (wrap - (n[0] * l[0]! + n[1] * l[1]! + n[2] * l[2]!)) / (1 + wrap)));
  const k = (cone * faces * (1 - smooth(0.5 * reach, reach, d)) * smooth(0.15, 0.4, d)) / (d2 + numbers[3]!);
  return [numbers[8]! * k, numbers[9]! * k, numbers[10]! * k];
}

/** The block in a context: made (off) as the scene's renderer is, before anything reads it; written once a frame. */
export class TorchBlock {
  private readonly buffer: WebGLBuffer;
  private last = '';
  constructor(private readonly gl: WebGL2RenderingContext) {
    this.buffer = gl.createBuffer()!;
    gl.bindBufferBase(gl.UNIFORM_BUFFER, TORCH_BINDING, this.buffer);
    gl.bufferData(gl.UNIFORM_BUFFER, torchNumbers(null, [0, 0, 0]), gl.DYNAMIC_DRAW);
  }

  /** Its numbers now (nothing sent when they are the same as last time: off, most of the time). */
  set(t: TorchNow | null, eye: V3, open: number) {
    const numbers = torchNumbers(t, eye, open);
    const key = numbers.join();
    if (key === this.last) return;
    this.last = key;
    const { gl } = this;
    gl.bindBuffer(gl.UNIFORM_BUFFER, this.buffer);
    gl.bufferSubData(gl.UNIFORM_BUFFER, 0, numbers);
  }
}
