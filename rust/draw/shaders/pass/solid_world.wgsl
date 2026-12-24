//! uses: bound, solids

fn solidHash_(p_in: vec3f) -> f32 {
  var p = fract(p_in * vec3f(0.1031, 0.1030, 0.0973));
  p += dot(p, p.yzx + 33.33);
  return fract((p.x + p.y) * p.z);
}
fn solidNoise_(x: vec3f) -> f32 {
  let i = floor(x);
  var f = fract(x);
  f = f * f * (3.0 - 2.0 * f);
  let a = mix(mix(solidHash_(i), solidHash_(i + vec3f(1.0, 0.0, 0.0)), f.x), mix(solidHash_(i + vec3f(0.0, 1.0, 0.0)), solidHash_(i + vec3f(1.0, 1.0, 0.0)), f.x), f.y);
  let b = mix(mix(solidHash_(i + vec3f(0.0, 0.0, 1.0)), solidHash_(i + vec3f(1.0, 0.0, 1.0)), f.x), mix(solidHash_(i + vec3f(0.0, 1.0, 1.0)), solidHash_(i + vec3f(1.0, 1.0, 1.0)), f.x), f.y);
  return mix(a, b, f.z);
}
fn solidMany_(p_in: vec3f, n: i32) -> f32 {
  var p = p_in;
  var a = 0.5;
  var s = 0.0;
  for (var i = 0; i < n; i++) {
    s += a * solidNoise_(p);
    p = p * 2.03 + 7.1;
    a *= 0.5;
  }
  return s;
}
fn solidGrid_(v: f32) -> f32 {
  let d = abs(fract(v - 0.5) - 0.5) / max(fwidth(v), 1e-5);
  return 1.0 - smoothstep(0.1, 1.1, d);
}

// A pixel of a world: its land and its seas (this world's own, off its map), its bands, its craters or its ice, a grid of its latitudes on it, night on
// its far side, its air round its edge. Its own numbers: which way each of its own axes is seen (its seed, how strong its lines are, its highest land,
// m, with them); where its sun is; how soft its corner's sides are (left and right, foot, top) and whether it has seas.
@fragment
fn pixels(in: SolidWorld) -> @location(0) vec4f {
  let s = &solidOf[in.which];
  let kind = (*s).how.z;
  let turn = mat3x3f((*s).own[1].xyz, (*s).own[2].xyz, (*s).own[3].xyz);
  let seed = (*s).own[1].w;
  let lines = (*s).own[2].w;
  let tallest = (*s).own[3].w;
  let sun = (*s).own[4].xyz;
  let fade = (*s).own[5];
  let low = (*s).low.rgb;
  let high = (*s).high.rgb;
  let r2 = dot(in.q, in.q);
  let r = sqrt(r2);
  let px = fwidth(r);
  let rim = exp(-max(r - 1.0, 0.0) * 14.0) * step(1.0, r) * smoothstep(1.3, 1.05, r);
  let n = vec3f(in.q, sqrt(max(0.0, 1.0 - r2)));
  let p = turn * n;
  let day = smoothstep(-0.12, 0.42, dot(n, sun));
  // (This world's own height there, off its map, m over its sea: read for any, so that how it changes to the next pixel is known.)
  let own = look_u_map(fr.u_toMap * p, 0.0).x;
  let edge = max(fwidth(own), 20.0);
  var v: f32;
  if (kind < 0.5) {
    let h = solidMany_(p * 2.1 + seed, 6);
    v = smoothstep(0.480, 0.490, h) * (0.45 + 1.1 * smoothstep(0.5, 0.75, h)) + 0.10;
  } else if (kind < 1.5) {
    v = 0.25 + 0.75 * solidMany_(p * 3.0 + seed, 5);
    v *= 0.75 + 0.5 * smoothstep(0.35, 0.7, solidNoise_(p * 6.0 + seed * 3.0));
  } else if (kind < 2.5) {
    let b = p.y * 7.0 + 0.55 * solidMany_(p * vec3f(1.6, 5.0, 1.6) + seed, 5);
    v = 0.12 + 0.88 * smoothstep(0.2, 0.8, solidNoise_(vec3f(b, seed, 0.5)));
  } else if (kind < 3.5) {
    v = 0.62 + 0.45 * solidMany_(p * 4.0 + seed, 5) - 0.35 * smoothstep(0.03, 0.0, abs(solidMany_(p * 2.6 + seed, 5) - 0.47));
  } else {
    // (This world; without a sea, all of it land.)
    let land = select(1.0, smoothstep(-edge, edge, own), fade.w > 0.5);
    v = land * (0.45 + 1.1 * smoothstep(0.0, 1.0, own / max(tallest, 1.0))) + 0.10;
  }
  let c = mix(low, high, clamp(v, 0.0, 1.0));
  let lon = atan2(p.x, p.z) / 6.2831853 * 12.0;
  let lat = asin(clamp(p.y, -1.0, 1.0)) / 3.14159265 * 6.0;
  let g = max(solidGrid_(lat), solidGrid_(lon) * smoothstep(0.98, 0.8, abs(p.y))) * lines;
  let o = c * (0.08 + 0.50 * day) + vec3f(0.10, 0.75, 0.95) * g * 0.26 + mix(high, vec3f(0.3, 0.85, 1.0), 0.5) * pow(1.0 - n.z, 3.0) * (0.22 + 0.34 * day);
  let ball = 1.0 - smoothstep(1.0 - px, 1.0, r);
  let glow = mix(high, vec3f(0.25, 0.8, 1.0), 0.6) * rim * 0.32 * (0.35 + 0.65 * smoothstep(-0.5, 0.6, dot(vec3f(in.q / max(r, 1e-3), 0.0), sun)));
  let aside = min(in.part.x, 1.0 - in.part.x);
  let whole = smoothstep(0.0, max(fade.x, 1e-4), aside) * smoothstep(0.0, max(fade.y, 1e-4), in.part.y) * smoothstep(0.0, max(fade.z, 1e-4), 1.0 - in.part.y);
  let lit = whole * (vec4f(o, 0.72) * ball + vec4f(glow, max(glow.g, glow.b) * 0.55) * (1.0 - ball)) * (*s).how.x;
  let formed = (*s).eye.w;
  if (formed >= 1.0) {
    return lit;
  }
  let along = clamp(0.5 - in.q.y / 2.6, 0.0, 1.0);
  let k = formed * 1.12 - along;
  let line = select(vec4f(0.0), lit * smoothstep(0.0, 0.22, k) + vec4f(0.55, 0.95, 1.0, 0.7) * exp(-max(k, 0.0) * 26.0) * (1.0 - formed * formed) * whole, k >= 0.0);
  return mix(lit * formed, line, ball);
}
