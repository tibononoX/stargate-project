// Made by rust/tools/today/mapShaders.mjs from today's glMap.ts (VS_BODY, FS_WORLD): not to be changed by hand.
struct MapWorld {
  u_quad: vec4f,
  u_lens: vec4f,
  u_depth: f32,
  u_zero: i32,
  u_px: f32,
  u_detail: f32,
  u_show: f32,
  u_frame: mat3x3f,
  u_sun: array<vec3f, 2>,
  u_light: array<vec3f, 2>,
  u_mode: i32,
  u_ground: vec3f,
  u_second: vec3f,
  u_sea: vec3f,
  u_cap: vec3f,
  u_cloud: vec3f,
  u_over: vec4f,
  u_grain: vec4f,
  u_craters: f32,
  u_air: vec4f,
  u_bands: i32,
  u_band: array<vec4f, 14>,
  u_spot: vec4f,
  u_spotColor: vec3f,
  u_ringlets: i32,
  u_ringlet: array<vec4f, 8>,
  u_ringColor: vec3f,
  u_pole: vec3f,
  u_shadow: vec4f,
  u_mapped: f32,
  u_cubed: f32,
  u_solidOnly: f32,
  u_groundFrame: mat3x3f,
}
@group(0) @binding(0) var<uniform> mp: MapWorld;
struct Between {
  @builtin(position) at: vec4f,
  @location(0) v_q: vec2f,
}
var<private> gl_FragCoord: vec4f;
fn look_u_map(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(earth, wraps, p, lod); }
@group(1) @binding(2) var earth: texture_2d<f32>;
@group(1) @binding(3) var wraps: sampler;
fn lookHere_u_cube(p: vec3f) -> vec4f { return textureSampleLevel(cube, read, p, 0.0); }
@group(1) @binding(0) var cube: texture_cube<f32>;
@group(1) @binding(1) var read: sampler;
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

// Four octaves: a mean of 0.5, spread by 0.123 (overOf's figures).
fn fbm(p_in: vec3f) -> f32 {
  var p = p_in;
  var sum: f32 = 0.0;
  var a: f32 = 0.5;
  for (var k: i32 = 0; k < 4 + mp.u_zero; k++) {
    sum += a * vnoise(p);
    p = p * 2.03 + 17.3;
    a *= 0.5;
  }
  return sum / 0.9375;
}

fn over(top: vec4f, under: vec4f) -> vec4f {
  return top + under * (1.0 - top.w);
}

fn inside(d: f32, w: f32) -> f32 {
  return clamp(d / max(w, 1e-5) + 0.5, 0.0, 1.0);
}

// How much of a light at L reaches the point n of it: hardly any in its planet's shadow (in its own proportions).
fn unshaded(n: vec3f, L: vec3f) -> f32 {
  if (mp.u_shadow.w <= 0.0) {
    return 1.0;
  }
  let c: vec3f = mp.u_shadow.xyz - n;
  let b: f32 = dot(c, L);
  if (b <= 0.0) {
    return 1.0;
  }
  return mix(0.16, 1.0, smoothstep(mp.u_shadow.w * 0.985, mp.u_shadow.w * 1.015 + 0.2, sqrt(max(0.0, dot(c, c) - b * b))));
}

// The rings rho radii out (w: a pixel there): how dense, how bright; one finer than a pixel as much fainter.
fn ringAt(rho: f32, w: f32) -> vec2f {
  var r: vec2f = vec2f(0.0);
  for (var i: i32 = 0; i < mp.u_ringlets; i++) {
    let k: vec4f = mp.u_ringlet[i];
    let a: f32 = k.z * inside(min(rho - k.x, k.y - rho), w) * min(1.0, (k.y - k.x) / w);
    r = select(r, vec2f(a, k.w), a > r.x);
  }
  return r;
}

