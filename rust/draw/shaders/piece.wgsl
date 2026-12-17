struct Piece {
  @location(0) a_grid: vec2f,
  @location(1) a_middle: vec4f,
  @location(2) a_along: vec4f,
  @location(3) a_across: vec4f,
  @location(4) a_from: vec4f,
}
// A picture's first row is its lowest, as today's game has it, turned over when it is shown; its depth from 0, not from -1.
fn placed(p: vec4f) -> vec4f { return vec4f(p.x, -p.y, 0.5 * (p.z + p.w), p.w); }
