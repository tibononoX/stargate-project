// The tunnel of a trip through the gate: what its seven programs are told, and the pictures they read (draw/src/trip.rs).
@group(3) @binding(90) var<uniform> trp: Trip;
// The way's rings (each number's bits, read whole), the clouds of its wall, the tunnel as it was drawn, and the last view of the world left.
@group(3) @binding(91) var u_ways: texture_2d<u32>;
@group(3) @binding(92) var u_clouds: texture_3d<f32>;
@group(3) @binding(93) var u_wall: texture_2d<f32>;
@group(3) @binding(94) var u_was: texture_2d<f32>;
@group(3) @binding(95) var clouded: sampler;
@group(3) @binding(96) var walled: sampler;
@group(3) @binding(98) var wased: sampler;
fn fetch_u_ways(p: vec2i, lod: i32) -> vec4f { return bitcast<vec4f>(textureLoad(u_ways, p, 0)); }
fn look_u_clouds(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_clouds, clouded, p, lod); }
fn look_u_wall(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_wall, walled, p, lod); }
fn lookHere_u_wall(p: vec2f) -> vec4f { return textureSample(u_wall, walled, p); }
// (Kept as the view is, upside down from today's: read the other way up. Mirrored past its sides.)
fn look_u_was(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_was, wased, vec2f(p.x, 1.0 - p.y), lod); }

// A place as today's has it, on the card: its pictures are kept upside down, as the view's are (`placed`, of no depth).
fn tripPlaced(p: vec4f) -> vec4f { return vec4f(p.x, -p.y, 0.5 * p.w, p.w); }

struct TripWhole {
  @builtin(position) at: vec4f,
  @location(0) v_uv: vec2f,
}
struct TripTube {
  @builtin(position) at: vec4f,
  @location(0) v_rel: vec3f,
  @location(1) v_out: vec3f,
  @location(2) v_round: vec2f,
  @location(3) v_far: f32,
  @location(4) v_end: f32,
}
struct TripStreak {
  @builtin(position) at: vec4f,
  @location(0) v_at: vec2f,
  @location(1) v_light: f32,
}
struct TripSlit {
  @builtin(position) at: vec4f,
  @location(0) v_at: vec2f,
  @location(1) v_long: f32,
  @location(2) @interpolate(flat) v_light: vec3f,
}
struct TripStar {
  @builtin(position) at: vec4f,
  @location(0) v_at: vec2f,
  @location(1) v_light: vec3f,
  @location(2) v_kind: f32,
}
// What a smaller size of a picture is made from.
@group(3) @binding(97) var u_halved: texture_2d<f32>;
