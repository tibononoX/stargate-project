// A black hole of the star system map: today's (glMap.ts FS_HOLE), taken over by hand for the path its light truly takes (../bent.wgsl, put before this text): its disc's far
// side is seen over the hole and once more under it, each where it is met. Its corners: made/hole_corners.wgsl.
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

fn holeEight_(h_in: vec4u) -> vec4f {
  var h = h_in;
  h = (h ^ (h >> vec4u(13u))) * 1274126177u;
  return vec4f((h ^ (h >> vec4u(16u))) & vec4u(65535u)) / 65535.0;
}

fn holeStreaks_(p: vec3f) -> f32 {
  let i: vec3i = vec3i(floor(p));
  var f: vec3f = fract(p);
  f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  // hash3 at the eight corners, four at a time.
  let h: vec4u = u32(i.x) * 374761393u + u32(i.y) * 668265263u + u32(i.z) * 1440662683u + vec4u(0u, 668265263u, 1440662683u, 2108927946u);
  let x: vec4f = mix(holeEight_(h), holeEight_(h + 374761393u), f.x);
  let y: vec2f = mix(x.xz, x.yw, f.y);
  return mix(y.x, y.y, f.z);
}

// Its disc's light so far out, that way round it (`to_`), leaving it that way back (`v`): how opaque too. `fw`: how much of the way out a pixel takes.
fn discAt_(r: f32, to_: vec3f, v: vec3f, fw: f32) -> vec4f {
  let inner = mp.u_disc.x;
  let outer = mp.u_disc.y;
  if (r <= 0.0) { return vec4f(0.0); }
  let on = mp.u_disc.w * clamp((r - inner) / fw + 0.5, 0.0, 1.0) * (1.0 - smoothstep(outer * 0.55, outer, r));
  var t = clamp((r - inner) / (outer - inner), 0.0, 1.0);
  // The side coming towards us hotter and brighter, the side going away redder and dimmer.
  let toward = -dot(cross(mp.u_axis, to_), v);
  let beam = clamp(pow(1.0 - 0.62 * inverseSqrt(max(r, inner) / inner) * toward, -2.2), 0.5, 1.9);
  t = clamp(t + select(0.62 * (1.0 - beam), 0.2 * (1.0 - beam), beam > 1.0), 0.0, 1.0);
  let heat = mix(mix(mp.u_hot, mp.u_mid, smoothstep(0.0, 0.32, t)), mp.u_cool, smoothstep(0.3, 1.0, t));
  // Streaks along its orbits (rings, never wavy).
  let streak = 0.84 + 0.26 * holeStreaks_(vec3f(0.5, r * 3.1 + mp.u_disc.z, 0.5)) * (1.0 - clamp(fw * 2.0, 0.0, 1.0));
  return vec4f(min(heat * streak * mix(0.72, 1.06, smoothstep(0.5, 1.5, beam)), vec3f(1.0)), 1.0) * on;
}

fn main_() {
  let b = max(length(v_q) * 2.598, 1e-4);
  let w = mp.u_px * 2.598;
  let side = vec3f(v_q / max(length(v_q), 1e-5), 0.0);
  // (From far away: the look comes in level, `b` beside the hole; the disc's plane met where it stands square to its axis.)
  var cut = atan2(-mp.u_axis.z, dot(side, mp.u_axis));
  if (cut < 0.0) { cut += 3.1415927; }
  let went = holePath_(0.0, 1.0 / b, cut);
  let to_ = vec3f(0.0, 0.0, cos(cut)) + side * sin(cut);
  let on_ = side * cos(cut) - vec3f(0.0, 0.0, sin(cut));
  let fw = max(fwidth(went.first.x), 1e-4);
  let fw2 = max(fwidth(went.second.x), 1e-4);
  let disc = discAt_(went.first.x, to_, normalize(on_ - to_ * (went.first.y * went.first.x)), fw);
  let under = discAt_(went.second.x, -to_, normalize(to_ * (went.second.y * went.second.x) - on_), fw2);
  // The ring of light that circled it, thin round the shadow; round one with no disc, what light of the stars passes it.
  let ring = select(clamp((0.5 * max(0.16, w * 1.2) - abs(b - 2.66)) / w + 0.5, 0.0, 1.0) * 0.42, holeRing_(b, w, cut, mp.u_disc.y).x, mp.u_disc.w > 0.5);
  var c = vec4f(mix(mp.u_mid, mp.u_hot, 0.6) * ring, ring);
  let dark = clamp((2.6 - b) / w + 0.5, 0.0, 1.0);
  c = c + vec4f(0.0, 0.0, 0.0, dark) * (1.0 - c.w);
  c = under + c * (1.0 - under.w);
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
