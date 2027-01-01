//! uses: bound, made/blocks, ground/painting, stones/crystals
// Cupped: hollows the water left, side by side all over it, a hand to a forearm long, their steep side up the stream, sharp pale edges between them; here and
// there companies of small ones (docs/rust-plan/27-caves/13-the-photographs.md). Told: how much of an edge is there, how high it stands.
fn cups_(uv: vec2f, n: i32, salt: i32) -> vec3f {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var near: f32 = 9.0;
  var next: f32 = 9.0;
  var own: f32 = 0.0;
  for (var k: i32 = 0; k < 25; k++) {
    let cell: vec2i = at + vec2i(k % 5 - 2, k / 5 - 2);
    let a: vec4f = dice_(cell, n, salt);
    let b: vec4f = dice_(cell, n, salt + 1);
    let d: vec2f = p - vec2f(cell) - 0.5 - 0.9 * (a.xy - 0.5);
    let wide: f32 = mix(0.55, 1.35, a.z * a.z);
    let turn: f32 = 0.9 * (b.x - 0.5);
    let r: vec2f = vec2f(cos(turn) * d.x + sin(turn) * d.y, cos(turn) * d.y - sin(turn) * d.x);
    let long_: f32 = r.x / select(0.72, 1.45, r.x > 0.0);
    let v: f32 = (long_ * long_ + r.y * r.y / 0.72) / wide - 0.34 * wide + 0.1 * (b.y - 0.5);
    if (v < near) {
      next = near;
      near = v;
      own = a.w;
    } else {
      next = min(next, v);
    }
  }
  return vec3f(near, next - near, own);
}
fn painted(uv: vec2f) -> vec2f {
  let p: vec2f = bent_(bent_(uv, 0.03, 4, 1201), 0.008, 17, 1203);
  let large: vec3f = cups_(p, 7, 1205);
  let small: vec3f = cups_(bent_(uv, 0.02, 7, 1207), 19, 1209);
  // (Where they are small, and how worn the edges between the large ones are.)
  let fine: f32 = smoothstep(-0.04, 0.2, swells_(uv, 3, 1211, 2));
  let worn: f32 = 0.6 + 0.4 * smoothstep(-0.25, 0.15, swell_(uv, 6, 1213));
  let edge: vec2f = 1.0 - smoothstep(vec2f(0.0), vec2f(0.05, 0.1), vec2f(large.y, small.y));
  let grit: f32 = swells_(uv, 48, 1215, 2);
  let low: f32 = swells_(uv, 3, 1217, 2);
  let h: f32 = mix(0.62 * worn * large.x + 0.03 * small.x, 0.26 * large.x + 0.24 * small.x, fine);
  return vec2f(0.5 + mix(0.3 * worn * edge.x, 0.24 * edge.y + 0.1 * edge.x, fine) + 0.1 * grit, 0.42 + h + 0.12 * low + 0.012 * grit);
}
