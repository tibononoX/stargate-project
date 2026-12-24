//! uses: bound, made/blocks, textures/painting

// Nearly smooth: soft hollows, faint marks of the wind here and there, its grain, a rare grit; its second face, broad: the same hollows, wider.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 4 + v, 71 + 40 * v, 4);
  let grain: f32 = grain_(uv, 79);
  if (v == 1) {
    return vec2f(0.48 + 0.07 * low + 0.04 * grain, 0.44 + 0.4 * low + 0.05 * grain);
  }
  let r: vec2f = ripples_(uv, vec3f(2.0, 18.0, 1.0), vec3f(-1.0, 21.0, 0.9), vec3f(5.0, 17.0, 0.7), 73);
  let up: f32 = smoothstep(-0.1, 0.4, swell_(uv, 4, 77)) * smoothstep(0.1, 0.5, r.y) * (rippled_(r.x) - 0.5);
  let g: Laid_ = things_(uv, 44, 81, Things_(0.05, 0.3, 0.8, 2.0, 1.3, 6, 0.7, 0.8, 0.25, 0.3, 2.4, 0.12, vec3f(1.0, 0.0, 1.0), 4));
  let on: f32 = stands_(g.h, 44, 0.4);
  return vec2f(0.48 + 0.08 * low + 0.05 * up + 0.07 * grain - 0.06 * g.foot + smoothstep(0.0, 0.05, on) * 0.12 * (g.id - 0.3), 0.38 + 0.45 * low + 0.2 * up + 0.055 * grain + on);
}
