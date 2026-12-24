//! uses: bound, made/blocks, textures/painting

// Crumbly: clods and crumbs of every size, broken and leaning, the small in the gaps of the large; its second face, broad: the same in patches, between them
// a dry crust with fine cracks.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let at: vec2f = bent_(uv, 0.004, 20, 71);
  let low: f32 = swells_(uv, 4 + v, 11 + 40 * v, 3);
  let crumb: f32 = swells_(uv, 44, 13 + 40 * v, 4);
  let n: vec3i = select(vec3i(15, 34, 72), vec3i(40, 76, 130), v == 1);
  let crowd: vec3f = select(vec3f(0.3, -0.4, 0.3), vec3f(0.05, -0.1, 0.25), v == 1);
  let big: Laid_ = things_(at, n.x, 1 + 40 * v, Things_(0.6, 0.3, 1.2, 2.2, 1.5, 6, 0.25, 1.1, 0.25, 0.6, 2.6, 0.1, crowd, 4));
  let mid: Laid_ = things_(at, n.y, 2 + 40 * v, Things_(0.85, 0.35, 1.3, 1.8, 1.5, 5, 0.25, 1.1, 0.2, 0.7, 2.2, 0.12, crowd, 4));
  let small: Laid_ = things_(uv, n.z, 3 + 40 * v, Things_(0.85, 0.4, 1.3, 1.5, 1.3, 5, 0.3, 1.1, 0.15, 0.5, 2.0, 0.14, vec3f(0.4, -0.4, 0.3), 4));
  let hs: vec3f = vec3f(stands_(big.h, n.x, 0.62), stands_(mid.h, n.y, 0.5), stands_(small.h, n.z, 0.36));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  let id: f32 = select(select(small.id, mid.id, hs.y >= on), big.id, hs.x >= on);
  let foot: f32 = max(big.foot, max(0.7 * mid.foot, 0.4 * small.foot)) * (1.0 - smoothstep(0.0, 0.05, on));
  // (The crust between them: plates a hand wide, their cracks a few mm.)
  let p: Plate_ = plates_(bent_(uv, 0.006, 20, 73), 34, 5);
  let dry: f32 = f32(v) * smoothstep(0.0, 0.3, swell_(uv, 5, 74)) * (1.0 - smoothstep(0.0, 0.05, on));
  let crack: f32 = dry * (1.0 - smoothstep(0.02, 0.13, p.edge));
  return vec2f(0.44 + 0.1 * low + 0.12 * crumb + 0.1 * smoothstep(0.02, 0.2, on) + 0.1 * (id - 0.5) * step(0.03, on) - 0.16 * foot - 0.14 * crack,
    clamp(0.2 + 0.1 * low + 0.13 * crumb + on - 0.16 * crack, 0.0, 1.0));
}
