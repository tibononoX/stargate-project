// Made by rust/tools/today/mapShaders.mjs from today's glMap.ts (VS_FULL, FS_SPACE): not to be changed by hand.
struct MapSpace {
  u_right: vec3f,
  u_up: vec3f,
  u_back: vec3f,
  u_lens: vec4f,
  u_band: vec3f,
  u_show: f32,
}
@group(0) @binding(0) var<uniform> mp: MapSpace;
struct Between {
  @builtin(position) at: vec4f,
  @location(0) v_unit: vec2f,
}
var<private> gl_Position: vec4f;
var<private> a_unit: vec2f;

var<private> v_unit: vec2f;

fn main_() {
  v_unit = a_unit;
  gl_Position = vec4f(a_unit * 2.0 - 1.0, 0.999999, 1.0);
}

@vertex
fn corners(@location(0) a_unit_in: vec2f) -> Between {
  a_unit = a_unit_in;
  main_();
  // (Depth as WebGL has it, -1 to 1, as ours: 0 to 1.)
  return Between(vec4f(gl_Position.xy, (gl_Position.z + gl_Position.w) * 0.5, gl_Position.w), v_unit);
}
