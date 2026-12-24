//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Wet mud: soft rounded swells settled by their own weight, flat and dark where water stood in the low places, a few bubbles, small slumps at their edges; its
// second face, broad.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 1111, 0.4, 1.2, 0.0);
  }
  let at: vec2f = bent_(uv, 0.02, 7, 1121);
  let low: f32 = swells_(at, 3, 1123, 3);
  let lump: f32 = swells_(at, 9, 1125, 3);
  let fine: f32 = swells_(uv, 36, 1127, 3);
  let own: f32 = 0.5 + 0.55 * low + 0.3 * lump + 0.05 * fine;
  // (A level that soft ground flows down to: flat under it, a small bank round it.)
  let level_: f32 = 0.42;
  let wet: f32 = 1.0 - smoothstep(-0.03, 0.05, own - level_);
  let bank: f32 = exp(-42.0 * abs(own - level_ - 0.05));
  let bubble: Laid_ = things_(uv, 40, 1131, Things_(0.35, 0.2, 0.7, 2.0, 1.1, 9, 1.0, 0.7, 0.0, 0.0, 2.0, 0.12, vec3f(0.03, 0.05, 0.4), 4, 0.0));
  let h: f32 = max(own, level_ + 0.02 * lump);
  return vec2f(0.5 + 0.12 * low + 0.09 * lump + 0.08 * fine * (1.0 - wet) - 0.17 * wet + 0.06 * bank + 0.05 * smoothstep(0.0, 0.15, bubble.h), clamp(h + rests_(bubble, 40, 0.07), 0.0, 1.0));
}
