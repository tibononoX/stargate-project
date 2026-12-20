//! uses: made/blocks, trees

// A tree's pictures being made: each of its sides' own numbers (how it is seen flat from there, its frame; which of the pool it is), in a list, the side being
// drawn told by the draw's own number.
@group(3) @binding(21) var<storage, read> bakesOf: array<Bake>;
var<private> bk: Bake;

struct Baked {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_normal: vec3f,
  @location(1) v_colour: vec3f,
  @location(2) v_at: vec3f,
  @location(3) @interpolate(flat) v_mat: i32,
  @location(4) v_uv: vec2f,
  @location(5) @interpolate(flat) v_k: f32,
  @location(6) @interpolate(flat) side: u32,
}
// Its colour and how much of the pixel it covers; its surface's way in the picture's frame, its depth in its ball, how much light is left in its crown.
struct Pictures {
  @location(0) colour: vec4f,
  @location(1) surface: vec4f,
}
// A place as today's game sees it flat (its depth from -1 to 1, its first row the lowest), as the card takes it: `far`, as far as can be, where only
// what nothing stands before may be drawn.
fn flat_(p: vec4f, far: bool) -> vec4f { return vec4f(p.x, -p.y, select(0.5 * (p.z + p.w), p.w, far), p.w); }
