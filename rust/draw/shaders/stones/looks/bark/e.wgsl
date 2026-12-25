//! uses: bound, made/blocks, ground/painting
// Bark in strings (a tree fern's matted roots, a cedar's; torn wood): long strands side by side, each its own tone, some lifted over the next, that wander and end.
// High: 1 a lifted strand's back, 0 between them.
fn cords_(uv: vec2f, many: f32, salt: i32) -> vec3f {
  let x: f32 = uv.x * many + 0.7 * swells_(vec2f(uv.x, uv.y), 4, salt, 3);
  let k: i32 = i32(floor(x));
  let own: vec4f = dice_(vec2i(k, 0), i32(many), salt + 5);
  // (Each from somewhere to somewhere along it, tapered at its ends.)
  let run: f32 = abs(fract(uv.y + own.x) - 0.5) * 2.0;
  let there: f32 = 1.0 - smoothstep(0.35 + 0.5 * own.y, 0.5 + 0.5 * own.y, run);
  let off: f32 = abs(fract(x) - 0.5) * 2.0;
  return vec3f(there * sqrt(max(1.0 - off * off, 0.0)) * (0.5 + 0.5 * own.z), own.w, there);
}
fn painted(uv: vec2f) -> vec2f {
  let wide: vec3f = cords_(uv, 13.0, 1931);
  let thin: vec3f = cords_(uv, 29.0, 1951);
  let fine: f32 = swells_(uv, 48, 1971, 2);
  let top: bool = wide.x > 0.75 * thin.x;
  let high: f32 = select(0.75 * thin.x, wide.x, top);
  let own: f32 = select(thin.y, wide.y, top);
  return vec2f(0.5 + 0.34 * (own - 0.5) + 0.2 * fine, clamp(high + 0.12 * fine, 0.0, 1.0));
}
