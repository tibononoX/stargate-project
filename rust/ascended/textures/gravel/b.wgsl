//! uses: bound, made/blocks, textures/painting, textures/stone
// Its colours by the scale.

// Broken gravel in its own grit: sharp small stones in the shape their rock breaks in, thick here and thin there, the ground between them fine and packed; its
// second face, broad.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 1011, 0.9, 0.8, 0.7);
  }
  let s: Stone_ = lain_(itsStone_());
  let at: vec2f = bent_(uv, 0.003, 26, 1021);
  let crowd: vec3f = vec3f(0.3, -0.3, 0.3);
  let a: Laid_ = things_(at, 15, 1023, broken_(Things_(0.5, 0.35, 0.95, 2.2, 0.0, 0, 0.0, 0.0, 0.26, 0.0, 0.0, 0.1, crowd, 4, 0.0), s));
  let b: Laid_ = things_(at, 31, 1025, broken_(Things_(0.8, 0.4, 1.1, 1.9, 0.0, 0, 0.0, 0.0, 0.24, 0.0, 0.0, 0.12, crowd, 4, 0.0), s));
  let c: Laid_ = things_(at, 62, 1027, broken_(Things_(0.9, 0.5, 1.2, 1.6, 0.0, 0, 0.0, 0.0, 0.22, 0.0, 0.0, 0.16, vec3f(0.45, -0.35, 0.25), 4, 0.0), s));
  let hs: vec3f = vec3f(rests_(a, 15, 0.55), rests_(b, 31, 0.42), rests_(c, 62, 0.28));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  let is: f32 = smoothstep(0.0, 0.04, on);
  var l: Laid_ = c;
  if (hs.y >= on) { l = b; }
  if (hs.x >= on) { l = a; }
  let foot: f32 = max(a.foot, max(0.8 * b.foot, 0.5 * c.foot)) * (1.0 - is);
  let low: f32 = swells_(uv, 3, 1031, 3);
  let grain: f32 = swells_(uv, 60, 1033, 3) + 0.4 * grain_(uv, 1035);
  return vec2f(0.38 + 0.08 * low + 0.12 * grain * (1.0 - 0.5 * is) - 0.14 * foot + is * (0.13 + 0.09 * rounded_(l) + 0.26 * (l.id - 0.5)), clamp(0.2 + 0.2 * low + 0.05 * grain + on, 0.0, 1.0));
}
