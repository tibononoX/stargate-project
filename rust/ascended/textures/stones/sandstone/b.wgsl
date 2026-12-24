//! uses: bound, made/blocks, textures/painting, textures/crystals
// Honeycombed: hollows side by side that salt and wind dug, thin walls left between, in patches. Worn: the same hollows, shallow.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let sand: f32 = grain_(uv, 911) + 0.7 * swell_(uv, 170, 912);
  let rough: f32 = swells_(uv, 28, 913, 4);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 915), 4, 916, 3);
  let many: f32 = max(smoothstep(-0.2, 0.04, swells_(uv, 3, 917, 3)), 0.8 * worn);
  let at: vec2f = bent_(uv, 0.006, 14, 918);
  // (The small ones where the wide ones are not.)
  let wide: f32 = many * hollows_(at, 14, 919, 0.94);
  let fine: f32 = (1.0 - many) * smoothstep(-0.05, 0.1, swells_(uv, 4, 921, 2)) * hollows_(at, 29, 922, 0.75);
  let deep: f32 = 1.0 - 0.6 * worn;
  return vec2f(0.53 + 0.09 * low + 0.06 * rough + 0.08 * sand - (0.17 - 0.05 * worn) * wide - 0.09 * fine, 0.6 + 0.6 * low + 0.1 * rough + 0.04 * sand - deep * (1.3 * wide + 0.5 * fine));
}
