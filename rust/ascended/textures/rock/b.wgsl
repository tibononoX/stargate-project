//! uses: bound, made/blocks, textures/painting

// Worn smooth: long swells, a few long cracks lying near two ways, grit fallen in its hollows, small pits; its second face, broad (no line holds in it): the
// same swells, stained where water runs, lichen in specks.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 3 + v, 121 + 40 * v, 2);
  let mid: f32 = swells_(uv, 8 + 3 * v, 122 + 40 * v, 4);
  let rough: f32 = swells_(uv, 44, 123 + 40 * v, 4);
  if (v == 1) {
    let speck: f32 = smoothstep(0.2, 0.36, swells_(uv, 34, 137, 2)) * smoothstep(-0.1, 0.3, swell_(uv, 5, 139));
    let stain: f32 = smoothstep(0.0, 0.35, swells_(bent_(uv, 0.03, 6, 175), 6, 177, 3));
    return vec2f(0.5 + 0.08 * low + 0.1 * mid + 0.12 * rough + 0.12 * speck - 0.09 * stain, clamp(0.5 + 0.36 * low + 0.24 * mid + 0.09 * rough, 0.0, 1.0));
  }
  let long1: f32 = splits_(uv, 3, 124, 0.26, 2.2, 0.021);
  let long2: f32 = splits_(uv, 9, 127, 0.1, 2.2, 0.05);
  let pits: Laid_ = things_(uv, 56, 130, Things_(0.45, 0.3, 1.0, 2.0, 1.3, 7, 0.8, 1.0, 0.0, 0.0, 2.0, 0.1, vec3f(0.05, -0.1, 0.4), 4));
  let pit: f32 = smoothstep(0.0, 0.3, pits.h);
  let g: Laid_ = things_(uv, 64, 135, Things_(0.6, 0.3, 1.1, 1.8, 1.4, 5, 0.3, 0.9, 0.15, 0.3, 2.0, 0.12, vec3f(1.0, 0.0, 1.0), 4));
  let here: f32 = smoothstep(0.12, 0.4, -low);
  let on: f32 = here * stands_(g.h, 64, 0.3);
  let is: f32 = smoothstep(0.0, 0.05, on);
  let crack: f32 = max(long1, 0.7 * long2);
  return vec2f(0.5 + 0.08 * low + 0.1 * mid + 0.12 * rough - 0.22 * crack - 0.12 * pit - 0.08 * here * g.foot * (1.0 - is) + 0.12 * is * (g.id - 0.3),
    clamp(0.55 + 0.34 * low + 0.2 * mid + 0.09 * rough - 0.3 * long1 - 0.18 * long2 - 0.14 * pit + on, 0.0, 1.0));
}
