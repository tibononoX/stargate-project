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
var<private> gl_FragCoord: vec4f;

var<private> v_q: vec2f;

var<private> o: vec4f;

fn hash3(p: vec3i) -> f32 {
  var h: u32 = u32(p.x) * 374761393u + u32(p.y) * 668265263u + u32(p.z) * 1440662683u;
  h = (h ^ (h >> 13u)) * 1274126177u;
  return f32((h ^ (h >> 16u)) & 65535u) / 65535.0;
}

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

fn grain(p: vec2f) -> f32 {
  return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715)))) - 0.5;
}

// Soft round patches: three noises turned apart, so no grid shows.
fn cells(s: vec3f) -> f32 {
  let a: vec3f = mat3x3f(0.36, 0.48, -0.8, -0.8, 0.6, 0.0, 0.48, 0.64, 0.6) * s;
  let b: vec3f = mat3x3f(0.6, 0.0, 0.8, 0.48, 0.8, -0.36, -0.64, 0.6, 0.48) * s;
  var sum: f32 = 0.0;
  for (var k: i32 = 0; k < 3 + mp.u_zero; k++) {
    sum += vnoise(select(select((a + b) * 1.9 - mp.u_face.w, b * 3.1 + mp.u_face.w * 1.7, k == 1), a * 2.6 + mp.u_face.w, k == 0));
  }
  return sum / 3.0;
}

fn main_() {
  let len: f32 = length(v_q);
  let cover: f32 = clamp((1.0 - len) / mp.u_px + 0.5, 0.0, 1.0);
  var face: vec3f = vec3f(0.0);
  if (cover > 0.0) {
    let p: vec2f = v_q * min(1.0, 0.999 / max(len, 1e-4));
    let s: vec3f = mp.u_frame * vec3f(p, sqrt(1.0 - dot(p, p)));
    face = mix(mp.u_core, mp.u_limb, pow(min(len, 1.0), 3.0));
    let e: f32 = 0.012 + mp.u_px * 2.0;
    // A swollen star's great cells, a brown dwarf's straight bands: one tone over another.
    if (mp.u_face.y > 0.0) {
      face = mix(face, mix(mp.u_core, vec3f(1.0, 0.94, 0.8), 0.4), mp.u_face.y * mp.u_detail * smoothstep(0.4, 0.66, cells(s)));
    }
    if (mp.u_face.z > 0.0) {
      face = mix(face, mp.u_core * 1.25 + 0.04, mp.u_detail * 0.7 * smoothstep(0.5 - e, 0.5 + e, vnoise(vec3f(0.5, s.z * 4.5 + mp.u_face.w, 0.5))));
    }
    // A cool star's spots, in pairs along its turn on both sides of its equator, each darker in its heart: the stormier it
    // is, the more there are, the bigger and the nearer its poles.
    if (mp.u_face.x > 0.0) {
      let w: f32 = mp.u_px / max(sqrt(1.0 - dot(p, p)), 0.25);
      var dark: f32 = 0.0;
      for (var k: i32 = 0; k < 14 + mp.u_zero; k++) {
        let h: vec3i = vec3i((k / 2) * 5, i32(mp.u_face.w), 11);
        if (hash3(h) > 0.18 + 0.82 * mp.u_face.x) {
          continue;
        }
        let second: f32 = f32(k & 1);
        var a: f32 = hash3(h + vec3i(1, 0, 0)) * 6.2831853;
        var z: f32 = (0.1 + (0.32 + 0.5 * mp.u_face.x) * hash3(h + vec3i(2, 0, 0))) * select(1.0, -1.0, hash3(h + vec3i(3, 0, 0)) < 0.5);
        let rad: f32 = (0.026 + 0.085 * mp.u_face.x) * (0.55 + 0.9 * hash3(h + vec3i(4, 0, 0))) * (1.0 - 0.38 * second);
        z *= 1.0 + 0.14 * second;
        a += second * (2.1 * rad + 0.05) / sqrt(1.0 - z * z);
        var x: f32 = length(s - vec3f(sqrt(1.0 - z * z) * vec2f(cos(a), sin(a)), z));
        x += rad * 0.5 * (vnoise(s * 0.9 / rad + f32(k)) - 0.5);
        dark = max(dark, 0.42 * clamp((rad - x) / w + 0.5, 0.0, 1.0) + 0.43 * clamp((rad * 0.5 - x) / w + 0.5, 0.0, 1.0));
      }
      face = mix(face, mp.u_limb * vec3f(0.62, 0.47, 0.42), dark * mp.u_detail);
    }
  }
  var x: f32 = max(0.0, len - 1.0);
  let fade: f32 = 1.0 - clamp(x / mp.u_reach, 0.0, 1.0);
  let g: f32 = mp.u_glow.w * (0.6 * exp(-x / 0.14) + 0.4 * exp(-x / (0.34 * mp.u_reach))) * fade * fade;
  var light: vec3f = mp.u_glow.xyz * g * (1.0 - cover);
  light += light * grain(gl_FragCoord.xy) * 0.04 + step(0.002, g) * grain(gl_FragCoord.xy) / 255.0;
  if (cover <= 0.0 && g <= 0.0) {
    discard;
  }
  o = vec4f(face * cover + max(light, vec3f(0.0)), cover) * mp.u_show;
}

@fragment
fn pixels(b: Between) -> @location(0) vec4f {
  gl_FragCoord = b.at;
  v_q = b.v_q;
  main_();
  return o;
}
