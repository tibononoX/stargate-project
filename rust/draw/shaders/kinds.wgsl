//! uses: bound, suns_told

// What each kind of star has on its face beside its edge and its spots (world/src/sky/looks.rs), by the numbers it is told of it: `shape.w` says which.
const CELLS_: i32 = 1;
const BANDS_: i32 = 2;
const POLES_: i32 = 3;
const HOLE_DISC_: i32 = 4;
const HOLE_: i32 = 5;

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
fn sunPatches_(s: vec3f, own: f32) -> f32 {
  let a = mat3x3f(0.36, 0.48, -0.8, -0.8, 0.6, 0.0, 0.48, 0.64, 0.6) * s;
  let b = mat3x3f(0.6, 0.0, 0.8, 0.48, 0.8, -0.36, -0.64, 0.6, 0.48) * s;
  return (sunSoft_(a * 2.6 + own) + sunSoft_(b * 3.1 + own * 1.7) + sunSoft_((a + b) * 1.9 - own)) / 3.0;
}

// Its light there beside its mean, by its two tones: `n` the way out of it, as on a round ball; `fine` a pixel's width, in its radii.
fn sunTones_(k: i32, n: vec3f, fine: f32) -> vec3f {
  let kind = i32(suns_.sun[k].shape.w);
  if (kind < CELLS_ || kind > POLES_) { return vec3f(1.0); }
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
  } else {
    // (From its waist, z being of the ball it is pressed from: its latitude's own sine.)
    let tall = suns_.sun[k].shape.x;
    let up = z / tall;
    m = pow(abs(up) / sqrt(max(1.0 - z * z + up * up, 1e-9)), suns_.sun[k].shape.z);
  }
  return mix(vec3f(1.0), mix(suns_.sun[k].low.xyz, suns_.sun[k].high.xyz, m), shows);
}

// A black hole's disc from its world, far off: a thin bright line with a swollen middle where it is seen by its edge, an open ring's face where it is not; white within,
// orange at its rim. `at`: along its line and up from it, in its radii. Its light beside its mean; how much of the pixel it takes.
fn holeDisc_(k: i32, at: vec2f, fine: f32) -> vec4f {
  let told_ = suns_.sun[k].shape;
  let far_ = suns_.sun[k].low.w;
  let near_ = log2(suns_.sun[k].high.xyz);
  let rim = log2(suns_.sun[k].low.xyz);
  // (By how much of the pixel is in it: its line is often thinner than one, its middle hardly wider.)
  let across = select(1, 4, fine > 0.02);
  var sum = vec4f(0.0);
  for (var j = 0; j < 8 * across; j++) {
    let y = at.y + (f32(j % 8) - 3.5) * 0.125 * fine;
    let x = at.x + ((f32(j / 8) + 0.5) / f32(across) - 0.5) * fine;
    var r = length(vec2f(x, y / told_.x));
    if (told_.z > 0.0) { r = min(r, length(vec2f(x, y)) / told_.z); }
    let u = clamp(log(max(r, far_) / far_) / log(1.0 / far_), 0.0, 1.0);
    let takes = 1.0 - smoothstep(1.0 - 0.5 * min(fine, 1.0), 1.0 + 0.5 * min(fine, 1.0), r);
    sum += vec4f(exp2(mix(near_, rim, u)), 1.0) * takes;
  }
  return vec4f(sum.xyz / max(sum.w, 1e-6), sum.w / f32(8 * across));
}

// The one hole that is seen from its world, as the show has it: a great disc lying over, wound in long streaks and two broad arms, its light bent round the dark middle
// (the star map's own sum, map/made/hole.wgsl). `at` as above. Its light, and how much of the sky behind it hides.
fn holeShown_(k: i32, at: vec2f, fine: f32) -> vec4f {
  let told_ = suns_.sun[k].shape;
  let inner = suns_.sun[k].low.w;
  let outer = told_.z;
  let b = max(length(at), 1e-5) * outer;
  let w = fine * outer;
  let e = at / max(length(at), 1e-5);
  let ci = told_.x;
  let si = sqrt(1.0 - ci * ci);
  // Where the light at this place came from on the disc: how far round from the way to us, then how far out, its path bent by the hole's pull.
  let up = e.y * si;
  let c = inverseSqrt(ci * ci + up * up);
  let cosPsi = -up * c;
  let s2 = max(1e-5, ci * ci * c * c);
  let q = (1.0 - cosPsi) * (1.0 - cosPsi);
  let r = (sqrt(q * q + 4.0 * s2 * b * b) - q) / (2.0 * s2);
  let on = smoothstep(inner - w, inner + w + 0.4, r) * (1.0 - smoothstep(0.45 * outer, outer, r));
  let t = clamp(log(r / inner) / log(outer / inner), 0.0, 1.0);
  // (Round its axis, and wound the more the nearer: a storm's arms.)
  let round_ = atan2(e.y / ci, e.x) / 6.2831853;
  let wound = round_ - 0.85 * log(max(r, inner));
  let arms = 0.5 + 0.5 * cos(6.2831853 * 2.0 * wound);
  let streaks = 0.6 * sunRound_(fract(wound + 0.13 * log(r)), 23u, 41u) + 0.4 * sunRound_(fract(wound - 0.21 * log(r)), 71u, 42u);
  // The side coming towards us brighter.
  let toward = clamp(1.0 - 0.5 * e.x * si * inverseSqrt(max(r, inner) / inner), 0.5, 1.5);
  let light = mix(suns_.sun[k].high.xyz, suns_.sun[k].low.xyz, smoothstep(0.05, 0.5, t)) * mix(1.0, 0.12, smoothstep(0.35, 1.0, t)) * (0.35 + 0.65 * arms) * (0.55 + 0.9 * streaks) * toward;
  // The ring of light that circled it, thin round its shadow.
  let ring = clamp((0.5 * max(0.3, 1.2 * w) - abs(b - 2.66)) / w + 0.5, 0.0, 1.0);
  let dark = clamp((2.6 - b) / w + 0.5, 0.0, 1.0);
  return vec4f(mix(ring * suns_.sun[k].high.xyz * 0.8, light, on), max(max(dark, ring), on));
}
