//! uses: bound, made/blocks, textures/painting, textures/stone
// Its colours by the scale.

// Fine scree: shards a few fingers wide, close together, a larger stone here and there, dust washed between them in patches; its second face, broad.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 951, 1.0, 0.7, 0.4);
  }
  let s: Stone_ = itsStone_();
  let at: vec2f = bent_(uv, 0.003, 30, 961);
  let o: Things_ = broken_(Things_(0.0, 0.0, 0.0, 1.7, 0.0, 0, 0.0, 0.0, 0.18, 0.0, 0.0, 0.14, vec3f(1.0, 0.0, 1.0), 4, 0.0), s);
  let h: Heap_ = heaped_(at, vec3i(9, 24, 46), 963, vec3f(0.16, 0.9, 1.0), vec3f(0.5, 0.6, 0.8), vec3f(1.1, 1.25, 1.4), o);
  let rough: f32 = swells_(uv + 0.31 * vec2f(h.id, fract(7.3 * h.id)), 40, 967, 3);
  let low: f32 = swells_(uv, 3, 969, 3);
  // (Dust up to a level of its own.)
  let dust: f32 = 0.2 * smoothstep(-0.1, 0.35, swells_(uv, 5, 971, 3));
  let on: f32 = max(h.high, dust);
  let buried: f32 = smoothstep(-0.02, 0.03, dust - h.high);
  return vec2f(mix(0.46 + 0.28 * (h.id - 0.5) + 0.07 * h.round_ + 0.12 * rough - 0.24 * h.deep, 0.42 + 0.12 * rough, buried) + 0.06 * low, clamp(0.08 + 0.9 * on + 0.04 * rough + 0.09 * low, 0.0, 1.0));
}
