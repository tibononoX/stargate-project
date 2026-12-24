//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Nearly smooth: long soft drifts, faint ripples that come and go, coarser grains gathered in the low places; its second face, broad: the drifts, wider.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 3 + v, 71 + 40 * v, 3);
  let grain: f32 = grain_(uv, 79);
  let fine: f32 = swells_(uv, 40, 78, 3);
  if (v == 1) {
    return vec2f(0.48 + 0.08 * low + 0.03 * grain + 0.03 * fine, 0.44 + 0.46 * low + 0.012 * grain + 0.05 * fine);
  }
  let r: vec2f = ripples_(bent_(uv, 0.006, 9, 85), vec3f(2.0, 18.0, 1.0), vec3f(-1.0, 21.0, 0.9), vec3f(5.0, 17.0, 0.7), 73);
  let x: f32 = rippled_(r.x);
  let alive: f32 = smoothstep(-0.15, 0.4, swell_(uv, 3, 77)) * smoothstep(0.1, 0.5, r.y);
  let up: f32 = alive * (x - 0.4);
  let coarse: f32 = smoothstep(0.05, 0.4, -low + 0.35 * swell_(uv, 13, 81)) * swells_(uv, 90, 82, 2);
  return vec2f(0.47 + 0.09 * low + 0.06 * up + 0.06 * grain + 0.04 * fine + 0.08 * coarse, 0.42 + 0.42 * low + 0.34 * up + 0.012 * grain + 0.06 * fine + 0.05 * coarse);
}
