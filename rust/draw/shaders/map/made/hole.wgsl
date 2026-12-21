// Made by rust/tools/today/mapShaders.mjs from today's glMap.ts (VS_BODY, FS_HOLE): not to be changed by hand.
struct MapHole {
  u_quad: vec4f,
  u_lens: vec4f,
  u_depth: f32,
  u_px: f32,
  u_show: f32,
  u_axis: vec3f,
  u_hot: vec3f,
  u_mid: vec3f,
  u_cool: vec3f,
  u_disc: vec4f,
  u_solid: f32,
}
@group(0) @binding(0) var<uniform> mp: MapHole;
struct Between {
  @builtin(position) at: vec4f,
  @location(0) v_q: vec2f,
}
var<private> gl_FragCoord: vec4f;

var<private> v_q: vec2f;

var<private> o: vec4f;

fn corners(h_in: vec4u) -> vec4f {
  var h = h_in;
  h = (h ^ (h >> vec4u(13u))) * 1274126177u;
  return vec4f((h ^ (h >> vec4u(16u))) & vec4u(65535u)) / 65535.0;
}

fn vnoise(p: vec3f) -> f32 {
  let i: vec3i = vec3i(floor(p));
  var f: vec3f = fract(p);
  f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  // hash3 at the eight corners, four at a time.
  let h: vec4u = u32(i.x) * 374761393u + u32(i.y) * 668265263u + u32(i.z) * 1440662683u + vec4u(0u, 668265263u, 1440662683u, 2108927946u);
  let x: vec4f = mix(corners(h), corners(h + 374761393u), f.x);
  let y: vec2f = mix(x.xz, x.yw, f.y);
  return mix(y.x, y.y, f.z);
}

fn main_() {
  let axis: vec3f = select(mp.u_axis, -mp.u_axis, mp.u_axis.z < 0.0);
  let turn: f32 = select(1.0, -1.0, mp.u_axis.z < 0.0);
  let b: f32 = length(v_q) * 2.598;
  let w: f32 = mp.u_px * 2.598;
  let e: vec2f = v_q / max(length(v_q), 1e-5);
  let ci: f32 = max(axis.z, 0.02);
  // Where the light at this place came from on the disc: its direction from the hole, against ours (psi), then how far
  // out, its path bent by the hole's pull.
  let up: f32 = dot(e, axis.xy);
  let k: f32 = inverseSqrt(ci * ci + up * up);
  let cosPsi: f32 = -up * k;
  let s2: f32 = max(1e-5, ci * ci * k * k);
  let q: f32 = (1.0 - cosPsi) * (1.0 - cosPsi);
  let r: f32 = (sqrt(q * q + 4.0 * s2 * b * b) - q) / (2.0 * s2);
  let fw: f32 = max(fwidth(r), 1e-4);
  let inner: f32 = mp.u_disc.x;
  let outer: f32 = mp.u_disc.y;
  let on: f32 = mp.u_disc.w * clamp((r - inner) / fw + 0.5, 0.0, 1.0) * (1.0 - smoothstep(outer * 0.55, outer, r));
  var t: f32 = clamp((r - inner) / (outer - inner), 0.0, 1.0);
  // The side coming towards us hotter and brighter, the side going away redder and dimmer.
  let toward: f32 = sqrt(s2) * (e.y * axis.x - e.x * axis.y) * turn;
  let beam: f32 = clamp(pow(1.0 - 0.62 * inverseSqrt(max(r, inner) / inner) * toward, -2.2), 0.5, 1.9);
  t = clamp(t + select(0.62 * (1.0 - beam), 0.2 * (1.0 - beam), beam > 1.0), 0.0, 1.0);
  let heat: vec3f = mix(mix(mp.u_hot, mp.u_mid, smoothstep(0.0, 0.32, t)), mp.u_cool, smoothstep(0.3, 1.0, t));
  // Streaks along its orbits (rings, never wavy).
  let streak: f32 = 0.84 + 0.26 * vnoise(vec3f(0.5, r * 3.1 + mp.u_disc.z, 0.5)) * (1.0 - clamp(fw * 2.0, 0.0, 1.0));
  let disc: vec4f = vec4f(min(heat * streak * mix(0.72, 1.06, smoothstep(0.5, 1.5, beam)), vec3f(1.0)), 1.0) * on;
  // The ring of light that circled it, thin round the shadow.
  let ring: f32 = clamp((0.5 * max(0.16, w * 1.2) - abs(b - 2.66)) / w + 0.5, 0.0, 1.0) * mix(0.42, 0.85, mp.u_disc.w);
  var c: vec4f = vec4f(mix(mp.u_mid, mp.u_hot, 0.6) * ring, ring);
  let dark: f32 = clamp((2.6 - b) / w + 0.5, 0.0, 1.0);
  c = c + vec4f(0.0, 0.0, 0.0, dark) * (1.0 - c.w);
  c = disc + c * (1.0 - disc.w);
  if (c.w <= max(0.003, 0.5 * mp.u_solid)) {
    discard;
  }
  o = c * mp.u_show;
}

@fragment
fn pixels(b: Between) -> @location(0) vec4f {
  gl_FragCoord = b.at;
  v_q = b.v_q;
  main_();
  return o;
}
