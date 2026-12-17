struct Piece {
  @location(0) a_grid: vec2f,
  @location(1) a_middle: vec4f,
  @location(2) a_along: vec4f,
  @location(3) a_across: vec4f,
  @location(4) a_from: vec4f,
}
// A picture's first row is its lowest, as today's game has it, turned over when it is shown. Its depth: so near as this, m, over how far it is, 0 where nothing is:
// as fine a tenth of a millimetre ahead as a planet away.
const NEAREST_: f32 = 0.05;
fn placed(p: vec4f) -> vec4f { return vec4f(p.x, -p.y, NEAREST_, p.w); }
