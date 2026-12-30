//! uses: smoothing_told

// What the walls' paint is laid in (walls.wgsl), and how far ahead each point of it is.
// It, as it was laid a frame ago.
@group(3) @binding(59) var u_wallsWere: texture_2d_array<f32>;

struct Laid { @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f, @location(3) d: vec4f }

// How far ahead a point is, m, in two of a picture's numbers: some 0.02 of a hundredth of it.
fn aheadTold_(m: f32) -> vec2f {
  let u: f32 = floor(clamp(log2(1.0 + m) / 20.0, 0.0, 1.0) * 65535.0 + 0.5);
  let high: f32 = floor(u / 256.0);
  return vec2f(high, u - 256.0 * high) / 255.0;
}
fn aheadOf_(told: vec2f) -> f32 {
  let two: vec2f = floor(told * 255.0 + 0.5);
  return exp2((two.x * 256.0 + two.y) / 65535.0 * 20.0) - 1.0;
}

// Where in the window what is seen at a pixel, so far ahead, m, was a frame ago, and how far ahead it was then; nought: nowhere in it, or no frame is known.
// (`walls`: under nought where none was laid a frame ago; `mode` 2: it is known where the eye was.)
fn wallWas_(at: vec2f, ahead: f32, size: vec2f) -> vec3f {
  if (smoothing.walls < 0.0 || smoothing.mode < 1.5 || smoothing.mode > 2.5) { return vec3f(0.0); }
  let from_eye: vec3f = vec3f((2.0 * at / size - 1.0) * smoothing.wide * ahead, -ahead);
  let then: vec3f = smoothing.turn * from_eye + smoothing.went;
  if (then.z >= 0.0) { return vec3f(0.0); }
  let on: vec2f = (0.5 * then.xy / (smoothing.was * -then.z) + 0.5) * size;
  if (any(on < vec2f(1.5)) || any(on > size - 1.5)) { return vec3f(0.0); }
  return vec3f(on, -then.z);
}
