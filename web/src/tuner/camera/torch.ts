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

/** The block's binding point (lib/glProgram.ts binds every program's `Torch_` there; the world's numbers are at 0). */
export const TORCH_BINDING = 1;

/**
 * The lamp and its beam. `onBody`: where it is on the average man standing straight (lib/character/rig/skeleton.ts REFERENCE: x to his left, y up, z
 * ahead, m), on his upper chest's bone: his right shoulder strap, the lens a little proud of the vest. `aim`: through his own eyes, the beam crosses
 * the view's middle so far ahead (m). `light`: what it gives what faces it a metre away, in the scene's light (1 a channel: the land's in full sun),
 * its colour a white LED's, some 5,500 K; `peak`: what it lights is never brighter than this under it, the more it gets the less it adds (the eye,
 * adapted to the night, sees a pool of light near, not a blown white patch). `lower`: from behind him, so many degrees under where the view looks
 * (a lamp on the chest lights the ground before him). `hot`, `spill`: the beam's bright middle and the broad faint light round it, their half-angles where they
 * are full and where they are gone (degrees: a tactical light's, some 5° and 25°); `spillShare`: how bright the spill is against the middle.
 * `reach`: past it nothing, m (fading from half of it). `day`: how much of it the eye sees in full day, the sun's light all round (the scene's
 * light is as the eye has adapted to it: lib/atmosphere.ts, so a night is drawn about as bright as a dim day, and a lamp some hundreds of times
 * brighter than the moon's light shows at its full strength); `adapted`: or, whatever the hour, where the scene's light (its luminance on level
 * ground) is under this, as much more as it is darker (a cave by day). `soft`: the square of a distance (m) added to its own, so that what is
 * right before the lens is not blown out white. `eases`: how long the beam takes to follow the view, s (docs: sticky, not rigid).
 */
export const TORCH = {
  onBody: [-0.12, 1.4, 0.16] as V3,
  aim: 12,
  lower: 8,
  light: 24,
  peak: 1.1,
  color: [1, 0.96, 0.9] as V3,
  hot: [10, 4],
  spill: [28, 12],
  spillShare: 0.3,
  reach: 60,
  day: 0.03,
  adapted: 0.01,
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
 * How strong the eye sees it, 0 to 1: by how far into the night it is (`night`: 0 full day, 1 full night, as the sky has it), or by how dark the
 * scene is (`light`: its light on level ground, the land's direct and its sky's together), whichever is more.
 */
export function seenIn(light: V3, night: number): number {
  const lum = 0.2126 * light[0] + 0.7152 * light[1] + 0.0722 * light[2];
  return Math.min(1, Math.max(TORCH.day + (1 - TORCH.day) * Math.min(1, Math.max(0, night)), TORCH.adapted / Math.max(lum, 1e-6)));
}

/** The lamp now: where it is, from the eye (m, the chart's axes), the way its beam goes; how strong it is seen (0: off). */
export type TorchNow = { at: V3; to: V3; seen: number };

const cos = (deg: number) => Math.cos((deg * Math.PI) / 180);

/** The block's numbers (std140: five vec4: where the lamp is from the eye and its softening, 0 off; its beam's way and its reach; its light and the most it lights; its cones; its spill's share), from the eye at `eye`. */
export function torchNumbers(t: TorchNow | null, eye: V3): Float32Array {
  const out = new Float32Array(20);
  if (!t || t.seen <= 0) return out;
  const k = TORCH.light * t.seen;
  out.set([t.at[0] - eye[0], t.at[1] - eye[1], t.at[2] - eye[2], TORCH.soft], 0);
  out.set([...t.to, TORCH.reach], 4);
  out.set([TORCH.color[0] * k, TORCH.color[1] * k, TORCH.color[2] * k, TORCH.peak], 8);
  out.set([cos(TORCH.spill[0]), cos(TORCH.spill[1]), cos(TORCH.hot[0]), cos(TORCH.hot[1])], 12);
  out[16] = TORCH.spillShare;
  return out;
}

/**
 * GLSL, once a shader (guarded): his flashlight's light at a place `rel` from the eye (m, the chart's axes) facing `n`; `wrap`: how much of it what faces
 * away still has (a blade or a leaf, lit through: 0 for what is solid). Its beam's middle and spill, as bright as the square of the distance has it, softer
 * within a metre or so of the lens (TORCH.soft); nothing within 15 cm (his own chest, his arms).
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
  return lit / (1.0 + lit.g / torchLight_.a);
}
#endif
`;

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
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
  const under = 1 + (numbers[9]! * k) / numbers[11]!;
  return [(numbers[8]! * k) / under, (numbers[9]! * k) / under, (numbers[10]! * k) / under];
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
  set(t: TorchNow | null, eye: V3) {
    const numbers = torchNumbers(t, eye);
    const key = numbers.join();
    if (key === this.last) return;
    this.last = key;
    const { gl } = this;
    gl.bindBuffer(gl.UNIFORM_BUFFER, this.buffer);
    gl.bufferSubData(gl.UNIFORM_BUFFER, 0, numbers);
  }
}
