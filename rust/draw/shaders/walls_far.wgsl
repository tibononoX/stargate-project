//! uses: 

// What the walls' paint is laid in (walls.wgsl), and how far ahead each point of it is.
struct Laid { @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f }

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
