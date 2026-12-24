//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Drying mud: thick plates two hands wide, smooth, their edges rounded over, deep dark cracks between that narrow as they go, thin ones begun across them; its
// second face, broad.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 1141, 0.4, 1.0, 0.0);
  }
  let low: f32 = swells_(uv, 3, 1151, 3);
  let at: vec2f = bent_(bent_(uv, 0.016, 6, 1153), 0.005, 22, 1155);
  let p: Plate_ = plates_(at, 6, 1157);
  let dry: f32 = smoothstep(-0.32, 0.2, swell_(uv, 3, 1159) + 0.3 * swell_(uv, 9, 1161));
  let wide: f32 = 0.008 + 0.05 * dry * (0.6 + 0.8 * fract(p.id * 6.1));
  let open_: f32 = 1.0 - smoothstep(0.55 * wide, wide + 0.012, p.edge);
  let over: f32 = smoothstep(wide, wide + 0.14, p.edge);
  let j: vec3f = joints_(at, 17, 1163, 0.4 * dry, 0.035);
  let fine: f32 = swells_(uv, 40, 1167, 4);
  let pit: f32 = pits_(uv, 48, 1169, 0.24);
  return vec2f(0.5 + 0.08 * low + 0.08 * (p.id - 0.5) + 0.08 * fine + 0.07 * dry - 0.3 * open_ - 0.05 * (1.0 - over) - 0.14 * j.x - 0.07 * pit,
    clamp(0.12 + 0.1 * low + (1.0 - open_) * (0.36 + 0.2 * over + 0.05 * leaning_(p) + 0.05 * fine - 0.09 * j.x - 0.05 * pit), 0.0, 1.0));
}
