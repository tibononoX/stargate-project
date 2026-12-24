//! uses: bound, made/blocks, textures/painting

// In flat layers, stepped: thin beds one on another, the upper ones broken back slab by slab, each bed its own tone, crumbs at their feet; its second face,
// broad (no line holds in it): a few wide beds, a low step between them.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let at: vec2f = bent_(bent_(uv, 0.012, 9, 145), 0.004, 30, 143);
  let rough: f32 = swells_(uv, 30, 148 + 40 * v, 5);
  let low: f32 = swells_(uv, 3, 142 + 40 * v, 2);
  var h: f32 = 0.0;
  var bed: f32 = 0.5;
  var foot: f32 = 0.0;
  var joint: f32 = 0.0;
  var id: f32 = 0.5;
  let beds: i32 = 5 - 2 * v;
  for (var k: i32 = 0; k < beds; k++) {
    let n: i32 = 6 + (k * 3 + 1) % 4 + 2 * v;
    let s: Slab_ = slabs_(at, n, 151 + 2 * k + 40 * v, -0.3 + select(0.15, 0.25, v == 1) * f32(k));
    let up: f32 = smoothstep(0.0, select(0.009, 0.013, v == 1) * f32(n), s.inside);
    h += (0.7 + 0.4 * fract(f32(k) * 0.618)) * up;
    if (s.inside > 0.0) {
      bed = fract(0.37 + f32(k) * 0.382);
      joint = (1.0 - smoothstep(0.0, 0.009 * f32(n), s.joint)) * step(0.78, s.id) * f32(1 - v);
      foot = 0.0;
      id = s.id;
    } else {
      foot = max(foot, 1.0 - smoothstep(0.0, 0.03 * f32(n), -s.inside));
    }
  }
  let n: i32 = 50 + 30 * v;
  let p: Laid_ = things_(uv, n, 149, Things_(0.95, 0.35, 1.4, 1.8, 1.4, 5, 0.2, 0.8, 0.15, 0.4, 2.0, 0.1, vec3f(1.0, 0.0, 1.0), 4));
  let on: f32 = step(p.id, 0.9 * foot + 0.04) * stands_(p.h, n, 0.24);
  let is: f32 = smoothstep(0.0, 0.05, on);
  return vec2f(0.49 + 0.16 * (bed - 0.5) + 0.05 * (id - 0.5) + 0.14 * rough + 0.05 * low - 0.1 * joint - 0.1 * foot * (1.0 - is) + 0.12 * is * (fract(p.id * 9.0) - 0.3),
    clamp(0.06 + (0.18 - 0.06 * f32(v)) * h + 0.09 * rough + 0.05 * low - 0.06 * joint + on, 0.0, 1.0));
}
