//! uses: bound, ground/drift

// Clear ice's cracks as they are painted once for a world (crack_faces.wgsl) and read by clear.wgsl: two layers of the ground's, past those that are laid.
// The first: a crack a row, how far its line strays from straight, from one end of it to the other, as a share of half its length; the second: a wall's veils.
const CRACKED_: i32 = 14;
// How far it strays at most, of half its length; twice that where it is told from where it begins (a fork's). And what the paint's 0 to 1 stands for.
const STRAYS_: f32 = 0.139;
const STRAYED_: f32 = 0.56;
// How wide the piece of wall painted is, m.
const WALL_: f32 = 2.88;

// A noise along a line, 0 to 1.
fn alongIt_(x: f32, k: u32) -> f32 {
  let i: f32 = floor(x);
  let t: f32 = x - i;
  let e: u32 = u32(i32(i)) * 374761393u + k * 2246822519u;
  return mix(onStep_(e), onStep_(e + 374761393u), t * t * (3.0 - 2.0 * t));
}
// A broken line: straight runs between corners set unevenly, some one apart; -0.5 to 0.5.
fn cornerIn_(i: i32, k: u32) -> vec2f {
  var e: u32 = u32(i) * 668265263u + k * 2246822519u;
  e = (e ^ (e >> 13u)) * 1274126177u;
  e ^= e >> 16u;
  return vec2f(f32(i) + 0.7 * (f32(e & 0xffffu) / 65536.0 - 0.5), f32(e >> 16u) / 65536.0 - 0.5);
}
fn brokenIn_(x: f32, k: u32) -> f32 {
  // (The nearest corner, then the one on the other side of `x`: two are worked out, never three.)
  let i: i32 = i32(round(x));
  let a: vec2f = cornerIn_(i, k);
  let b: vec2f = cornerIn_(i + select(1, -1, x < a.x), k);
  return mix(a.y, b.y, clamp((x - a.x) / (b.x - a.x), 0.0, 1.0));
}

// `u` m along a crack `long_` m long each way: how far it strays there, by all its kinks (its finest gone where a pixel is wide beside them); by its two largest alone;
// how far down its wall goes there, 0 to 1.
fn strayed_(u: f32, long_: f32, row: f32, px: f32) -> vec4f {
  let s: vec4f = look_u_ground(vec3f(0.5 + 0.4990234 * clamp(u / long_, -1.0, 1.0), (row + 0.5) / 512.0, f32(2 * CRACKED_)), 0.0);
  let all_: f32 = s.x + s.y / 255.0 - 0.5;
  let by: f32 = STRAYED_ * long_;
  return vec4f(by * mix(all_, s.z - 0.5, smoothstep(0.01, 0.03, px / long_)), by * (s.z - 0.5), s.w, 0.0);
}
// A crack's wall `u` m along it, `d` m down: how milky, 0 to 1; its scuffs, straight down.
fn walled_(u: f32, d: f32, k: u32, px: f32) -> vec2f {
  let from_: vec2f = vec2f(f32(k & 511u), f32((k >> 7u) & 511u)) / 512.0;
  let s: vec4f = look_u_ground(vec3f(from_ + vec2f(u, 0.42 * d) / WALL_, f32(2 * CRACKED_ + 1)), log2(max(px * 512.0 / WALL_, 1.0)));
  return vec2f(s.x, 1.3 * s.y);
}
