//! uses: bound, made/blocks, ground/painting, ground/frozen, stones/crystals
// Ice the frost and the sun have eaten (rust-plan/20, part 15, I5): a white crust in small cups, coarse grains under it, a dark hole here and there where dust has melted in.
fn painted(uv: vec2f) -> vec2f {
  let grain: f32 = grain_(uv, 1631);
  let low: f32 = swells_(uv, 3, 1632, 3);
  let fine: f32 = swells_(uv, 70, 1633, 2);
  let crust: f32 = 0.7 * cups_(bent_(uv, 0.006, 26, 1634), 19, 1635) + 0.5 * cups_(bent_(uv, 0.003, 60, 1637), 47, 1638);
  let hole: f32 = holes_(bent_(uv, 0.006, 40, 1640), 24, 1641, 0.18, 0.14, 0.6, 3).x;
  return vec2f(clamp(0.52 + 0.4 * crust + 0.07 * low + 0.07 * fine + 0.06 * grain - 0.2 * hole, 0.0, 1.0), clamp(0.5 + 0.9 * crust + 0.2 * low + 0.12 * fine + 0.04 * grain - 0.16 * hole, 0.0, 1.0));
}
