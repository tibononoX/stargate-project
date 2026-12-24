//! uses: bound, made/blocks, textures/painting, textures/stone
// Its colours by the scale.

// Broken stones of every size fallen on one another, in the shape their rock breaks in, dark where one sees down between them; its second face, broad.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 921, 1.0, 0.6, 0.6);
  }
  let s: Stone_ = itsStone_();
  let at: vec2f = bent_(uv, 0.004, 26, 931);
  let o: Things_ = broken_(Things_(0.0, 0.0, 0.0, 1.5, 0.0, 0, 0.0, 0.0, 0.16, 0.0, 0.0, 0.14, vec3f(1.0, 0.0, 1.0), 4, 0.0), s);
  let h: Heap_ = heaped_(at, vec3i(6, 13, 30), 933, vec3f(0.55, 0.85, 1.0), vec3f(0.6, 0.65, 0.8), vec3f(1.15, 1.2, 1.45), o);
  let rough: f32 = swells_(uv + 0.31 * vec2f(h.id, fract(7.3 * h.id)), 30, 937, 4);
  let low: f32 = swells_(uv, 3, 939, 2);
  let own: vec2f = grained_(uv, s) * (1.0 - h.deep);
  return vec2f(0.46 + 0.3 * (h.id - 0.5) + 0.08 * h.round_ + 0.13 * rough + 0.06 * low + own.x - 0.27 * h.deep, clamp(0.05 + 0.92 * h.high + 0.05 * rough + 0.06 * low + own.y, 0.0, 1.0));
}
