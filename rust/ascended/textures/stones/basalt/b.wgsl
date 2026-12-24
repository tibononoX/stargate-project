//! uses: bound, made/blocks, textures/painting, textures/crystals
// Bubbled, as a flow is near its top: holes of every size, drawn a little one way, in companies that thin out into the bare stone. Worn: the same holes, shallower,
// their rims gone round.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let where_: f32 = swells_(bent_(uv, 0.02, 6, 831), 4, 833, 2);
  let many: f32 = clamp(0.36 + 2.2 * where_, 0.03, 0.85);
  let wide: f32 = bubbles_(uv, 34, 835, 0.5 * many);
  let fine: f32 = bubbles_(uv, 62, 838, many);
  let rough: f32 = swells_(uv, 36, 841, 3);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 843), 3, 844, 3);
  let big: vec2f = facets_(bent_(uv, 0.005, 30, 846), 4, 847, 0.3);
  let hole: f32 = max(wide, fine);
  let lies: vec2f = mix(vec2f(0.08 * (big.y - 0.5), big.x), vec2f(0.12 * low, 0.6 * low), worn);
  return vec2f(0.54 + lies.x + 0.06 * rough - (0.24 - 0.07 * worn) * min(hole, 1.0),
    0.5 + lies.y + 0.09 * rough - (1.0 - 0.55 * worn) * (0.9 * wide + 0.4 * fine));
}
