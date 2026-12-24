//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Settled snow: soft swells, a thin crust the wind has scoured here and there, its edges a grain high; its second face, broad: drifts with a low sharp lip down
// the wind.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 3, 201 + 40 * v, 3);
  let fine: f32 = swells_(uv, 34, 202 + 40 * v, 3);
  let grain: f32 = grain_(uv, 203);
  if (v == 1) {
    let r: vec2f = ripples_(bent_(uv, 0.03, 5, 204), vec3f(1.0, 5.0, 1.0), vec3f(-1.0, 7.0, 0.9), vec3f(2.0, 6.0, 0.8), 205);
    let alive: f32 = smoothstep(0.15, 0.55, r.y) * smoothstep(-0.1, 0.35, swell_(uv, 3, 206));
    let up: f32 = alive * (rippled_(r.x) - 0.4);
    return vec2f(0.5 + 0.05 * low + 0.05 * up + 0.03 * fine, 0.45 + 0.34 * low + 0.3 * up + 0.05 * fine);
  }
  // (Scoured: a low ragged step round where the crust is gone.)
  let gone: f32 = smoothstep(0.1, 0.19, swells_(bent_(uv, 0.012, 14, 207), 5, 208, 4));
  return vec2f(0.5 + 0.05 * low + 0.03 * fine + 0.04 * grain - 0.04 * gone, 0.5 + 0.28 * low + 0.07 * fine + 0.02 * grain - 0.07 * gone * (1.0 - 0.5 * fine));
}
