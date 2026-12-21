// Made by rust/tools/today/mapShaders.mjs from today's glMap.ts (VS_BODY, FS_STAR): not to be changed by hand.
struct MapStar {
  u_quad: vec4f,
  u_lens: vec4f,
  u_depth: f32,
  u_zero: i32,
  u_px: f32,
  u_detail: f32,
  u_show: f32,
  u_frame: mat3x3f,
  u_core: vec3f,
  u_limb: vec3f,
  u_glow: vec4f,
  u_reach: f32,
  u_face: vec4f,
}
@group(0) @binding(0) var<uniform> mp: MapStar;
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
