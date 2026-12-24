//! uses: bound, made/blocks, textures/painting, textures/sward
// Its colours by the scale.

// Grass lying down: flat blades a hand long, from thin to as wide as a finger's nail, nine deep over one another, those of a hand's width more or less one way;
// soil and dead needles where they leave a gap, straw among them.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return swardBroad_(uv, 801);
  }
  let low: f32 = swells_(uv, 4, 811, 3);
  let at: vec2f = bent_(uv, 0.003, 9, 813);
  var n: array<i32, 9> = array<i32, 9>(18, 22, 19, 24, 17, 21, 20, 23, 16);
  var wide: array<f32, 9> = array<f32, 9>(0.0054, 0.0044, 0.0058, 0.0036, 0.0056, 0.0042, 0.0052, 0.0034, 0.005);
  var on: vec2f = thatch_(uv, 1200, low);
  for (var k: i32 = 0; k < 9; k++) {
    let share: f32 = select(select(0.7, 0.9, k == 7), 1.0, k < 7);
    let b: Blade_ = blades_(at, n[k], 1310 + 10 * k, Lying_(share, 1.9, wide[k] * f32(n[k]), 0.5, 0.28, 0.55, 2.1, 0.0048));
    on = laidDown_(on, b, bladed_(b, f32(k) / 8.0, 0.395), 0.2 + 0.12 * low + 0.05 * f32(k) + 0.12 * b.h, 0.75, 0.395);
  }
  return on;
}
