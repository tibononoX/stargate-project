// Made by rust/tools/today/mapShaders.mjs from today's glMap.ts (VS_BODY, FS_WORLD): not to be changed by hand.
struct MapWorld {
  u_quad: vec4f,
  u_lens: vec4f,
  u_depth: f32,
  u_zero: i32,
  u_px: f32,
  u_detail: f32,
  u_show: f32,
  u_frame: mat3x3f,
  u_sun: array<vec3f, 2>,
  u_light: array<vec3f, 2>,
  u_mode: i32,
  u_ground: vec3f,
  u_second: vec3f,
  u_sea: vec3f,
  u_cap: vec3f,
  u_cloud: vec3f,
  u_over: vec4f,
  u_grain: vec4f,
  u_craters: f32,
  u_air: vec4f,
  u_bands: i32,
  u_band: array<vec4f, 14>,
  u_spot: vec4f,
  u_spotColor: vec3f,
  u_ringlets: i32,
  u_ringlet: array<vec4f, 8>,
  u_ringColor: vec3f,
  u_pole: vec3f,
  u_shadow: vec4f,
  u_mapped: f32,
  u_cubed: f32,
  u_solidOnly: f32,
  u_groundFrame: mat3x3f,
}
@group(0) @binding(0) var<uniform> mp: MapWorld;
struct Between {
  @builtin(position) at: vec4f,
  @location(0) v_q: vec2f,
}
var<private> gl_Position: vec4f;
var<private> a_unit: vec2f;

var<private> v_q: vec2f;

fn main_() {
  let c: vec2f = a_unit * 2.0 - 1.0;
  v_q = c * mp.u_quad.z / mp.u_quad.w;
  let px: vec2f = mp.u_quad.xy + vec2f(c.x, -c.y) * mp.u_quad.z;
  gl_Position = vec4f(px / mp.u_lens.zw * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), mp.u_depth, 1.0);
}

@vertex
fn corners(@location(0) a_unit_in: vec2f) -> Between {
  a_unit = a_unit_in;
  main_();
  // (Depth as WebGL has it, -1 to 1, as ours: 0 to 1.)
  return Between(vec4f(gl_Position.xy, (gl_Position.z + gl_Position.w) * 0.5, gl_Position.w), v_q);
}
