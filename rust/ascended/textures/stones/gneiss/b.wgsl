//! uses: bound, made/blocks, textures/painting, textures/crystals
// With eyes: the same rock, coarser; its thin bands and the pale eyes that lie along them are laid through the stone (ascended/shaders/faced.wgsl).
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let grains: vec2f = crystals_(bent_(uv, 0.003, 60, 1181), 116, 1182);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 1184), 4, 1185, 3);
  let rough: f32 = swells_(uv, 30, 1186, 3);
  let big: vec2f = facets_(bent_(bent_(uv, 0.01, 12, 1187), 0.004, 38, 1188), 5, 1189, 0.08);
  let broke: vec2f = (1.0 - worn) * vec2f(0.05 * (big.y - 0.5), big.x);
  return vec2f(0.5 + broke.x + 0.5 * grains.x + 0.08 * low + 0.05 * rough, 0.5 + broke.y + 0.35 * grains.y + 0.5 * low + (0.14 - 0.06 * worn) * rough);
}
