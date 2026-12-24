//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Peat: black and spongy, matted fibres in soft lumps, wet and smooth between them; its second face, broad.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 1221, 0.7, 1.1, 0.2);
  }
  let low: f32 = swells_(bent_(uv, 0.02, 6, 1231), 4, 1233, 4);
  let lump: f32 = swells_(uv, 13, 1235, 3);
  let a: Strand_ = strands_(uv, 28, 1237, Strands_(0.9, 2.6, 0.07, 0.5, 0.45, 0.3));
  let b: Strand_ = strands_(uv, 36, 1239, Strands_(1.0, 2.4, 0.09, 0.5, 0.45, 0.3));
  let on: f32 = max(select(0.0, 0.2 + 0.6 * a.h, a.h > 0.0), 0.5 * b.h);
  let id: f32 = select(b.id, a.id, a.h > 0.0);
  let wet: f32 = smoothstep(0.02, 0.25, -low - 0.4 * lump);
  let fine: f32 = swells_(uv, 60, 1241, 3);
  return vec2f(0.4 + 0.14 * low + 0.1 * lump + 0.1 * fine + (1.0 - wet) * (0.18 * (id - 0.45) + 0.16 * (on - 0.3)) - 0.1 * wet, clamp(0.34 + 0.4 * low + 0.24 * lump + 0.06 * fine + 0.24 * on * (1.0 - 0.8 * wet), 0.0, 1.0));
}
