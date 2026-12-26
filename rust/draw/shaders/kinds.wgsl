//! uses: bound, suns_told

// What each kind of star has on its face beside its edge and its spots (world/src/sky/looks.rs), by the numbers it is told of it: `shape.w` says which.
const PLAIN_: i32 = 0;
const CELLS_: i32 = 1;
const BANDS_: i32 = 2;
const POLES_: i32 = 3;
const DEAD_: i32 = 4;
const HOLE_DISC_: i32 = 5;
const HOLE_: i32 = 6;
const HOLE_BARE_: i32 = 7;

// A share of a turn, 0 to 1, cut in `n`, a number each, and what goes softly from one to the next.
fn sunNumber_(i: u32, which: u32) -> f32 {
  var h: u32 = (i * 374761393u) ^ (which * 668265263u);
  h = (h ^ (h >> 13u)) * 1274126177u;
  return f32((h ^ (h >> 16u)) & 65535u) / 65535.0;
}
fn sunRound_(x: f32, n: u32, which: u32) -> f32 {
  let at = x * f32(n);
  let i = u32(at);
  return mix(sunNumber_(i % n, which), sunNumber_((i + 1u) % n, which), smoothstep(0.0, 1.0, at - f32(i)));
}

// Soft patches, as the star map lays them on the same star (map/star.wgsl): three noises turned apart, so that no grid shows; and one along a line.
fn sunCorners_(h_in: vec4u) -> vec4f {
  let h = (h_in ^ (h_in >> vec4u(13u))) * 1274126177u;
  return vec4f((h ^ (h >> vec4u(16u))) & vec4u(65535u)) / 65535.0;
}
fn sunSoft_(p: vec3f) -> f32 {
  let i = vec3i(floor(p));
  var f = fract(p);
  f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let h = u32(i.x) * 374761393u + u32(i.y) * 668265263u + u32(i.z) * 1440662683u + vec4u(0u, 668265263u, 1440662683u, 2108927946u);
  let x = mix(sunCorners_(h), sunCorners_(h + 374761393u), f.x);
  let y = mix(x.xz, x.yw, f.y);
  return mix(y.x, y.y, f.z);
}
// The same with no grid in it, about 0, as strong: slopes in the place of heights, no straight side.
fn sunSlopes_(h_in: vec4u, x: vec4f, y: vec4f, z: vec4f) -> vec4f {
  var h = (h_in ^ (h_in >> vec4u(13u))) * 1274126177u;
  h = (h ^ (h >> vec4u(16u))) & vec4u(15u);
  let u = select(y, x, h < vec4u(8u));
  let v = select(select(z, x, (h | vec4u(2u)) == vec4u(14u)), y, h < vec4u(4u));
  return select(u, -u, (h & vec4u(1u)) == vec4u(1u)) + select(v, -v, (h & vec4u(2u)) == vec4u(2u));
}
fn sunStirs_(p: vec3f) -> f32 { return sunStirsAt_(vec3i(floor(p)), fract(p)); }
fn sunStirsAt_(i: vec3i, g: vec3f) -> f32 {
  let f = g * g * g * (g * (g * 6.0 - 15.0) + 10.0);
  let h = u32(i.x) * 374761393u + u32(i.y) * 668265263u + u32(i.z) * 1440662683u + vec4u(0u, 668265263u, 1440662683u, 2108927946u);
  let ys = vec4f(g.y, g.y - 1.0, g.y, g.y - 1.0);
  let zs = vec4f(g.z, g.z, g.z - 1.0, g.z - 1.0);
  let x = mix(sunSlopes_(h, vec4f(g.x), ys, zs), sunSlopes_(h + 374761393u, vec4f(g.x - 1.0), ys, zs), f.x);
  let y = mix(x.xz, x.yw, f.y);
  return 0.62 * mix(y.x, y.y, f.z);
}
// A way turned, to lay one size of a noise askew to the last.
const ASKEW_: mat3x3f = mat3x3f(0.36, 0.48, -0.8, -0.8, 0.6, 0.0, 0.48, 0.64, 0.6);
fn sunPatches_(s: vec3f, own: f32) -> f32 {
  let a = mat3x3f(0.36, 0.48, -0.8, -0.8, 0.6, 0.0, 0.48, 0.64, 0.6) * s;
  let b = mat3x3f(0.6, 0.0, 0.8, 0.48, 0.8, -0.36, -0.64, 0.6, 0.48) * s;
  return (sunSoft_(a * 2.6 + own) + sunSoft_(b * 3.1 + own * 1.7) + sunSoft_((a + b) * 1.9 - own)) / 3.0;
}

