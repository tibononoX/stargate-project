// Made by rust/tools/today/mapShaders.mjs from today's glMap.ts (VS_LINE, FS_LINE): not to be changed by hand.
struct MapLine {
  u_lens: vec4f,
  u_dpr: f32,
  u_show: f32,
}
@group(0) @binding(0) var<uniform> mp: MapLine;
struct Between {
  @builtin(position) at: vec4f,
  @location(0) v_color: vec4f,
  @location(1) v_line: vec3f,
}
var<private> gl_Position: vec4f;
var<private> a_at: vec4f;

var<private> a_color: vec4f;

var<private> a_kind: vec2f;

var<private> v_color: vec4f;

var<private> v_line: vec3f;

fn main_() {
  v_color = a_color;
  v_line = vec3f(a_at.w, a_kind);
  gl_Position = vec4f(a_at.xy / mp.u_lens.zw * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), a_at.z, 1.0);
}

@vertex
fn corners(@location(0) a_at_in: vec4f, @location(1) a_color_in: vec4f, @location(2) a_kind_in: vec2f) -> Between {
  a_at = a_at_in;
  a_color = a_color_in;
  a_kind = a_kind_in;
  main_();
  // (Depth as WebGL has it, -1 to 1, as ours: 0 to 1.)
  return Between(vec4f(gl_Position.xy, (gl_Position.z + gl_Position.w) * 0.5, gl_Position.w), v_color, v_line);
}
