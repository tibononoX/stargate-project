//! uses: bound, made/blocks, textures/painting, textures/stone
// Its colours by the scale.

// Water's pebbles: smooth and rounded, of many sizes, bedded close, each its own shade, sand between the smallest; its second face, broad.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 981, 0.9, 0.7, 0.3);
  }
  let o: Things_ = Things_(0.0, 0.0, 0.0, 1.8, 1.7, 9, 0.95, 0.62, 0.12, 0.15, 2.3, 0.12, vec3f(1.0, 0.0, 1.0), 4, 0.0);
  let h: Heap_ = heaped_(bent_(uv, 0.003, 24, 991), vec3i(13, 27, 52), 993, vec3f(0.5, 0.85, 1.0), vec3f(0.55, 0.6, 0.75), vec3f(1.15, 1.2, 1.3), o);
  let fine: f32 = swells_(uv, 80, 997, 2);
  let low: f32 = swells_(uv, 3, 999, 3);
  // (One in six or so banded or of another rock: paler, or dark.)
  let odd: f32 = 0.16 * step(0.88, h.id) - 0.14 * step(h.id, 0.1);
  return vec2f(0.46 + 0.26 * (fract(h.id * 5.7) - 0.5) + odd + 0.12 * h.round_ + 0.06 * fine + 0.05 * low - 0.24 * h.deep, clamp(0.06 + 0.9 * h.high + 0.03 * fine + 0.09 * low, 0.0, 1.0));
}
