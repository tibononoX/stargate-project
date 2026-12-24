//! uses: bound, made/blocks, textures/painting, textures/sward
// Its colours by the scale.

// Grass lying down: blades as wide as a finger's nail, a hand long, flat over one another eight deep, those of a hand's width more or less one way; soil and dead
// needles where they leave a gap, straw among them; its second face, broad: drier and greener in patches.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 801, 0.9, 0.9, 0.4);
  }
  let low: f32 = swells_(uv, 4, 811, 3);
  let at: vec2f = bent_(uv, 0.003, 9, 813);
  var b: Blade_ = Blade_(0.0, 0.0, 0.0, 0.0);
  for (var k: i32 = 0; k < 8; k++) {
    // (Of two widths and more, 9 to 16 mm: `wide` is half of one, of the square's side.)
    let n: i32 = 14 + (k * 5) % 7;
    let wide: f32 = 0.0027 + 0.0021 * f32((k * 3) % 5) / 4.0;
    var l: Blade_ = blades_(at, n, 1300 + 10 * k, 1.0, 1.9, wide * f32(n), 0.28, 0.55);
    l.h *= 0.7 + 0.043 * f32(k);
    if (l.h > b.h) { b = l; }
  }
  if (b.h <= 0.0) {
    return thatch_(uv, 821, low);
  }
  return vec2f(bladed_(b, b.h) + 0.03 * low, clamp(0.24 + 0.12 * low + 0.4 * b.h + 0.04 * (1.0 - b.out_ * b.out_), 0.0, 1.0));
}
