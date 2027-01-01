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
// The same for the four corners of a cell's nearer face (`z` its own) or its farther one, side by side in x, then in y: each corner's three numbers, a row of each. (One by one, eight corners multiplied the
// same six numbers twenty-four times: of what a ship's wear costs, most was that; 2027-01-01.)
struct FourWays_ {
  x: vec4f,
  y: vec4f,
  z: vec4f,
}
fn fourWays_(i: vec3i) -> FourWays_ {
  let q: vec3u = vec3u(i) * vec3u(1597334677u, 3812015801u, 2798796415u);
  let r: vec2u = q.xy + vec2u(1597334677u, 3812015801u);
  var h: vec4u = vec4u(q.x ^ q.y, r.x ^ q.y, q.x ^ r.y, r.x ^ r.y) ^ vec4u(q.z);
  h = (h ^ (h >> vec4u(15u))) * 2654435769u;
  h = (h ^ (h >> vec4u(13u))) * 3266489917u;
  h = h ^ (h >> vec4u(16u));
  let all: vec4u = vec4u(1023u);
  return FourWays_(vec4f(h & all) / 511.5 - 1.0, vec4f((h >> vec4u(10u)) & all) / 511.5 - 1.0, vec4f((h >> vec4u(20u)) & all) / 511.5 - 1.0);
}
// 0 to 1 about 0.5 (w), and how it slopes (xyz).
fn roundNoise_(p: vec3f) -> vec4f {
  let i: vec3i = vec3i(floor(p));
  let f: vec3f = fract(p);
  let u: vec3f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let d: vec3f = 30.0 * f * f * (f * (f - 2.0) + 1.0);
  let a: FourWays_ = fourWays_(i);
  let b: FourWays_ = fourWays_(i + vec3i(0, 0, 1));
  let fx: vec4f = vec4f(f.x, f.x - 1.0, f.x, f.x - 1.0);
  let fy: vec4f = vec4f(f.y, f.y, f.y - 1.0, f.y - 1.0);
  let near_: vec4f = a.x * fx + a.y * fy + a.z * f.z;
  let far_: vec4f = b.x * fx + b.y * fy + b.z * (f.z - 1.0);
  let both: vec4f = mix(near_, far_, u.z);
  // (What each corner of the face weighs.)
  let w: vec4f = vec4f((1.0 - u.x) * (1.0 - u.y), u.x * (1.0 - u.y), (1.0 - u.x) * u.y, u.x * u.y);
  let way: vec3f = vec3f(dot(mix(a.x, b.x, u.z), w), dot(mix(a.y, b.y, u.z), w), dot(mix(a.z, b.z, u.z), w))
    + d * vec3f(mix(both.y - both.x, both.w - both.z, u.y), mix(both.z - both.x, both.w - both.y, u.x), dot(far_ - near_, w));
  return vec4f(0.75 * way, clamp(0.5 + 0.75 * dot(both, w), 0.0, 1.0));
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
