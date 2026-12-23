// Made by rust/tools/today/mapShaders.mjs from today's glGalaxy.ts (VS_DISC, FS_DISC): not to be changed by hand.
struct MapDisc {
  u_eye: vec3f,
  u_right: vec3f,
  u_up: vec3f,
  u_back: vec3f,
  u_lens: vec4f,
  u_f: f32,
  u_show: f32,
}
@group(0) @binding(0) var<uniform> mp: MapDisc;
struct Between {
  @builtin(position) at: vec4f,
  @location(0) v_unit: vec2f,
}
var<private> gl_Position: vec4f;
var<private> a_unit: vec2f;

var<private> v_unit: vec2f;

fn main_() {
  v_unit = a_unit;
  let q: vec3f = vec3f((a_unit * 2.0 - 1.0) * 55120.0, 0.0) - mp.u_eye;
  let z: f32 = -dot(q, mp.u_back);
  gl_Position = vec4f((2.0 * mp.u_lens.x / mp.u_lens.z - 1.0) * z + 2.0 * dot(q, mp.u_right) * mp.u_f / mp.u_lens.z, (1.0 - 2.0 * mp.u_lens.y / mp.u_lens.w) * z + 2.0 * dot(q, mp.u_up) * mp.u_f / mp.u_lens.w, 0.0, z);
}

@vertex
fn corners(@location(0) a_unit_in: vec2f) -> Between {
  a_unit = a_unit_in;
  main_();
  // (Depth as WebGL has it, -1 to 1, as ours: 0 to 1.)
  return Between(vec4f(gl_Position.xy, (gl_Position.z + gl_Position.w) * 0.5, gl_Position.w), v_unit);
}
