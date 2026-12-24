//! uses: bound, made/blocks, textures/painting, textures/sward
// Its colours by the scale.

// Thin turf: short blades every way, as much soil and dead needles seen as grass.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return swardBroad_(uv, 831);
  }
  let low: f32 = swells_(uv, 4, 841, 3);
  var n: array<i32, 6> = array<i32, 6>(22, 26, 20, 28, 24, 21);
  var wide: array<f32, 6> = array<f32, 6>(0.0042, 0.0032, 0.0048, 0.0028, 0.0036, 0.004);
  var on: vec2f = thatch_(uv, 1500, low);
  for (var k: i32 = 0; k < 6; k++) {
    let share: f32 = select(select(1.0, 0.9, k == 2 || k == 4), 0.7, k == 5);
    let b: Blade_ = blades_(uv, n[k], 1610 + 10 * k, Lying_(share, 1.85, wide[k] * f32(n[k]), 0.5, 0.4, 0.25, 2.1, 0.0042));
    on = laidDown_(on, b, bladed_(b, 0.3 + f32(k) / 8.0, 0.455), 0.24 + 0.12 * low + 0.05 * f32(k) + 0.1 * b.h, 0.7, 0.455);
  }
  return on;
}
