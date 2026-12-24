//! uses: bound, made/blocks, textures/painting, textures/sward
// Its colours by the scale.

// Grass lying down: long flat blades drawn out to a point, three out of one root, ten deep over one another, those of a hand's width more or less one way and
// every other layer another; soil and dead needles where they leave a gap, straw among them.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return swardBroad_(uv, 801);
  }
  let low: f32 = swells_(uv, 4, 811, 3);
  let at: vec2f = bent_(uv, 0.006, 8, 813);
  var n: array<i32, 10> = array<i32, 10>(11, 13, 12, 14, 11, 12, 13, 12, 14, 11);
  var gap: array<f32, 10> = array<f32, 10>(0.016, 0.0135, 0.015, 0.012, 0.0165, 0.01, 0.0135, 0.015, 0.0125, 0.01);
  var wide: array<f32, 10> = array<f32, 10>(0.0043, 0.0035, 0.004, 0.0032, 0.0043, 0.0036, 0.0036, 0.0039, 0.0033, 0.0035);
  var on: vec2f = thatch_(uv, 1200, low, 0.42);
  for (var k: i32 = 0; k < 10; k++) {
    // (Two layers of blades alone, lying more as they fell.)
    var o: Lying_ = Lying_(1.0, 1.0, gap[k], 1.85, wide[k], 0.42, 0.72, 1390 + k % 2, 0.003);
    let alone: bool = k == 5 || k == 9;
    if (alone) {
      o = Lying_(0.8, 0.0, gap[k], 1.95, wide[k], 0.42, 0.3, 1391, 0.003);
    }
    let b: Blade_ = blades_(at, n[k], 1310 + 10 * k, o);
    on = laidDown_(on, b, bladed_(b, f32(k) / 9.0, 0.42), 0.27 + 0.13 * low + 0.014 * f32(k), select(0.5, 0.3, alone), 0.42);
  }
  return on;
}
