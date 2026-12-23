//! uses: horizon

// The whole view, of no corners kept: its places from 0 to 1 as a picture of the view is read.
@vertex
fn corners(@builtin(vertex_index) i: u32) -> SquareSeen {
  let a = vec2f(f32(i & 1u), f32(i >> 1u));
  return SquareSeen(vec4f(a.x * 2.0 - 1.0, 1.0 - a.y * 2.0, 0.0, 1.0), a);
}
