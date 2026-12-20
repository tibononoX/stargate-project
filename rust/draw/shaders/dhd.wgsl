//! uses: bound, made/blocks

// The DHD, by its model's corners (forms::dhd): what it is told, as today's `GateWorld.drawDhd` tells it, in one block; its keys' symbols, a picture
// of them all (forms::dhd::picture), read smoothly and at a slant as today's is.
@group(3) @binding(72) var<uniform> dh: Dhd;
@group(3) @binding(73) var u_symbols: texture_2d<f32>;
@group(3) @binding(74) var engraved: sampler;
fn lookHere_u_symbols(p: vec2f) -> vec4f { return textureSample(u_symbols, engraved, p); }

// A corner as it is kept (its place, its way out; its part, its key), and what it passes to its pixels.
struct DhdCorner {
  @location(0) a_at: vec3f,
  @location(1) a_out: vec3f,
  @location(2) a_part: vec2f,
}
struct DhdSeen {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_at: vec3f,
  @location(1) v_out: vec3f,
  @location(2) @interpolate(flat) v_part: i32,
  @location(3) @interpolate(flat) v_key: i32,
  @location(4) v_air: vec4f,
  @location(5) v_shine: vec4f,
  @location(6) v_world: vec3f,
}
