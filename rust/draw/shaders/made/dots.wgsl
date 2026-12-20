// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/airNear, made/blocks, made/flora, made/lamps

// (How high it is for its world, its species says: worldTrees.ts.)
// Which of the pool it is: its kind and its age (treePlaces.ts POOL).
// Which half of the planet's year it has: 1 the south's (treePlaces.ts southOf).
const CONIFER_OF: array<i32, 31> = array<i32, 31>(1, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 1, 0);

// Its picture (4 bits each way), its layer of the pictures (8: LAYERS), how small its copy is (7), its share of the dither (8), whether the sun is behind the
// picture (1); how it lies on the screen; the sun's way in its frame; its leaves' tint.
var<private> v_its: vec4u;

var<private> v_px: f32;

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

var<private> v_air_dots: vec4f;

var<private> v_shine_dots: vec4f;

fn lampsOn_1_dots(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  if (gate_.lavaOn_.x > 0.0) {
    return torchOn(rel, n, wrap) + gate + lavaLit(rel, n, wrap);
  }
  return torchOn(rel, n, wrap) + gate;
}

fn lampsOn_2_dots(at: vec3f, rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  return lampsOn_1_dots(rel, n, wrap, gateLight_2(at, n));
}

fn standsFor(far: f32) -> f32 {
  return max(1.0, pow(far / 1000.0, 2.0));
}

fn leftAt(far: f32, chance: f32) -> bool {
  return chance * standsFor(far) < 1.0;
}

fn groupOf(far: f32, pick: f32) -> i32 {
  let n: f32 = standsFor(far);
  var lower: f32 = 1.0;
  if (n < 4.0) {
    return select(-1, 0, pick < (n - lower) / (4.0 - lower));
  }
  lower = 4.0;
  if (n < 16.0) {
    return select(0, 1, pick < (n - lower) / (16.0 - lower));
  }
  lower = 16.0;
  if (n < 64.0) {
    return select(1, 2, pick < (n - lower) / (64.0 - lower));
  }
  lower = 64.0;
  return 2;
}

fn landOpen_dots(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * 30.0, 1.0)).xyz * 0.5 + 0.5;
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

var<private> v_on: vec2f;

// Three numbers, 0 to 4, in one of 30 bits, by their roots: as fine in the dark.
fn from30(v: u32) -> vec3f {
  let k: vec3f = vec3f(vec3u(v, v >> 10u, v >> 20u) & vec3u(1023u)) / 1023.0;
  return 4.0 * k * k;
}
