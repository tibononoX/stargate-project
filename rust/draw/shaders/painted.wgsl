//! uses: made/blocks, trees, plants

// A thing's pictures being made: each of its sides' own numbers (how it is seen flat from there, its frame, its kind's own), in a list, the side
// being drawn told by the draw's own number.
@group(3) @binding(54) var<storage, read> paintsOf: array<Painted>;
var<private> pn: Painted;

// Its colour and how much of the pixel it covers; then what its lighting far off is worked out from.
struct Painting {
  @location(0) colour: vec4f,
  @location(1) way: vec4f,
}
// A place as today's game sees it flat (its depth from -1 to 1, its first row the lowest), as the card takes it.
fn laidFlat_(p: vec4f) -> vec4f { return vec4f(p.x, -p.y, 0.5 * (p.z + p.w), p.w); }
// What a corner of a rock (or a stone, or the tuft) passes to its pixels as its pictures are made; then a plant's.
struct PaintedRock {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_out: vec3f,
  @location(1) v_color: vec3f,
  @location(2) v_spot: vec3f,
  @location(3) @interpolate(flat) side: u32,
  @location(4) @interpolate(flat) v_side: f32,
}
struct PaintedPlant {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_local: vec3f,
  @location(1) v_normal: vec3f,
  @location(2) v_colour: vec3f,
  @location(3) @interpolate(flat) v_mat: i32,
  @location(4) v_uv: vec2f,
  @location(5) @interpolate(flat) v_k: f32,
  @location(6) v_high: f32,
  @location(7) @interpolate(flat) side: u32,
}
