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
var<private> gl_FragCoord: vec4f;
fn lookHere_u_picture(p: vec2f) -> vec4f { return textureSample(picture, read, vec2f(p.x, 1.0 - p.y)); }
@group(1) @binding(0) var picture: texture_2d<f32>;
@group(1) @binding(1) var read: sampler;
var<private> v_unit: vec2f;

var<private> o: vec4f;

fn grain(p: vec2f) -> f32 {
  return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715)))) - 0.5;
}

fn main_() {
  let c: vec3f = lookHere_u_picture(v_unit).xyz;
  o = vec4f(max(c * c * mp.u_show + grain(gl_FragCoord.xy) / 255.0, vec3f(0.0)), 0.0);
}

@fragment
fn pixels(b: Between) -> @location(0) vec4f {
  gl_FragCoord = b.at;
  v_unit = b.v_unit;
  main_();
  return o;
}