fn ground(s: vec3f, w: f32, molten: ptr<function, f32>) -> vec3f {
  let id: f32 = mp.u_grain.w;
  // Its patches, what is molten, its sea and its clouds: in one loop, the noise compiled once for the four.
  var f: vec4f = vec4f(0.0);
  for (var k: i32 = 0; k < 4 + mp.u_zero; k++) {
    if ((k == 1 && mp.u_over.w >= 1.0) || (k == 2 && mp.u_over.y <= 0.0) || (k == 3 && mp.u_over.z >= 1.0)) {
      continue;
    }
    let p: vec3f = select(select(select(vec3f(s.xy * 1.5, s.z * 4.4) + id * vec3f(0.29, 0.11, 0.47), s * 1.35 + id * vec3f(0.41, 0.23, 0.19), k == 2), s * 3.4 + id * 0.37, k == 1), s * mp.u_grain.x + id * vec3f(0.17, 0.31, 0.53), k == 0);
    f += fbm(p) * vec4f((vec4i(k) == vec4i(0, 1, 2, 3)));
  }
  let n: f32 = f.x;
  let e: f32 = max(w * mp.u_grain.x * 0.8, 0.004);
  var c: vec3f = mix(mp.u_ground, mp.u_second, mp.u_detail * smoothstep(mp.u_over.x - e, mp.u_over.x + e, n));
  if (mp.u_craters > 0.0) {
    // A few craters, each its own size: a darker floor, its rim a thin paler line.
    for (var k: i32 = 0; k < 11 + mp.u_zero; k++) {
      let h: vec3i = vec3i(k * 7, i32(id), 3);
      let z: f32 = hash3(h) * 2.0 - 1.0;
      let a: f32 = hash3(h + vec3i(1, 0, 0)) * 6.2831853;
      let size: f32 = hash3(h + vec3i(2, 0, 0));
      let rad: f32 = 0.05 + 0.21 * size * size;
      let x: f32 = length(s - vec3f(sqrt(1.0 - z * z) * vec2f(cos(a), sin(a)), z));
      let k2: f32 = mp.u_craters * mp.u_detail;
      c *= 1.0 - 0.17 * k2 * inside(rad - x, w);
      c = mix(c, c * 1.16 + 0.03, 0.8 * k2 * inside(0.012 + 0.05 * rad - abs(x - rad), w));
    }
  }
  *molten = select(0.0, smoothstep(mp.u_over.w - 0.02, mp.u_over.w + 0.02, f.y), mp.u_over.w < 1.0);
  if (mp.u_over.y > 0.0) {
    let sea: f32 = 1.0 - smoothstep(mp.u_over.y - e, mp.u_over.y + e, f.z);
    c = mix(c, mp.u_sea, sea);
    *molten *= 1.0 - sea;
  }
  if (mp.u_mapped > -5.0) {
    // Earth: its own land, its coasts broken up a little.
    var j: vec3f = vec3f(-0.5);
    for (var k: i32 = 0; k < 3 + mp.u_zero; k++) {
      j += vnoise(s * 11.0 + select(select(15.1, 7.7, k == 1), 0.0, k == 0)) * vec3f((vec3i(k) == vec3i(0, 1, 2)));
    }
    j = normalize(s + 0.05 * j);
    let m: vec3f = look_u_map(vec2f(atan2(j.y, j.x) / 6.2831853 + 0.5 + mp.u_mapped, asin(clamp(j.z, -1.0, 1.0)) / 3.14159265 + 0.5), 0.0).xyz;
    let cut: vec3f = smoothstep(vec3f(0.5 - 12.0 * w), vec3f(0.5 + 12.0 * w), m);
    c = mix(mp.u_sea, mix(mix(mp.u_ground, mp.u_second, cut.y), mp.u_cap, cut.z), cut.x);
  }
  // A gate's world: its real ground (ground.ts), its caps and its clouds its own (over its own look while it fades in).
  if (mp.u_cubed >= 1.0) {
    return lookHere_u_cube(mp.u_groundFrame * s).xyz;
  }
  let lat: f32 = s.z + 0.07 * (n - 0.5);
  c = mix(c, mp.u_cap, max(inside(lat - mp.u_grain.y, w), inside(-lat - mp.u_grain.z, w)));
  if (mp.u_over.z < 1.0) {
    // Clouds in streaks along its turn.
    c = mix(c, mp.u_cloud, 0.92 * smoothstep(mp.u_over.z - e * 2.0, mp.u_over.z + e * 2.0, f.w));
  }
  var t1_: vec3f;
  if (mp.u_cubed > 0.0) {
    t1_ = mix(c, lookHere_u_cube(mp.u_groundFrame * s).xyz, mp.u_cubed);
  } else {
    t1_ = c;
  }
  return t1_;
}

