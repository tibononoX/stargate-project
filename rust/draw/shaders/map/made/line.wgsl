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
var<private> gl_FragCoord: vec4f;

var<private> v_color: vec4f;

var<private> v_line: vec3f;

var<private> o: vec4f;

fn main_() {
  let d: f32 = abs(v_line.x);
  let soft: bool = v_line.z > 0.5;
  let a: f32 = mp.u_show * v_color.w * select(clamp((v_line.y - d) * mp.u_dpr + 0.5, 0.0, 1.0), exp(-3.0 * d * d / (v_line.y * v_line.y)), soft);
  o = vec4f(v_color.xyz * a, select(a, 0.0, soft));
}

@fragment
fn pixels(b: Between) -> @location(0) vec4f {
  gl_FragCoord = b.at;
  v_color = b.v_color;
  v_line = b.v_line;
  main_();
  return o;
}
