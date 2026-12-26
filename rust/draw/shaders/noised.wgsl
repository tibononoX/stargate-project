// A noise in the round, the same whichever way a face stands: the cast metal's grain (metal.wgsl), what lies on it (worn.wgsl), what the years did (foot.wgsl).

fn metalHash_(p: vec3f) -> f32 {
  var q: vec3f = fract(p * vec3f(0.1031, 0.1030, 0.0973));
  q += dot(q, q.yxz + 33.33);
  return fract((q.x + q.y) * q.z);
}
// A noise, 0 to 1 (w), and how it slopes (xyz).
fn metalNoise_(p: vec3f) -> vec4f {
  let i: vec3f = floor(p);
  let f: vec3f = fract(p);
  let u: vec3f = f * f * (3.0 - 2.0 * f);
  let d: vec3f = 6.0 * f * (1.0 - f);
  let a: f32 = metalHash_(i);
  let b: f32 = metalHash_(i + vec3f(1.0, 0.0, 0.0));
  let c: f32 = metalHash_(i + vec3f(0.0, 1.0, 0.0));
  let e: f32 = metalHash_(i + vec3f(1.0, 1.0, 0.0));
  let g: f32 = metalHash_(i + vec3f(0.0, 0.0, 1.0));
  let h: f32 = metalHash_(i + vec3f(1.0, 0.0, 1.0));
  let j: f32 = metalHash_(i + vec3f(0.0, 1.0, 1.0));
  let k: f32 = metalHash_(i + vec3f(1.0, 1.0, 1.0));
  let x0: f32 = mix(a, b, u.x);
  let x1: f32 = mix(c, e, u.x);
  let x2: f32 = mix(g, h, u.x);
  let x3: f32 = mix(j, k, u.x);
  let y0: f32 = mix(x0, x1, u.y);
  let y1: f32 = mix(x2, x3, u.y);
  let widthways_: f32 = mix(mix(b - a, e - c, u.y), mix(h - g, k - j, u.y), u.z);
  let up: f32 = mix(x1 - x0, x3 - x2, u.z);
  return vec4f(d * vec3f(widthways_, up, y1 - y0), mix(y0, y1, u.z));
}

// Another for what lies on the metal, softer: each corner a slope of its own, not a height. (Heights were squares up close: the DHD's sand was a camouflage. And
// its corners by whole numbers: told in decimals, a card adds one before it multiplies or after, and a straight seam ran across the moss at nought; 2026-12-26.)
fn roundWay_(p: vec3i) -> vec3f {
  let q: vec3u = vec3u(p) * vec3u(1597334677u, 3812015801u, 2798796415u);
  var h: u32 = q.x ^ q.y ^ q.z;
  h = (h ^ (h >> 15u)) * 2654435769u;
  h = (h ^ (h >> 13u)) * 3266489917u;
  h = h ^ (h >> 16u);
  return vec3f(vec3u(h, h >> 10u, h >> 20u) & vec3u(1023u)) / 511.5 - 1.0;
}
// 0 to 1 about 0.5 (w), and how it slopes (xyz).
fn roundNoise_(p: vec3f) -> vec4f {
  let i: vec3i = vec3i(floor(p));
  let f: vec3f = fract(p);
  let u: vec3f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let d: vec3f = 30.0 * f * f * (f * (f - 2.0) + 1.0);
  let ga: vec3f = roundWay_(i);
  let gb: vec3f = roundWay_(i + vec3i(1, 0, 0));
  let gc: vec3f = roundWay_(i + vec3i(0, 1, 0));
  let gd: vec3f = roundWay_(i + vec3i(1, 1, 0));
  let ge: vec3f = roundWay_(i + vec3i(0, 0, 1));
  let gf: vec3f = roundWay_(i + vec3i(1, 0, 1));
  let gg: vec3f = roundWay_(i + vec3i(0, 1, 1));
  let gh: vec3f = roundWay_(i + vec3i(1, 1, 1));
  let near_: vec4f = vec4f(dot(ga, f), dot(gb, f - vec3f(1.0, 0.0, 0.0)), dot(gc, f - vec3f(0.0, 1.0, 0.0)), dot(gd, f - vec3f(1.0, 1.0, 0.0)));
  let far_: vec4f = vec4f(dot(ge, f - vec3f(0.0, 0.0, 1.0)), dot(gf, f - vec3f(1.0, 0.0, 1.0)), dot(gg, f - vec3f(0.0, 1.0, 1.0)), dot(gh, f - vec3f(1.0, 1.0, 1.0)));
  let both: vec4f = mix(near_, far_, u.z);
  let rows: vec2f = mix(both.xz, both.yw, u.x);
  let way: vec3f = mix(mix(mix(ga, gb, u.x), mix(gc, gd, u.x), u.y), mix(mix(ge, gf, u.x), mix(gg, gh, u.x), u.y), u.z)
    + d * vec3f(mix(both.y - both.x, both.w - both.z, u.y), rows.y - rows.x, mix(mix(far_.x - near_.x, far_.y - near_.y, u.x), mix(far_.z - near_.z, far_.w - near_.w, u.x), u.y));
  return vec4f(0.75 * way, clamp(0.5 + 0.75 * mix(rows.x, rows.y, u.y), 0.0, 1.0));
}

// A turn that lays no axis along another: each size of a noise by it once more than the one before, or their grids show together. `noiseBack_`: back.
fn noiseTurned_(p: vec3f) -> vec3f {
  return vec3f(0.8 * p.x + 0.6 * p.y, 0.64 * p.y - 0.48 * p.x + 0.6 * p.z, 0.36 * p.x - 0.48 * p.y + 0.8 * p.z);
}
fn noiseBack_(p: vec3f) -> vec3f {
  return vec3f(0.8 * p.x - 0.48 * p.y + 0.36 * p.z, 0.6 * p.x + 0.64 * p.y - 0.48 * p.z, 0.6 * p.y + 0.8 * p.z);
}

// That noise so many to the metre, 0 to 1, spread to about what footAt gives. (footAt is for what stands up: on a face turned to the sky it is two sets of
// streaks across each other, a weave on the DHD's dish; the owner, 2026-12-26: "the weathering looks patterny".)
fn roundAt_(at: vec3f, size: f32) -> f32 {
  return roundNoise_(noiseTurned_(at * size + 0.37 * size)).w;
}
