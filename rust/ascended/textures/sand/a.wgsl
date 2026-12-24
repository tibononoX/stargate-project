//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// The wind's ripples, some 9 cm apart: they climb with the wind to a sharp crest and fall away behind it, fork, and die out in smooth places; the coarse pale
// grains on the crests, the fine dark ones between. Its second face, broad and sheltered: soft hollows alone.
fn painted(uv: vec2f) -> vec2f {
  let low: f32 = swells_(uv, 3, 58, 3);
  let grain: f32 = grain_(uv, 61);
  let fine: f32 = swells_(uv, 48, 62, 2);
  if (fr.u_paint_variant == 1) {
    let broad: f32 = swells_(uv, 4, 64, 4);
    return vec2f(0.48 + 0.08 * broad + 0.03 * grain + 0.03 * fine, 0.46 + 0.46 * broad + 0.012 * grain + 0.05 * fine);
  }
  let r: vec2f = ripples_(bent_(uv, 0.006, 9, 65), vec3f(2.0, 18.0, 1.0), vec3f(0.0, 20.0, 0.75), vec3f(4.0, 17.0, 0.6), 51);
  let alive: f32 = smoothstep(0.05, 0.36, r.y) * (0.35 + 0.65 * smoothstep(-0.45, 0.0, swell_(uv, 3, 57)));
  let x: f32 = rippled_(r.x);
  let up: f32 = alive * (x - 0.4);
  let crest: f32 = alive * smoothstep(0.62, 1.0, x);
  return vec2f(0.46 + 0.09 * up + 0.08 * crest + 0.05 * low + (0.06 + 0.05 * crest) * grain + 0.03 * fine, 0.42 + 0.68 * up + 0.2 * low + 0.01 * grain + 0.055 * fine);
}
