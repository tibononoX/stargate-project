//! uses: bound, made/blocks

// The things seen by their pictures, past where their models are drawn: what they are told of their own (the plants' looks now, how far they are
// drawn, the window's size); every kind's pictures, a layer a kind, seen from eight by eight ways (`strewn.rs`).
@group(3) @binding(55) var<uniform> sp: Specks;
@group(3) @binding(56) var u_pictures: texture_2d_array<f32>;
@group(3) @binding(57) var u_pictureWays: texture_2d_array<f32>;
fn look_u_pictures(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_pictures, held, p.xy, i32(round(p.z)), lod); }
fn look_u_pictureWays(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_pictureWays, held, p.xy, i32(round(p.z)), lod); }

// A thing lying far: as one near (its foot and size; its turn, light and ground's slope; its kind, cover and year's warmth), then a chance of its
// own and how thick its wood is round it.
struct Speck {
  @location(0) a_place: vec4f,
  @location(1) a_how: vec4f,
  @location(2) a_own: vec4f,
  @location(3) a_more: vec4f,
  // (Its tile's move from the chart it was laid on to the chart now: (cos, sin) of its turn, then (x, z); trees.rs `MOVE`.)
  @location(4) moved: vec4f,
  @builtin(vertex_index) corner: u32,
}
// A speck: a square as wide as its thing is seen, all at its ball's near side's depth; what its corner worked out; where a pixel is on it (0 to 1,
// its first row the top), with the gate's lights on it.
struct Specked {
  @invariant @builtin(position) at: vec4f,
  @location(0) @interpolate(flat) v_centre: vec3f,
  @location(1) @interpolate(flat) v_ball: vec4f,
  // (With each way of its frame, a colour of its ground; with its second tint, its foot and that ground's kind: `v_soil`, a stone's or what is left on it.)
  @location(2) @interpolate(flat) v_to0: vec4f,
  @location(3) @interpolate(flat) v_to1: vec4f,
  @location(4) @interpolate(flat) v_to2: vec4f,
  @location(5) @interpolate(flat) v_right: vec3f,
  @location(6) @interpolate(flat) v_up: vec3f,
  @location(7) @interpolate(flat) v_cell: vec4f,
  @location(8) @interpolate(flat) v_lies: vec4f,
  @location(9) @interpolate(flat) v_tintA: vec4f,
  @location(10) @interpolate(flat) v_tintB: vec4f,
  @location(11) @interpolate(flat) v_shown: vec2f,
  @location(12) v_air: vec4f,
  @location(13) v_shine: vec4f,
  @location(14) v_blue: vec4f,
  @location(15) v_orange: vec4f,
}
