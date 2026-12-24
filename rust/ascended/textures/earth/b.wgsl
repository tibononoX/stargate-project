//! uses: bound, made/blocks, textures/painting

// Packed and smooth, trodden or washed, a grit in it, stones set in it to their backs; its second face, broad: the same, worn paler in patches.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 5, 21 + 40 * v, 4);
  let grain: f32 = swells_(uv, 48, 23 + 40 * v, 4);
  let n: vec3i = select(vec3i(12, 40, 100), vec3i(30, 70, 140), v == 1);
  let crowd: vec3f = vec3f(0.15, -0.15, 0.4);
  let s: Laid_ = things_(uv, n.x, 4 + 40 * v, Things_(0.6, 0.14, 0.7, 2.6, 1.6, 7, 0.5, 0.7, 0.35, 0.3, 3.2, 0.05, crowd, 4));
  let g: Laid_ = things_(uv, n.y, 5 + 40 * v, Things_(0.45, 0.25, 0.9, 2.2, 1.4, 6, 0.4, 0.8, 0.25, 0.3, 2.4, 0.08, crowd, 4));
  let f: Laid_ = things_(uv, n.z, 6 + 40 * v, Things_(0.5, 0.4, 1.0, 1.4, 1.3, 5, 0.4, 0.9, 0.2, 0.3, 2.0, 0.1, vec3f(0.3, -0.3, 0.3), 5));
  let hs: vec3f = vec3f(stands_(s.h, n.x, 0.42), stands_(g.h, n.y, 0.38), stands_(f.h, n.z, 0.22));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  let id: f32 = select(select(f.id, g.id, hs.y >= on), s.id, hs.x >= on);
  let is: f32 = smoothstep(0.0, 0.05, on);
  let foot: f32 = max(s.foot, 0.6 * g.foot) * (1.0 - is);
  return vec2f(0.45 + 0.12 * low + 0.12 * grain + 0.05 * smoothstep(0.0, 0.25, low) - 0.12 * foot + is * (0.06 + 0.2 * (id - 0.5) + 0.14 * step(0.86, id)),
    clamp(0.34 + 0.16 * low + 0.1 * grain + on, 0.0, 1.0));
}
