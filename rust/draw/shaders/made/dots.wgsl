// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/airNear, made/blocks, made/flora, made/lamps

// (How high it is for its world, its species says: worldTrees.ts.)
// Which of the pool it is: its kind and its age (treePlaces.ts POOL).
// Which half of the planet's year it has: 1 the south's (treePlaces.ts southOf).
const CONIFER_OF: array<i32, 31> = array<i32, 31>(1, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 1, 0);

// Its picture (4 bits each way), its layer of the pictures (8: LAYERS), how small its copy is (7), its share of the dither (8), whether the sun is behind the
// picture (1); how it lies on the screen; the sun's way in its frame; its leaves' tint.
var<private> v_its: vec4u;

// Its light in the shade; how much more in the sun; the air's own; how high in it its neighbours' shade begins (8 bits, of its ball: -1.5 to 1), how much of the
// sun's light it has wherever it faces, the light let through its leaves (8, to 2), its kind's place by its half of the planet (8: YEAR_PIXEL_GLSL), how
// many of its leaves are on it (8).
var<private> v_light: vec4u;

// (One over what its crown reflects on the whole: its light below is as the eye sees it on that.)
var<private> v_tone: f32;

var<private> v_rods: f32;

// Drawn as a group (forestGroups.ts): 1, the height of its picture (2 bits: GROUPS.views), its half of the planet; a fir's leaves now.
var<private> v_group: vec2u;

const GROUP_COVER: array<i32, 186> = array<i32, 186>(0, 1, 1, 0, 0, 0, 0, 0, 6, 2, 2, 0, 0, 3, 3, 3, 3, 0, 0, 0, 4, 4, 5, 5, 6, 7, 7, 9, 9, 8, 0, 1, 1, 1, 1, 1, 1, 1, 1, 6, 2, 2, 1, 1, 3, 3, 3, 3, 1, 1, 1, 4, 4, 5, 5, 6, 7, 7, 9, 9, 8, 1, 0, 1, 1, 1, 2, 2, 2, 2, 6, 2, 2, 2, 2, 3, 3, 3, 3, 2, 2, 2, 4, 4, 5, 5, 6, 7, 7, 9, 9, 8, 2, 0, 1, 1, 1, 3, 3, 3, 3, 6, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 5, 5, 6, 7, 7, 9, 9, 8, 3, 0, 1, 1, 1, 4, 4, 4, 4, 6, 2, 2, 4, 4, 3, 3, 3, 3, 4, 4, 4, 4, 4, 5, 5, 6, 7, 7, 9, 9, 8, 4, 0, 1, 1, 1, 5, 5, 5, 5, 6, 2, 2, 5, 5, 3, 3, 3, 3, 5, 5, 5, 5, 4, 5, 5, 5, 7, 7, 9, 9, 8, 5);

const GROUP_REACH: array<f32, 3> = array<f32, 3>(28.32, 36.02, 51.42);

var<private> v_kept: f32;

var<private> v_upper: f32;

const FADES_: f32 = 0.5;

const BAND_: f32 = 0.5;

var<private> v_air_dots: vec4f;

var<private> v_shine_dots: vec4f;

fn lampsOn_1_dots(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  if (gate_.lavaOn_.x > 0.0) {
    return lampsSeen(torchOn(rel, n, wrap), gate) + lavaLit(rel, n, wrap);
  }
  return lampsSeen(torchOn(rel, n, wrap), gate);
}

fn lampsOn_2_dots(at: vec3f, rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  return lampsOn_1_dots(rel, n, wrap, gateLight_2(at, n));
}

fn standsFor(far: f32) -> f32 {
  return max(1.0, pow(far / 1000.0, 2.0));
}

fn standsNow(n: f32) -> f32 {
  let a: f32 = min(n, exp2(FADES_));
  return n / (a - (a * log2(a) - (a - 1.0) / log(2.0)) / FADES_);
}

fn lowerOf(m: f32) -> i32 {
  return select(select(select(-1, 0, m >= 4.0), 1, m >= 16.0), 2, m >= 64.0);
}

fn upperOf(m: f32, pick: f32) -> f32 {
  let k: i32 = lowerOf(m);
  if (k >= 2) {
    return 0.0;
  }
  let low: f32 = select(select(16.0, 4.0, k == 0), 1.0, k < 0);
  let p: f32 = (m - low) / (3.0 * low);
  var a: f32 = p + 0.5 * BAND_;
  if (p < 0.5 * BAND_) {
    a = sqrt(2.0 * BAND_ * p);
  } else if (p > 1.0 - 0.5 * BAND_) {
    a = 1.0 + BAND_ - sqrt(2.0 * BAND_ * (1.0 - p));
  }
  return clamp((a - pick) / BAND_, 0.0, 1.0);
}

