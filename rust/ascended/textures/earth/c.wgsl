//! uses: bound, made/blocks, textures/painting, textures/stone
// Its colours by the scale.

// Stony: stones broken as their world's stone breaks, their corners a little worn, and pebbles of many sizes, some lying on others, the soil between them; its second face, broad: stones in patches, bare soil between.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 3 + v, 31 + 40 * v, 3);
  let crowd: vec3f = select(vec3f(0.12, -0.25, 0.35), vec3f(0.04, -0.1, 0.3), v == 1);
  let n: vec3i = select(vec3i(8, 20, 48), vec3i(24, 50, 100), v == 1);
  let at: vec2f = bent_(uv, 0.004, 22, 37);
  let s: Stone_ = lying_(stoneOf_());
  let a: Laid_ = things_(at, n.x, 41 + 40 * v, broken_(Things_(0.36, 0.25, 0.95, 2.4, 0.0, 0, 0.0, 0.0, 0.3, 0.0, 0.0, 0.08, crowd, 4, 0.0), s));
  let b: Laid_ = things_(at, n.y, 44 + 40 * v, broken_(Things_(0.6, 0.3, 1.1, 2.2, 0.0, 0, 0.0, 0.0, 0.28, 0.0, 0.0, 0.1, crowd, 4, 0.0), s));
  let c: Laid_ = things_(at, n.z, 47 + 40 * v, broken_(Things_(0.75, 0.35, 1.2, 1.8, 0.0, 0, 0.0, 0.0, 0.24, 0.0, 0.0, 0.14, vec3f(0.22, -0.35, 0.3), 4, 0.0), s));
  let hs: vec3f = vec3f(rests_(a, n.x, 0.62), rests_(b, n.y, 0.46), rests_(c, n.z, 0.28));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  let is: f32 = smoothstep(0.0, 0.04, on);
  var l: Laid_ = c;
  if (hs.y >= on) { l = b; }
  if (hs.x >= on) { l = a; }
  let grain: f32 = swells_(uv + is * 0.37 * vec2f(l.id, fract(l.id * 7.3)), select(44, 24, is > 0.5), 33 + 40 * v, 4);
  let foot: f32 = max(a.foot, max(0.8 * b.foot, 0.4 * c.foot)) * (1.0 - is);
  return vec2f(0.36 + 0.1 * low + 0.1 * grain - 0.17 * foot + is * (0.17 + 0.1 * rounded_(l) + 0.2 * (l.id - 0.5) + 0.08 * step(0.9, l.id) + 0.05 * grain),
    clamp(0.18 + 0.22 * low + (0.13 - 0.07 * is) * grain + on, 0.0, 1.0));
}
