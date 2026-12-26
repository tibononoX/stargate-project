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
  return metalNoise_(noiseTurned_(at * size + 0.37 * size)).w;
}
