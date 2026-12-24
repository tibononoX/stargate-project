//! uses: bound, made/blocks, textures/painting, textures/sward
// Its colours by the scale.

// Thin turf: small tufts of three to five blades, bent every way, as much soil and dead needles seen as grass.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return swardBroad_(uv, 831);
  }
  let low: f32 = swells_(uv, 4, 841, 3);
  var n: array<i32, 6> = array<i32, 6>(15, 17, 14, 16, 18, 15);
  var many: array<f32, 6> = array<f32, 6>(1.0, 2.0, 0.0, 1.0, 1.0, 0.0);
  var gap: array<f32, 6> = array<f32, 6>(0.013, 0.0105, 0.01, 0.0155, 0.012, 0.01);
  var wide: array<f32, 6> = array<f32, 6>(0.0037, 0.003, 0.0035, 0.0036, 0.0031, 0.0032);
  var on: vec2f = thatch_(uv, 1500, low, 0.43);
  for (var k: i32 = 0; k < 6; k++) {
    let alone: bool = many[k] < 0.5;
    let b: Blade_ = blades_(uv, n[k], 1610 + 10 * k, Lying_(select(0.62, 0.55, alone), many[k], gap[k], select(1.8, 1.9, alone), wide[k], 0.55, 0.4, 1699, 0.003));
    on = laidDown_(on, b, bladed_(b, 0.25 + f32(k) / 8.0, 0.43), 0.26 + 0.13 * low + 0.014 * f32(k), select(0.5, 0.3, alone), 0.43);
  }
  return on;
}
