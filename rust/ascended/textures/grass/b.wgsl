//! uses: bound, made/blocks, textures/painting, textures/sward
// Its colours by the scale.

// Thin turf: short blades lying every way, one deep, as much soil and dead needles seen as grass; its second face, broad: drier and greener in patches.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 831, 0.8, 1.0, 0.4);
  }
  let low: f32 = swells_(uv, 4, 841, 3);
  var b: Blade_ = Blade_(0.0, 0.0, 0.0, 0.0);
  for (var k: i32 = 0; k < 5; k++) {
    let n: i32 = 18 + (k * 3) % 8;
    let l: Blade_ = blades_(uv, n, 1600 + 10 * k, 0.85, 1.75, (0.0025 + 0.0003 * f32((k * 2) % 5)) * f32(n), 0.3, 0.25);
    if (l.h > b.h) { b = l; }
  }
  if (b.h <= 0.0) {
    // (Lighter than under a thick sward, where no light comes.)
    let under: vec2f = thatch_(uv, 851, low);
    return vec2f(0.3 + 0.6 * (under.x - 0.25), under.y);
  }
  return vec2f(0.56 + 0.75 * (bladed_(b, 0.35 + 0.65 * b.h) - 0.55) + 0.03 * low, clamp(0.24 + 0.12 * low + 0.36 * b.h + 0.04 * (1.0 - b.out_ * b.out_), 0.0, 1.0));
}
