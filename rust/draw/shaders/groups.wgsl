//! uses: bound

// The far trees' groups' pictures being made (today's `forest-grouper`): each tree of a group drawn off its own small picture seen the group's way, the
// nearest over the others; its colour whole, its surface's way and shade, and its kind in the place of its depth: each pixel keeps its own kind's year.
@group(3) @binding(30) var u_smallColours: texture_2d_array<f32>;
@group(3) @binding(31) var u_smallSurfaces: texture_2d_array<f32>;
struct Gathered {
  @builtin(position) at: vec4f,
  @location(0) v_f: vec2f,
  @location(1) @interpolate(flat) v_frame: vec4f,
}
struct GatheredPixel {
  @location(0) colour: vec4f,
  @location(1) surface: vec4f,
}