fn main_() {
  let len: f32 = length(v_q);
  if (mp.u_solidOnly > 0.5) {
    if (len > 1.0) {
      discard;
    }
    o = vec4f(0.0);
    return;
  }
  let cover: f32 = inside(1.0 - len, mp.u_px);
  let p: vec2f = v_q * min(1.0, 0.9995 / max(len, 1e-4));
  let z: f32 = sqrt(max(1e-4, 1.0 - dot(p, p)));
  let n: vec3f = vec3f(p, z);
  let s: vec3f = mp.u_frame * n;
  // (Their change from pixel to pixel taken here, outside any branch.)
  let fwLat: f32 = max(fwidth(s.z), 1e-5);
  let sp: vec2f = vec2f(atan2(s.y, s.x) * sqrt(max(0.0, 1.0 - s.z * s.z)), s.z - mp.u_spot.x) / max(mp.u_spot.zy, vec2f(1e-3));
  let spot: f32 = dot(sp, sp) - 1.0;
  let fwSpot: f32 = min(fwidth(spot), 4.0);
  let nz: f32 = select(mp.u_pole.z, select(0.03, -0.03, mp.u_pole.z < 0.0), abs(mp.u_pole.z) < 0.03);
  let q: vec3f = vec3f(v_q, -dot(v_q, mp.u_pole.xy) / nz);
  let rho: f32 = length(q);
  let fwRho: f32 = fwidth(rho);
  // Where the light that reaches here crossed the rings' plane.
  let crossing: vec2f = -vec2f(dot(n, mp.u_pole)) / vec2f(select(dot(mp.u_sun[0], mp.u_pole), 0.02, abs(dot(mp.u_sun[0], mp.u_pole)) < 0.02), select(dot(mp.u_sun[1], mp.u_pole), 0.02, abs(dot(mp.u_sun[1], mp.u_pole)) < 0.02));
  let shade: vec2f = vec2f(length(n + mp.u_sun[0] * crossing.x), length(n + mp.u_sun[1] * crossing.y));
  let fwShade: vec2f = clamp(fwidth(shade), vec2f(0.004), vec2f(1.0));
  var body: vec4f = vec4f(0.0);
  var lit: vec3f = vec3f(0.0);
  if (cover > 0.0) {
    var face: vec3f = mp.u_ground;
    var molten: f32 = 0.0;
    if (mp.u_mode == 0) {
      face = ground(s, mp.u_px / max(z, 0.2), &molten);
    } else if (mp.u_mode == 1) {
      for (var i: i32 = 0; i < mp.u_bands; i++) {
        face = mix(face, mp.u_band[i].xyz, inside(s.z - mp.u_band[i].w, fwLat));
      }
      face = mix(face, mp.u_spotColor, 0.9 * mp.u_spot.w * inside(-spot, fwSpot));
    } else {
      face = mix(mp.u_ground, mp.u_second, 0.8 * mp.u_detail * smoothstep(0.46, 0.54, vnoise(vec3f(0.5, s.z * 3.2 + mp.u_grain.w, 0.5))));
    }
    for (var i: i32 = 0; i < 2; i++) {
      let d: f32 = dot(n, mp.u_sun[i]);
      var day: f32 = smoothstep(-0.04, 0.1, d) * (0.76 + 0.24 * max(d, 0.0));
      // The rings' shadow across it.
      if (mp.u_ringlets > 0 && day > 0.0 && crossing[i] > 0.0) {
        day *= 1.0 - 0.72 * ringAt(shade[i], fwShade[i]).x;
      }
      lit += mp.u_light[i] * day * unshaded(n, mp.u_sun[i]);
    }
    let bright: f32 = max(lit.x, max(lit.y, lit.z));
    // Its night side: dark, never lost against the sky, a cold grey of its own tone.
    var c: vec3f = face * lit + (face * 0.1 + vec3f(0.032, 0.038, 0.058)) * (1.0 - min(bright, 1.0));
    c += vec3f(1.0, 0.36, 0.08) * molten * (1.0 - 0.75 * min(bright, 1.0)) * 0.9;
    if (mp.u_mode > 0) {
      c *= mix(0.7, 1.0, pow(z, 0.5));
    }
    c = mix(c, mp.u_air.xyz * min(lit, vec3f(1.0)), select(0.0, 0.6 * pow(1.0 - z, 2.6), mp.u_air.w > 0.0));
    body = vec4f(c, 1.0) * cover;
  }
  if (mp.u_air.w > 0.0 && cover < 1.0) {
    // The air over its edge, where its star lights it.
    let m: vec3f = vec3f(v_q / max(len, 1e-4), 0.0);
    var a: vec3f = vec3f(0.0);
    for (var i: i32 = 0; i < 2; i++) {
      a += mp.u_light[i] * smoothstep(-0.25, 0.45, dot(m, mp.u_sun[i])) * unshaded(m, mp.u_sun[i]);
    }
    let g: f32 = exp(-max(0.0, len - 1.0) / mp.u_air.w) * smoothstep(6.0, 3.0, (len - 1.0) / mp.u_air.w) * (1.0 - cover);
    body += vec4f(mp.u_air.xyz * a * 0.8 * g, 0.5 * g * max(a.x, max(a.y, a.z)));
  }
  var c: vec4f = body;
  if (mp.u_ringlets > 0) {
    let ring: vec2f = ringAt(rho, max(fwRho, 1e-4));
    var l: vec3f = vec3f(0.0);
    for (var i: i32 = 0; i < 2; i++) {
      // Lit but where its planet's shadow lies on them.
      let b: f32 = dot(q, mp.u_sun[i]);
      l += mp.u_light[i] * select(1.0, smoothstep(0.97, 1.03, length(q - mp.u_sun[i] * b)), b < 0.0);
    }
    let r: vec4f = vec4f(mp.u_ringColor * ring.y * (0.06 + 0.94 * min(l, vec3f(1.0))), 1.0) * ring.x;
    let near: bool = len > 1.0 || q.z > z;
    var t1_: vec4f;
    if (near) {
      t1_ = over(r, body);
    } else {
      t1_ = over(body, r);
    }
    c = t1_;
  }
  if (c.w <= 0.003 && max(c.x, max(c.y, c.z)) <= 0.003) {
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
