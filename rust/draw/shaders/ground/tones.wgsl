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
// Where its patches of colour are read at a place `at`, by how much of it each of its three planes has (groundPlanes): on the one that has the most, and as from so far
// off (z, m) that there are none where two share it, or they would be cut there. (All on its ground's plane, they ran down a cliff in streaks.)
fn stainsAt_(at: vec3f, planes: vec3f) -> vec3f {
  let most: f32 = max(planes.x, max(planes.y, planes.z));
  let p: vec2f = select(select(at.xy, at.zy, planes.y >= most), at.xz, planes.x >= most);
  return vec3f(p, 4.0 * (1.0 - smoothstep(0.52, 0.8, most)));
}
// Where two of them meet, `a` (so much of it, `share`) and `b`.
fn groundToned_(c: vec3f, stone: vec3f, t: f32, a: i32, b: i32, share: f32, at: vec3f, planes: vec3f, px_: f32) -> vec3f {
  let ka: i32 = kindOfLook_(a);
  let ice: bool = ka > 10 || kindOfLook_(b) > 10;
  let on: vec3f = stainsAt_(at, planes);
  let p: vec2f = select(on.xy, at.xz, ice);
  let px: f32 = select(max(px_, on.z), px_, ice);
  // (Two looks of one kind are of one colour.)
  let by: f32 = select(share, 1.0, ka == kindOfLook_(b) && !ice);
  var o: vec3f = vec3f(0.0);
  if (by > 0.0) {
    o += by * tonedAs_(c, stone, t, a, by, p, px);
  }
  if (by < 1.0) {
    o += (1.0 - by) * tonedAs_(c, stone, t, b, 1.0 - by, p, px);
  }
  return o;
}
