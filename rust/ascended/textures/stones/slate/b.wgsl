//! uses: bound, made/blocks, textures/painting, textures/crystals
// Veined: white quartz in its cracks, long straight lines and thin ones off them, on faces split as clean. Worn: rubbed as smooth as the slate, whiter.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let at: vec2f = bent_(uv, 0.004, 26, 971);
  let first: vec2f = sheet_(at, 4, 972, 0.06);
  let fine: f32 = swells_(uv, 60, 974, 2);
  let low: f32 = swells_(uv, 4, 975, 3);
  let wide: f32 = splitsFrom_(bent_(uv, 0.005, 14, 976), 3, 977, 0.45, 2.6, 0.036, 0.012);
  let thin: f32 = splitsFrom_(bent_(uv, 0.005, 14, 979), 5, 980, 0.32, 2.2, 0.024, 0.02);
  let vein: f32 = max(wide, 0.75 * thin);
  let much: f32 = 1.0 - 0.72 * worn;
  return vec2f(0.46 + much * (0.05 * first.x - 0.07 * first.y) + 0.12 * low + 0.05 * fine + 0.42 * vein, 0.45 + much * 0.45 * first.x + 0.3 * low + 0.06 * fine + (0.1 - 0.03 * worn) * vein);
}
