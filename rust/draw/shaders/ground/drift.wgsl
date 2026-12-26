//! uses: made/groundPaint, stains

// Soft noises of a place, worked out where they are read (rust-plan/20): what varies a ground at its colours' last step, near the eye.
// A soft noise of a place, 0 to 1, its cells 1 m.
// (Its cell's number a product a corner, not gMixed's nine: a whole product of integers is slow on a card, and clear ice asks this some hundred times a pixel.)
fn onStep_(h: u32) -> f32 {
  let e: u32 = (h ^ (h >> 13u)) * 1274126177u;
  return f32((e ^ (e >> 16u)) & 0xffffu) / 65535.0;
}
fn onDrift_(p: vec2f, k: u32) -> f32 {
  let i: vec2f = floor(p);
  let t: vec2f = p - i;
  let u: vec2f = t * t * (3.0 - 2.0 * t);
  let c: vec2u = vec2u(vec2i(i) + 1048576) * vec2u(374761393u, 668265263u);
  let e: u32 = c.x + c.y + k * 2246822519u;
  return mix(mix(onStep_(e), onStep_(e + 374761393u), u.x), mix(onStep_(e + 668265263u), onStep_(e + 1043026656u), u.x), u.y);
}
fn onSpun_(a: f32) -> mat2x2f { return mat2x2f(cos(a), sin(a), -sin(a), cos(a)); }
// The same for a ground's patches of colour, quiet as the eye goes off (stains.wgsl), small ones twice as late.
fn stainAt_(p: vec2f, wide: f32, turn: f32, k: u32, px: f32) -> f32 {
  let much: f32 = stainLeft_(select(wide, 2.0 * wide, wide < 0.5), px);
  if (much <= 0.0) {
    return 0.0;
  }
  return (onDrift_(onSpun_(turn) * p / wide, k) - 0.5) * much;
}
// A soft noise of a place about 0, its cells `wide` m, turned so that none lies along another's; gone where a pixel is no longer small beside them.
fn patches_(p: vec2f, wide: f32, turn: f32, k: u32, px: f32) -> f32 {
  return (onDrift_(onSpun_(turn) * p / wide, k) - 0.5) * (1.0 - smoothstep(wide / 6.0, wide / 2.0, px));
}
