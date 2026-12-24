//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Needles lying thick, every way over one another, on their own dark mould, heaped a little here and there; its second face, broad.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 891, 0.8, 0.8, 0.3);
  }
  let low: f32 = swells_(uv, 4, 901, 4);
  // (Some 5 mm wide, a point and a half of the picture: as thin as it can hold.)
  let a: Strand_ = strands_(uv, 42, 903, Strands_(1.0, 2.6, 0.062, 0.14, 0.0, 0.0));
  let b: Strand_ = strands_(uv, 38, 905, Strands_(1.0, 2.6, 0.058, 0.14, 0.0, 0.0));
  let c: Strand_ = strands_(uv, 46, 907, Strands_(1.0, 2.6, 0.068, 0.1, 0.0, 0.0));
  let hs: vec3f = vec3f(select(0.0, 0.32 + 0.6 * a.h, a.h > 0.0), select(0.0, 0.2 + 0.6 * b.h, b.h > 0.0), select(0.0, 0.05 + 0.6 * c.h, c.h > 0.0));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  var l: Strand_ = c;
  if (hs.y >= on) { l = b; }
  if (hs.x >= on) { l = a; }
  let is: f32 = step(1e-4, on);
  let fine: f32 = swells_(uv, 50, 909, 3);
  let deep: f32 = 1.0 - smoothstep(0.1, 0.55, on);
  return vec2f(0.32 + 0.09 * low + 0.08 * fine + is * (0.14 + 0.3 * (l.id - 0.5)) - 0.14 * deep, clamp(0.16 + 0.36 * low + 0.06 * fine + 0.42 * on, 0.0, 1.0));
}
