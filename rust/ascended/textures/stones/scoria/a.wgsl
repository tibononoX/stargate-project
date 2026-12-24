//! uses: bound, made/blocks, textures/painting, textures/crystals
// Cinder: more holes than rock, of every size, thin rough walls between them. Worn: the walls rubbed down, the holes shallower.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let at: vec2f = bent_(uv, 0.006, 20, 1101);
  let rough: f32 = swells_(uv, 44, 1102, 3);
  let low: f32 = swells_(bent_(uv, 0.02, 6, 1103), 6, 1104, 3);
  let much: f32 = smoothstep(-0.3, 0.1, swells_(uv, 4, 1105, 2));
  let wide: f32 = bubbles_(at, 17, 1106, 0.55 * much + 0.1);
  let mid: f32 = bubbles_(at, 36, 1108, 0.9);
  let fine: f32 = bubbles_(uv, 74, 1110, 0.9);
  let hole: f32 = max(wide, max(0.8 * mid, 0.5 * fine));
  let deep: f32 = 1.0 - 0.45 * worn;
  return vec2f(0.6 + 0.12 * low + 0.1 * rough - (0.3 - 0.08 * worn) * hole, 0.66 + 0.7 * low + (0.16 - 0.08 * worn) * rough - deep * (0.9 * wide + 0.45 * mid + 0.16 * fine));
}
