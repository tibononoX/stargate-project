// The galaxy's glow, drawn once. Its shape is today's (glGalaxy.ts FS_PICTURE); its colours are its stars' own light, worked out as the map's
// giants' are (ui/src/map/painted.rs holds the two below to it): from outside it is white, a little warm, its arms bluer, its dust brown.
/// The light of old stars, 4300 K: its middle, its bar, what lies between its arms near them.
const OLD = vec3f(1.0, 0.908, 0.770);
/// Of an arm's young ones among them, 7000 K.
const YOUNG = vec3f(0.879, 0.923, 1.0);
/// How much more of blue than of green a cloud of dust takes, and how much less of red.
const DUST = vec3f(0.78, 1.0, 1.28);
struct MapGlow {
  u_zero: i32,
}
@group(0) @binding(0) var<uniform> mp: MapGlow;
struct Between {
  @builtin(position) at: vec4f,
  @location(0) v_unit: vec2f,
}
var<private> gl_FragCoord: vec4f;

var<private> v_unit: vec2f;

var<private> o: vec4f;

fn hash(p: vec2i) -> f32 {
  var h: u32 = u32(p.x) * 374761393u + u32(p.y) * 668265263u;
  h = (h ^ (h >> 13u)) * 1274126177u;
  return f32((h ^ (h >> 16u)) & 0xffffu) / 65535.0;
}

fn vnoise(p: vec2f) -> f32 {
  let i: vec2i = vec2i(floor(p));
  var f: vec2f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2i(1, 0)), f.x), mix(hash(i + vec2i(0, 1)), hash(i + vec2i(1, 1)), f.x), f.y);
}

fn clumps(p_in: vec2f) -> f32 {
  var p = p_in;
  var v: f32 = 0.0;
  var a: f32 = 0.5;
  for (var k: i32 = 0; k < 4 + mp.u_zero; k++) {
    v += a * vnoise(p);
    p = mat2x2f(0.8, 0.6, -0.6, 0.8) * p * 2.07 + 17.3;
    a *= 0.5;
  }
  return v / 0.9375;
}

fn main_() {
  let p: vec2f = (v_unit * 2.0 - 1.0) * 55120.0;
  let r: f32 = length(p);
  let a: f32 = atan2(p.y, p.x);
  let arm: f32 = log(max(r, 4000.0) / 4000.0) / 0.2217;
  let big: f32 = clumps(p / 6500.0 + 3.1);
  let fine: f32 = clumps(p / 1500.0 + 41.0);
  let phase: f32 = 4.0 * (a - arm) + (big - 0.5) * 1.5;
  let ridge: f32 = 0.5 + 0.5 * cos(phase);
  // Two of the four arms are the stronger ones.
  let major: f32 = 0.72 + 0.28 * cos(2.0 * (a - arm) + 0.5);
  let disc: f32 = exp(-r / 12500.0) * smoothstep(53040.0, 31200.0, r);
  let within: f32 = smoothstep(2500.0, 9500.0, r);
  let light: f32 = disc * mix(0.8, (0.2 + 1.5 * ridge * ridge * major) * (0.35 + 1.25 * fine), within);
  // Dust along the arms' inner edge, broken by the same clumps.
  let lane: f32 = smoothstep(0.72, 0.97, 0.5 + 0.5 * cos(phase + 1.15)) * smoothstep(0.3, 0.6, fine) * within;
  let through: vec3f = pow(vec3f(1.0 - 0.62 * lane), DUST);
  // The bar through the middle, and the round heart of it.
  let q: vec2f = mat2x2f(0.89, -0.454, 0.454, 0.89) * p;
  let bar: f32 = exp(-pow(abs(q.x) / 8200.0, 2.4) - pow(abs(q.y) / 2700.0, 2.0));
  let heart: f32 = exp(-r / 2100.0);
  var c: vec3f = light * through * mix(OLD * 0.74, YOUNG * 0.6, smoothstep(3000.0, 15000.0, r) * (0.45 + 0.55 * ridge));
  c += OLD * (0.258 * bar + 0.38 * heart);
  // (Bright parts held back by their strongest colour, the others with it: the heart keeps its own and never burns out.)
  let top: f32 = max(max(c.x, max(c.y, c.z)), 1e-6);
  o = vec4f(sqrt(c * ((1.0 - exp(-1.15 * top)) / top)), 1.0);
}

@fragment
fn pixels(b: Between) -> @location(0) vec4f {
  gl_FragCoord = b.at;
  v_unit = b.v_unit;
  main_();
  return o;
}