// A neutron star's own pull bends its light, so that one sees round its edge: the way out of its ground truly seen where a round ball's would be `n`, so squarely (Beloborodov's
// sum: `shape.z` is one over what its pull leaves). `t`: the look's way.
fn sunBent_(k: i32, n: vec3f, t: vec3f, mu: f32) -> vec3f {
  let c = 1.0 - (1.0 - mu) * suns_.sun[k].shape.z;
  let beside = n + t * mu;
  return beside * (sqrt(max(1.0 - c * c, 0.0)) / max(length(beside), 1e-6)) - t * c;
}

// Its light there beside its mean, by its two tones: `n` the way out of it, as on a round ball; `fine` a pixel's width, in its radii.
fn sunTones_(k: i32, n: vec3f, fine: f32) -> vec3f {
  let kind = i32(suns_.sun[k].shape.w);
  if (kind < CELLS_ || kind > DEAD_) { return vec3f(1.0); }
  let north = suns_.sun[k].north.xyz;
  let prime = suns_.sun[k].prime.xyz;
  let own = suns_.sun[k].prime.w;
  let z = dot(n, north);
  var m = 0.0;
  // (Shown once a patch of it is some pixels wide.)
  var shows = 1.0 - smoothstep(0.12, 0.3, fine);
  if (kind == CELLS_) {
    if (suns_.sun[k].low.w > 20.0) { return vec3f(1.0); }
    m = smoothstep(0.4, 0.66, sunPatches_(vec3f(dot(n, prime), dot(n, cross(prime, north)), z), own));
  } else if (kind == BANDS_) {
    m = smoothstep(0.36, 0.64, sunSoft_(vec3f(0.5, z * 4.5 + own, 0.5)));
  } else if (kind == DEAD_) {
    // (The caps its beams go up from, hotter than the rest.)
    m = smoothstep(0.78, 0.97, abs(dot(n, suns_.sun[k].beam.xyz)));
  } else {
    // (From its waist, z being of the ball it is pressed from: its latitude's own sine.)
    let tall = suns_.sun[k].shape.x;
    let up = z / tall;
    m = pow(abs(up) / sqrt(max(1.0 - z * z + up * up, 1e-9)), suns_.sun[k].shape.z);
  }
  return mix(vec3f(1.0), mix(suns_.sun[k].low.xyz, suns_.sun[k].high.xyz, m), shows);
}

// A black hole's disc's light so far out, a share of its radius, beside its mean: its middle's as far as `low.w`, then cooler as the radius to the power -3/4. The log of
// each colour of a body's light goes straight by one over its warmth, so it is white, then yellow-white, then orange, as it truly is. `shift`: how much bluer it comes.
fn holeWarm_(k: i32, r: f32, shift: f32) -> vec3f {
  let from_ = suns_.sun[k].low.w;
  let all = pow(1.0 / from_, 0.75) - 1.0;
  let u = min((min(pow(max(r, from_) / from_, 0.75), 1.0 + all) / shift - 1.0) / all, 1.5);
  return exp2(mix(log2(suns_.sun[k].high.xyz), log2(suns_.sun[k].low.xyz), u));
}
// A black hole's disc from its world, far off: a thin bright line with a swollen middle where it is seen by its edge, an open ring's face where it is not; white within,
// orange at its rim. `at`: along its line and up from it, in its radii. Its light beside its mean; how much of the pixel it takes.
fn holeDisc_(k: i32, t: vec3f, way: vec3f, rs: f32, at: vec2f, fine: f32) -> vec4f {
  let told_ = suns_.sun[k].shape;
  if (rs > 0.06) {
    // (Wide in the view: where the look meets its plane, its near side nearer.)
    let s = dot(way, suns_.sun[k].north.xyz) / (sin(rs) * dot(t, suns_.sun[k].north.xyz));
    let r = select(9.0, length(t * s - way / sin(rs)), s > 0.0);
    return vec4f(holeWarm_(k, r, 1.0), 1.0 - smoothstep(1.0 - 0.5 * min(fine, 1.0), 1.0 + 0.5 * min(fine, 1.0), r));
  }
  // (Its swollen middle gone by the time its plane is met.)
  let swollen = told_.z * (1.0 - smoothstep(0.03, 0.06, rs));
  // (By how much of the pixel is in it: its line is often thinner than one, its middle hardly wider.)
  let across = select(1, 4, fine > 0.02);
  var sum = vec4f(0.0);
  for (var j = 0; j < 8 * across; j++) {
    let y = at.y + (f32(j % 8) - 3.5) * 0.125 * fine;
    let x = at.x + ((f32(j / 8) + 0.5) / f32(across) - 0.5) * fine;
    var r = length(vec2f(x, y / told_.x));
    if (swollen > 0.0) { r = min(r, length(vec2f(x, y)) / swollen); }
    let takes = 1.0 - smoothstep(1.0 - 0.5 * min(fine, 1.0), 1.0 + 0.5 * min(fine, 1.0), r);
    sum += vec4f(holeWarm_(k, r, 1.0), 1.0) * takes;
  }
  return vec4f(sum.xyz / max(sum.w, 1e-6), sum.w / f32(8 * across));
}

