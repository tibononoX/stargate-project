//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// In flat layers, stepped: thin beds one on another, broken back block by block, each bed its own tone, crumbs at their feet; its second face, broad (no line
// holds in it): a few wide beds, a low step between them.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let at: vec2f = bent_(bent_(bent_(uv, 0.02, 7, 145), 0.008, 24, 143), 0.003, 70, 144);
  let rough: f32 = swells_(uv, 30, 148 + 40 * v, 5);
  let low: f32 = swells_(uv, 3, 142 + 40 * v, 2);
  let many: f32 = f32(4 - v);
  let a: vec4f = beds_(at, 6 + 2 * v, 151 + 40 * v, many, 0.24);
  let b: vec4f = beds_(at, 15 + 6 * v, 161 + 40 * v, 2.0, 0.24);
  let bed: f32 = fract(0.37 + 0.382 * floor(a.x + 0.5));
  // (A bed's own grain, finer along it.)
  let n: i32 = 50 + 30 * v;
  let foot: f32 = max(a.z, 0.35 * b.z);
  let p: Laid_ = things_(uv, n, 149, Things_(0.95, 0.35, 1.4, 1.8, 1.5, 5, 0.3, 0.8, 0.15, 0.4, 2.2, 0.12, vec3f(1.0, 0.0, 1.0), 4, 0.9));
  let on: f32 = step(p.id, 0.7 * foot * foot + 0.03) * rests_(p, n, 0.2);
  let is: f32 = smoothstep(0.0, 0.05, on);
  let step_: f32 = (0.84 - 0.2 * f32(v)) / (many + 0.6);
  return vec2f(0.48 + 0.17 * (bed - 0.5) + 0.06 * (a.y - 0.5) + 0.03 * (b.y - 0.5) + 0.16 * rough + 0.05 * low - 0.15 * foot * (1.0 - is) + 0.04 * max(a.w, 0.2 * b.w) + is * (0.02 + 0.08 * rounded_(p) + 0.14 * (fract(p.id * 9.0) - 0.4)),
    clamp(0.06 + step_ * (a.x + 0.22 * b.x) + 0.08 * rough + 0.05 * low + on, 0.0, 1.0));
}
