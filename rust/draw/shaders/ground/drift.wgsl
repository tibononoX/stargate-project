//! uses: made/groundPaint

// Soft noises of a place, worked out where they are read (rust-plan/20): what varies a ground at its colours' last step, near the eye.
// A soft noise of a place, 0 to 1, its cells 1 m.
fn onDrift_(p: vec2f, k: u32) -> f32 {
  let i: vec2f = floor(p);
  let t: vec2f = p - i;
  let u: vec2f = t * t * (3.0 - 2.0 * t);
  let c: vec2u = vec2u(vec2i(i) + 1048576);
  let q: vec4f = vec4f(
    f32(gMixed(vec3u(c, k)) & 0xffffu), f32(gMixed(vec3u(c + vec2u(1u, 0u), k)) & 0xffffu),
    f32(gMixed(vec3u(c + vec2u(0u, 1u), k)) & 0xffffu), f32(gMixed(vec3u(c + vec2u(1u, 1u), k)) & 0xffffu)) / 65535.0;
  return mix(mix(q.x, q.y, u.x), mix(q.z, q.w, u.x), u.y);
}
fn onSpun_(a: f32) -> mat2x2f { return mat2x2f(cos(a), sin(a), -sin(a), cos(a)); }
// A soft noise of a place about 0, its cells `wide` m, turned so that none lies along another's; gone where a pixel is no longer small beside them.
fn patches_(p: vec2f, wide: f32, turn: f32, k: u32, px: f32) -> f32 {
  return (onDrift_(onSpun_(turn) * p / wide, k) - 0.5) * (1.0 - smoothstep(wide / 6.0, wide / 2.0, px));
}
