//! uses: bound, made/blocks, textures/painting

// The wind's ripples, some 9 cm apart, that fork and die out, a short steep side away from the wind; its second face, broad and sheltered: soft hollows alone.
fn painted(uv: vec2f) -> vec2f {
  let low: f32 = swells_(uv, 3, 58, 3);
  let grain: f32 = grain_(uv, 61);
  let fine: f32 = swell_(bent_(uv, 0.02, 6, 63), 40, 62);
  if (fr.u_paint_variant == 1) {
    let broad: f32 = swells_(uv, 5, 64, 3);
    return vec2f(0.48 + 0.07 * broad + 0.03 * grain + 0.02 * fine, 0.46 + 0.36 * broad + 0.05 * grain + 0.04 * fine);
  }
  let r: vec2f = ripples_(uv, vec3f(2.0, 18.0, 1.0), vec3f(0.0, 20.0, 0.75), vec3f(4.0, 17.0, 0.6), 51);
  let alive: f32 = smoothstep(0.08, 0.42, r.y) * (0.35 + 0.65 * smoothstep(-0.5, 0.0, swell_(uv, 3, 57)));
  let up: f32 = alive * (rippled_(r.x) - 0.5);
  return vec2f(0.47 + 0.12 * up + 0.05 * low + 0.06 * grain + 0.02 * fine, 0.44 + 0.68 * up + 0.14 * low + 0.05 * grain + 0.03 * fine);
}
