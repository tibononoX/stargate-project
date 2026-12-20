//! uses: made/blocks

// The trees drawn by their corners: each tree of the pool's own numbers (its box, its leaf's and its bark's, its colours, its year now), in a list; the one
// being drawn told by its place in it, which every tree standing carries.
@group(3) @binding(20) var<storage, read> treesOf: array<Tree>;
var<private> tr: Tree;
// Which of a tree's two passes: its depth alone first, then lit where it is the nearest. One pass for now: lit.
fn isEarly_() -> bool { return false; }

// A corner as it is kept (forms::mesh::packed): its place over its tree's box and its own number, its normal and its material, its colour, its place on its
// card; then the tree standing: its foot and its size; its turn, its light, its share of the dither; whether it lies, its half of the planet, its ground's
// slope; which of the pool it is.
struct Corner {
  @location(0) p_at: vec4f,
  @location(1) p_normal: vec4f,
  @location(2) p_colour: vec4f,
  @location(3) p_uv: vec2f,
  @location(4) a_place: vec4f,
  @location(5) a_how: vec4f,
  @location(6) a_how2: vec4f,
  @location(7) which: u32,
}
struct Leafed {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_local: vec3f,
  @location(1) v_normal: vec3f,
  @location(2) v_colour: vec3f,
  @location(3) @interpolate(flat) v_mat: i32,
  @location(4) v_uv: vec2f,
  @location(5) @interpolate(flat) v_how: vec4f,
  @location(6) v_at: vec3f,
  @location(7) @interpolate(flat) v_k: f32,
  @location(8) @interpolate(flat) v_h: i32,
  @location(9) v_air: vec4f,
  @location(10) v_shine: vec4f,
  @location(11) @interpolate(flat) which: u32,
}
