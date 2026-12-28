//! uses: bound, afar, made/blocks

// The trees seen as dots: what they are told of their own (the window's size, where a picture's cover ends, where the groups' pictures begin, each
// kind's crown's mean colour); every tree of the pool's small pictures, a layer a tree, the groups' after them (`pictured.rs`).
@group(3) @binding(27) var<uniform> dts: Dots;
@group(3) @binding(28) var u_farColours: texture_2d_array<f32>;
@group(3) @binding(29) var u_farSurfaces: texture_2d_array<f32>;
fn look_u_farColours(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_farColours, held, p.xy, i32(round(p.z)), lod); }
fn look_u_farSurfaces(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_farSurfaces, held, p.xy, i32(round(p.z)), lod); }
fn fetch_u_farSurfaces(p: vec3i, lod: i32) -> vec4f { return textureLoad(u_farSurfaces, p.xy, p.z, lod); }
fn lookHere_u_farColours(p: vec3f) -> vec4f { return textureSample(u_farColours, held, p.xy, i32(round(p.z))); }
fn lookHere_u_farSurfaces(p: vec3f) -> vec4f { return textureSample(u_farSurfaces, held, p.xy, i32(round(p.z))); }

// How many of them are told what they are, a point each, by rows (draw/src/dotted.rs).
const DOTTED_ = vec2u(1024u, 1024u);
// A dot: a square as wide as its tree is seen, all at its middle's depth; what its corner worked out, in whole numbers; where a pixel is on it (0 to 1,
// its first row the top).
struct Dotted {
  @invariant @builtin(position) at: vec4f,
  @location(0) @interpolate(flat) v_its: vec4u,
  @location(1) @interpolate(flat) v_light: vec4u,
  @location(2) @interpolate(flat) v_tone: f32,
  @location(3) @interpolate(flat) v_rods: f32,
  @location(4) @interpolate(flat) v_group: vec2u,
  @location(5) v_on: vec2f,
}
