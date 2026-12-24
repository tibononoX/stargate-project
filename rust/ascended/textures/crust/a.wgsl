//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// A dry crust broken in plates a hand or two wide, their edges lifted and curled, fine cracks across them, dust in the gaps; its second face, broad.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 1041, 0.6, 0.8, 0.2);
  }
  let low: f32 = swells_(uv, 3, 1051, 3);
  let at: vec2f = bent_(bent_(uv, 0.014, 7, 1053), 0.004, 30, 1055);
  let p: Plate_ = plates_(at, 9, 1057);
  // (Some lie flat and whole, others curl; the gap wider round those.)
  let curl: f32 = fract(p.id * 9.3) * smoothstep(-0.3, 0.2, swell_(uv, 4, 1059));
  let wide: f32 = 0.012 + 0.04 * curl;
  let up: f32 = smoothstep(wide, wide + 0.03, p.edge);
  let lift: f32 = curl * (1.0 - smoothstep(wide, 0.3, p.edge));
  // (A finer net of them, broken: only here and there.)
  let net: Plate_ = plates_(at, 24, 1061);
  let j: f32 = (1.0 - smoothstep(0.0, 0.055, net.edge)) * smoothstep(0.0, 0.16, swell_(uv, 6, 1063));
  let fine: f32 = swells_(uv, 46, 1065, 4);
  let pit: f32 = pits_(uv, 70, 1067, 0.18);
  return vec2f(0.5 + 0.08 * low + 0.1 * (p.id - 0.5) + 0.13 * fine + 0.12 * lift - 0.26 * (1.0 - up) - up * (0.13 * j + 0.08 * pit),
    clamp(0.16 + 0.12 * low + up * (0.3 + 0.32 * lift + 0.06 * leaning_(p) + 0.05 * fine - 0.07 * j - 0.05 * pit), 0.0, 1.0));
}
