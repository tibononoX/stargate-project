//! uses: horizon

// A picture's whole square, of no corners kept: its places from -1 to 1, up as today's pictures are read.
@vertex
fn corners(@builtin(vertex_index) i: u32) -> SquareSeen {
  let a = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0;
  return SquareSeen(vec4f(a, 0.0, 1.0), vec2f(a.x, -a.y));
}
