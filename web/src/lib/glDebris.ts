// The storm's debris drawn (lib/debris.ts: where each is): one small quad each, its shape cut in it, flat, in two tones, its edge crisp.
import { DEBRIS_NUMBERS, MOST_DEBRIS } from './debris.ts';

export const VS_DEBRIS = `#version 300 es
layout(location = 0) in vec2 a_unit;
uniform vec4 u_box;
uniform vec4 u_bits[${(MOST_DEBRIS * DEBRIS_NUMBERS) / 4}];
out vec2 v_at;
flat out vec4 v_of;
void main() {
  vec4 a = u_bits[2 * gl_InstanceID];
  v_of = u_bits[2 * gl_InstanceID + 1];
  v_at = a_unit * 2.0 - 1.0;
  // (Seen edge on as it tumbles, never quite gone.)
  vec2 e = v_at * vec2(a.z, a.z * (0.18 + 0.82 * abs(v_of.x)));
  vec2 p = a.xy + vec2(e.x * cos(a.w) - e.y * sin(a.w), e.x * sin(a.w) + e.y * cos(a.w));
  p = (p - u_box.xy) / u_box.zw * 2.0 - 1.0;
  gl_Position = vec4(p.x, -p.y, 0.0, 1.0);
}`;

export const FS_DEBRIS = `#version 300 es
precision highp float;
in vec2 v_at;
flat in vec4 v_of;
uniform vec3 u_plant;
uniform vec3 u_dry;
uniform vec3 u_stone;
out vec4 o;
// How far inside a line's width w the point is, from a to b.
float line(vec2 p, vec2 a, vec2 b, float w) {
  vec2 d = b - a;
  return w - length(p - a - d * clamp(dot(p - a, d) / dot(d, d), 0.0, 1.0));
}
void main() {
  vec2 p = v_at;
  int kind = int(v_of.y + 0.5);
  float tip = max(0.0, 1.0 - p.x * p.x);
  float in_ = -1.0;
  vec3 c = u_plant;
  float shade = 1.0;
  if (kind == 0) {
    // A leaf: pointed, one half of it lighter than the other.
    in_ = 0.46 * pow(tip, 1.25) - abs(p.y);
    shade = p.y * v_of.x > 0.0 ? 1.18 : 0.82;
    c = fract(v_of.z * 37.0) < 0.35 ? u_dry : u_plant;
  } else if (kind == 1) {
    // A strip of frond: its rib, its leaflets swept back on either side, each a blade of its own.
    float y = p.y - 0.14 * p.x * p.x;
    float k = (p.x + 1.6 * abs(y)) * 6.0;
    in_ = max(0.022 * (1.2 - p.x) - abs(y), min(0.27 * sqrt(tip) * (0.75 + 0.25 * fract(floor(k) * 0.618)) - abs(y), 0.06 * (0.62 - abs(2.0 * fract(k) - 1.0)) - 0.12 * max(0.0, abs(y) - 0.14)));
    shade = y * v_of.x > 0.0 ? 1.12 : 0.85;
  } else if (kind == 2) {
    in_ = max(line(p, vec2(-0.95, 0.08), vec2(0.95, -0.06), 0.045), max(line(p, vec2(-0.1, 0.02), vec2(0.42, 0.5), 0.03), line(p, vec2(0.25, 0.0), vec2(0.62, -0.42), 0.026)));
    c = u_dry;
    shade = 0.7;
  } else if (kind == 3) {
    in_ = line(p, vec2(-0.95, 0.25 * v_of.x), vec2(0.95, -0.1), 0.035);
    c = u_dry;
  } else {
    in_ = 0.75 - max(abs(p.x) * 0.8 + abs(p.y) * 0.45, abs(p.y) * 1.05 - 0.2 * p.x);
    shade = p.y < -0.1 ? 1.15 : 0.8;
    c = u_stone;
  }
  float a = clamp(in_ / max(fwidth(in_), 0.0001) + 0.5, 0.0, 1.0) * v_of.w;
  if (a < 0.01) discard;
  o = vec4(min(vec3(1.0), c * shade * v_of.z) * a, a);
}`;
