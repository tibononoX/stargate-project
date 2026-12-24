//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Crumbly: clods of every size, broken and leaning, heaped here and worn down to fine crumbs there; its second face, broad: the same in patches, between them
// a dry crust with fine cracks. Both on soft swells, dented where no clod lies.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let at: vec2f = bent_(bent_(uv, 0.007, 14, 71), 0.0022, 52, 77);
  let low: f32 = swells_(uv, 3 + v, 11 + 40 * v, 3);
  let n: vec3i = select(vec3i(9, 22, 50), vec3i(26, 52, 96), v == 1);
  let crowd: vec3f = select(vec3f(0.1, -0.2, 0.3), vec3f(0.04, -0.05, 0.25), v == 1);
  let big: Laid_ = things_(at, n.x, 1 + 40 * v, Things_(0.6, 0.3, 1.05, 2.4, 1.4, 7, 0.45, 0.8, 0.22, 0.45, 2.2, 0.16, crowd, 4, 0.75));
  let mid: Laid_ = things_(at, n.y, 2 + 40 * v, Things_(0.8, 0.3, 1.2, 1.9, 1.4, 6, 0.45, 0.9, 0.2, 0.5, 2.0, 0.18, crowd + vec3f(0.12, -0.1, 0.0), 4, 0.7));
  let small: Laid_ = things_(at, n.z, 3 + 40 * v, Things_(0.85, 0.4, 1.25, 1.5, 1.3, 5, 0.5, 1.0, 0.15, 0.4, 2.0, 0.2, vec3f(0.35, -0.4, 0.2), 4, 0.4));
  let hs: vec3f = vec3f(rests_(big, n.x, 0.6), rests_(mid, n.y, 0.44), rests_(small, n.z, 0.26));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  let is: f32 = smoothstep(0.0, 0.05, on);
  var l: Laid_ = small;
  if (hs.y >= on) { l = mid; }
  if (hs.x >= on) { l = big; }
  // (Its own crumbs on each: another place of the same noise.)
  let crumb: f32 = swells_(uv + is * 0.37 * vec2f(l.id, fract(l.id * 7.3)), 40, 13 + 40 * v, 4);
  let foot: f32 = max(big.foot, max(0.75 * mid.foot, 0.45 * small.foot)) * (1.0 - is);
  let p: vec3f = joints_(bent_(uv, 0.0016, 40, 73), 26, 5, 0.75, 0.05);
  let pit: f32 = pits_(uv, 58, 15 + 40 * v, 0.2) * (1.0 - is);
  let dry: f32 = f32(v) * smoothstep(0.0, 0.3, swell_(uv, 5, 74)) * (1.0 - is);
  return vec2f(0.42 + 0.11 * low + 0.13 * crumb - 0.1 * pit - 0.2 * foot - 0.16 * dry * p.x + is * (0.05 + 0.11 * rounded_(l) + 0.12 * (l.id - 0.5)),
    clamp(0.2 + 0.24 * low + 0.12 * crumb + on - 0.1 * pit - 0.16 * dry * p.x, 0.0, 1.0));
}