fn leftNow(far: f32, chance: f32, pick: f32, seen: f32) -> bool {
  let n: f32 = standsFor(far);
  v_kept = clamp(1.0 - log2(max(chance * n, 1e-9)) / FADES_, 0.0, 1.0);
  var t1_: f32;
  if (seen < 400.0) {
    t1_ = 0.0;
  } else {
    t1_ = upperOf(standsNow(n), pick);
  }
  v_upper = t1_;
  if (v_kept <= 0.0) {
    return false;
  }
  return select(1.0 > v_upper, 0.0 < v_upper, a_copy > 0.5);
}

fn groupNow(far: f32, pick: f32) -> i32 {
  let k: i32 = lowerOf(standsNow(standsFor(far)));
  return select(k, min(k + 1, 2), a_copy > 0.5);
}

fn landOpen_dots(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  // (Read some three quarters of a point of its picture off the ground, 30 m where it reaches 40 km: its points are as wide as its height asks.)
  let off: f32 = 0.00075 / length(vec3f(fr.u_landSee[0].x, fr.u_landSee[1].x, fr.u_landSee[2].x));
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * off, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * step(q.z - 0.0002, look_u_landDepth(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, 0.0).x);
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

fn round__dots(at: vec3f) {
  var way: vec3f = at - fr.u_eyeAt;
  let off: f32 = length(way);
  way /= max(off, 0.001);
  var through: vec3f;
  v_air_dots = airAt(at, way, off, 1.0, &through);
  v_shine_dots = vec4f(through, landOpen_dots(at - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0)));
}

// What the air lets through along the way, and its light as the eye sees it (exposed, through its curve): the far trees' dots' (forest.ts). Its colour
// as it is: greyed before, as if the eye were used to it, which no eye is (docs/real-sky-plan/05 phase 3).
// Where a way from the eye comes to a ball round the planet's middle (high: over the ground): the nearer and the farther; none: x > y.
fn octOf_dots(d_in: vec3f) -> vec2f {
  var d = d_in;
  d.y = max(d.y, 0.0);
  d /= abs(d.x) + abs(d.y) + abs(d.z);
  return vec2f(d.x + d.z, d.x - d.z);
}

// (The light the land's functions read: the eye's, but in a program that lights pixel by pixel (glTrial.ts's terrain: its own LIGHT_DIRECT, LIGHT_AMBIENT).)
// (Before its colour is made a little richer: as many times brighter as col is, each of its three numbers apart.)
// (d: how much of the sun it has by how it faces it, litFacing.)
fn litLight_dots(col: vec3f, d: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  // (As much as it faces the light, whatever the sun's height: docs/real-sky-plan/05 phase 2. Before, more of it under a low sun.)
  let boost: f32 = 0.8;
  let light: vec3f = fr.u_ambient * (0.9 + 0.16 * up) * mix(0.5, 1.0, ao) + fr.u_direct * d * open_ * boost * mix(0.75, 1.0, ao);
  var c: vec3f = col * light;
  // (Sunlit leaves glow yellow-green: the Witness's.)
  c = mix(c, c * vec3f(1.12, 1.14, 0.7) + col * fr.u_direct * vec3f(0.06, 0.08, 0.0), 0.4 * foliage * d * open_);
  c += col * fr.u_direct * open_ * foliage * 0.45 * through * through * through * vec3f(1.05, 1.1, 0.6);
  // (The sunlit ground's from below, as much as it faces it, less in its own shade: light.ts groundLight. Before, the grass's colour as it is shown, three
  // times what it reflects.)
  return c + col * fr.u_groundLight * (0.5 - 0.5 * up) * (0.4 + 0.6 * open_);
}

// (Its light through the air before it, as the land's: what the air leaves of it by colour and adds of its own, before the eye's curve: glsl.ts airAt.)
// Three numbers, 0 to 4, in one of 30 bits, by their roots: as fine in the dark.
fn in30(c: vec3f) -> u32 {
  let k: vec3u = vec3u(sqrt(clamp(c * 0.25, vec3f(0.0), vec3f(1.0))) * 1023.0 + 0.5);
  return (k.x | (k.y << 10u)) | (k.z << 20u);
}

// Three numbers, 0 to 4, in one of 30 bits, by their roots: as fine in the dark.
fn from30(v: u32) -> vec3f {
  let k: vec3f = vec3f(vec3u(v, v >> 10u, v >> 20u) & vec3u(1023u)) / 1023.0;
  return 4.0 * k * k;
}
