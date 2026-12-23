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
var<private> gl_FragCoord: vec4f;

var<private> v_unit: vec2f;

var<private> o: vec4f;

fn grain(p: vec2f) -> f32 {
  return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715)))) - 0.5;
}

fn main_() {
  let px: vec2f = vec2f(v_unit.x * mp.u_lens.z, (1.0 - v_unit.y) * mp.u_lens.w) - mp.u_lens.xy;
  let q: vec2f = px / (0.5 * mp.u_lens.w / 0.30934);
  let d: vec3f = normalize(mp.u_right * q.x - mp.u_up * q.y - mp.u_back);
  let g: f32 = dot(d, mp.u_band);
  let band: f32 = exp(-g * g * 14.0) * mp.u_show;
  let edge: f32 = length((v_unit - 0.5) * vec2f(1.0, 0.8));
  let c: vec3f = mix(vec3f(11.0, 13.0, 21.0), vec3f(5.0, 6.0, 10.0), smoothstep(0.15, 0.75, edge)) + vec3f(6.0, 7.0, 13.0) * band;
  o = vec4f((c + grain(gl_FragCoord.xy)) / 255.0, 1.0);
}

@fragment
fn pixels(b: Between) -> @location(0) vec4f {
  gl_FragCoord = b.at;
  v_unit = b.v_unit;
  main_();
  return o;
}
