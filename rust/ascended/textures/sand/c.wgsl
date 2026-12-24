//! uses: bound, made/blocks, textures/painting

// Coarse: what the wind could not lift lies on top, grains and small pebbles, thick here and thin there; its second face, broad: that same cover in drifts.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 3 + v, 91 + 40 * v, 4);
  let grain: f32 = grain_(uv, 99);
  let crowd: vec3f = vec3f(0.08, -0.3, 0.35);
  let n: vec3i = select(vec3i(24, 58, 120), vec3i(60, 100, 160), v == 1);
  let a: Laid_ = things_(uv, n.x, 95 + 40 * v, Things_(0.3, 0.2, 0.8, 2.8, 1.5, 7, 0.6, 0.9, 0.2, 0.25, 2.6, 0.1, crowd, 5));
  let b: Laid_ = things_(uv, n.y, 98 + 40 * v, Things_(0.7, 0.35, 1.05, 1.8, 1.5, 6, 0.6, 0.9, 0.2, 0.3, 2.3, 0.12, crowd, 5));
  let c: Laid_ = things_(uv, n.z, 101 + 40 * v, Things_(0.75, 0.5, 1.2, 1.2, 1.3, 5, 0.6, 0.9, 0.2, 0.3, 2.0, 0.14, crowd, 5));
  let hs: vec3f = vec3f(stands_(a.h, n.x, 0.55), stands_(b.h, n.y, 0.42), stands_(c.h, n.z, 0.28));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  let id: f32 = select(select(c.id, b.id, hs.y >= on), a.id, hs.x >= on);
  let is: f32 = smoothstep(0.0, 0.05, on);
  let foot: f32 = max(a.foot, 0.6 * b.foot) * (1.0 - is);
  return vec2f(0.47 + 0.08 * low + 0.06 * grain - 0.08 * foot + is * (0.05 + 0.18 * (id - 0.5) - 0.12 * step(id, 0.1)),
    clamp(0.28 + 0.24 * low + 0.05 * grain * (1.0 - is) + on, 0.0, 1.0));
}
