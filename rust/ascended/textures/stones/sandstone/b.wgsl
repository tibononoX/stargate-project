//! uses: bound, made/blocks, textures/painting, textures/crystals
// Honeycombed: hollows side by side that salt and wind dug, thin walls left between, in patches. Worn: the same hollows, shallow.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let sand: f32 = grain_(uv, 911) + 0.7 * swell_(uv, 170, 912);
  let rough: f32 = swells_(uv, 28, 913, 4);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 915), 4, 916, 3);
  let many: f32 = smoothstep(-0.12, 0.12, swells_(uv, 3, 917, 3));
  let at: vec2f = bent_(uv, 0.008, 14, 918);
  let cell: Plate_ = plates_(at, 15, 919);
  let small: Plate_ = plates_(at, 31, 920);
  // (Some never hollowed; the small ones where the wide ones are not.)
  let wide: f32 = many * step(0.22, cell.id) * smoothstep(0.05, 0.34, cell.edge);
  let fine: f32 = (1.0 - many) * smoothstep(-0.05, 0.1, swells_(uv, 4, 921, 2)) * step(0.45, small.id) * smoothstep(0.06, 0.34, small.edge);
  let deep: f32 = 1.0 - 0.6 * worn;
  return vec2f(0.53 + 0.09 * low + 0.06 * rough + 0.08 * sand - (0.2 - 0.08 * worn) * wide - 0.1 * fine, 0.6 + 0.6 * low + 0.14 * rough + 0.06 * sand - deep * (1.7 * wide + 0.5 * fine));
}
