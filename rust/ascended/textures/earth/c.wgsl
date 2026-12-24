//! uses: bound, made/blocks, textures/painting

// Stony: flat stones and pebbles of many sizes, some lying on others, the soil between; its second face, broad: stones in patches, bare soil between.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 4, 31 + 40 * v, 3);
  let grain: f32 = swells_(uv, 44, 33 + 40 * v, 4);
  let crowd: vec3f = select(vec3f(0.25, -0.4, 0.4), vec3f(0.06, -0.15, 0.3), v == 1);
  let n: vec3i = select(vec3i(10, 26, 62), vec3i(30, 62, 120), v == 1);
  let a: Laid_ = things_(uv, n.x, 41 + 40 * v, Things_(0.42, 0.25, 1.1, 2.6, 1.6, 7, 0.45, 0.9, 0.2, 0.25, 4.0, 0.06, crowd, 4));
  let b: Laid_ = things_(uv, n.y, 44 + 40 * v, Things_(0.8, 0.3, 1.2, 2.0, 1.6, 7, 0.5, 0.9, 0.2, 0.35, 2.8, 0.08, crowd, 4));
  let c: Laid_ = things_(uv, n.z, 47 + 40 * v, Things_(0.9, 0.35, 1.25, 1.6, 1.4, 6, 0.5, 0.9, 0.2, 0.35, 2.3, 0.1, vec3f(0.4, -0.4, 0.3), 4));
  let hs: vec3f = vec3f(stands_(a.h, n.x, 0.66), stands_(b.h, n.y, 0.52), stands_(c.h, n.z, 0.34));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  let id: f32 = select(select(c.id, b.id, hs.y >= on), a.id, hs.x >= on);
  let is: f32 = smoothstep(0.0, 0.05, on);
  let foot: f32 = max(a.foot, max(0.8 * b.foot, 0.4 * c.foot)) * (1.0 - is);
  return vec2f(0.4 + 0.1 * low + 0.12 * grain - 0.16 * foot + is * (0.1 + 0.2 * (id - 0.5) + 0.1 * step(0.88, id)),
    clamp(0.18 + 0.1 * low + (0.12 - 0.07 * is) * grain + on, 0.0, 1.0));
}
