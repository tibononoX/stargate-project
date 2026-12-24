//! uses: ground/ice_tones, ground/looks, ground/scale

// The ground's colour by its tone (rust-plan/20, part 16): an ice's by its own scale, earth's, sand's and rock's by the grounds' (ground/scale.wgsl), its world's
// `stone` in it; times it for the kinds that have no looks of their own yet. All about its mean: near is as far.
fn tonedAs_(c: vec3f, stone: vec3f, t: f32, look: i32, share: f32, p: vec2f, px: f32) -> vec3f {
  let k: i32 = kindOfLook_(look);
  if (k > 10) {
    return iceToned_(c, t, k, share, p, px);
  }
  if (k == 1 || k == 3 || k == 6) {
    return scaled_(stained_(c, stone, p, px, k), stone, t, k);
  }
  return c * t;
}
// Where two of them meet, `a` (so much of it, `by`) and `b`.
fn groundToned_(c: vec3f, stone: vec3f, t: f32, a: i32, b: i32, by: f32, p: vec2f, px: f32) -> vec3f {
  var o: vec3f = vec3f(0.0);
  if (by > 0.0) {
    o += by * tonedAs_(c, stone, t, a, by, p, px);
  }
  if (by < 1.0) {
    o += (1.0 - by) * tonedAs_(c, stone, t, b, 1.0 - by, p, px);
  }
  return o;
}
