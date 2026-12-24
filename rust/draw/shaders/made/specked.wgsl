// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/airNear, made/blocks, made/crowns, made/flora, made/inputs, made/lamps, specks

var<private> v_air_specks: vec4f;

var<private> v_shine_specks: vec4f;

const PAIRS: array<vec2i, 43> = array<vec2i, 43>(vec2i(6, 6), vec2i(2, 4), vec2i(2, 4), vec2i(2, 4), vec2i(2, 4), vec2i(2, 4), vec2i(2, 4), vec2i(2, 4), vec2i(2, 4), vec2i(6, 6), vec2i(6, 6), vec2i(2, 4), vec2i(2, 4), vec2i(3, 1), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6), vec2i(6, 6));

var<private> v_ball: vec4f;

var<private> v_right: vec3f;

var<private> v_up: vec3f;

var<private> v_cell: vec4f;

var<private> v_lies: vec2f;

var<private> v_tintA: vec3f;

var<private> v_tintB: vec3f;

var<private> v_much: vec2f;

// A stone's ground, or what is left on it: its colour; its foot under its ball's middle and what it is made of (stones/far).
var<private> v_soil: vec4f;

fn landOpen_specks(rel: vec3f, n: vec3f) -> f32 {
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

fn round__specks(at: vec3f) {
  var way: vec3f = at - fr.u_eyeAt;
  let off: f32 = length(way);
  way /= max(off, 0.001);
  var through: vec3f;
  v_air_specks = airAt(at, way, off, 1.0, &through);
  v_shine_specks = vec4f(through, landOpen_specks(at - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0)));
}

fn octOf_specks(d_in: vec3f) -> vec2f {
  var d = d_in;
  d.y = max(d.y, 0.0);
  d /= abs(d.x) + abs(d.y) + abs(d.z);
  return vec2f(d.x + d.z, d.x - d.z);
}

// From its own frame to the world's: turned, then laid_specks as its ground lies (g: its way up), if it lies (laidOf: the same for whoever walks; A CHANGE TO ONE IS A
// CHANGE TO THE OTHER). A rock came to rest a little aslant, each its own way; where
// the bedrock itself shows, its beds lie the same way all round there, and lean with the slope by half.
fn laid_specks(kind: i32, turn_in: f32, g_in: vec3f) -> mat3x3f {
  var turn = turn_in;
  var g = g_in;
  if (kind == 8) {
    g = normalize(g + vec3f(0.0, 1.0, 0.0));
    turn *= 0.05;
  } else if ((kind >= 1 && kind <= 8)) {
    g = normalize(g + 0.16 * vec3f(sin(7.0 * turn), 0.0, cos(7.0 * turn)));
  }
  let c: f32 = cos(turn);
  let s: f32 = sin(turn);
  let spin: mat3x3f = mat3x3f(c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c);
  if (!(kind == 1 || kind == 2 || kind == 3 || kind == 4 || kind == 5 || kind == 6 || kind == 7 || kind == 8 || kind == 11 || kind == 12)) {
    return spin;
  }
  let x: vec3f = normalize(vec3f(g.y, -g.x, 0.0));
  return mat3x3f(x, g, cross(x, g)) * spin;
}

const v_kind_specks: i32 = 1;

var<private> v_thin_specks: f32;

// How much of a pixel is its picture. The card gives it as many of its four samples as are nearest: so a little more or less at random, as much on the whole.
var<private> filled_: f32 = 1.0;

// One picture's share: its own colours and its cover, then its surface's way (in its own frame) and how much of each of its two tints, each times its weight.
fn take_specks(cell: vec2f, w: f32, p: vec3f, colour: ptr<function, vec4f>, way: ptr<function, vec3f>, tints: ptr<function, vec2f>) {
  if (w <= 0.0) {
    return;
  }
  let d: vec3f = wayOf(-1.0 + 2.0 * cell / 7.0);
  var right: vec3f;
  var up: vec3f;
  frameOf(d, &right, &up);
  var f_: vec2f = vec2f(dot(p, right), dot(p, up));
  if (max(abs(f_.x), abs(f_.y)) > 1.0) {
    return;
  }
  // (Half a texel of its size there inside its edges: none of the next picture's, nothing of its own lost to it.)
  f_ = clamp(f_, vec2f(exp2(v_cell.w) / 32.0 - 1.0), vec2f(1.0 - exp2(v_cell.w) / 32.0));
  let at_: vec3f = vec3f((cell + 0.5 + 0.5 * f_) / 8.0, v_cell.z);
  let c_: vec4f = look_u_pictures(at_, v_cell.w);
  if (c_.w < 0.004) {
    return;
  }
  let s_: vec4f = look_u_pictureWays(at_, v_cell.w);
  let xy_: vec2f = s_.xy / c_.w * 2.0 - 1.0;
  *colour += w * c_;
  *way += w * c_.w * (right * xy_.x + up * xy_.y + d * sqrt(max(0.0, 1.0 - dot(xy_, xy_))));
  *tints += w * s_.zw;
}

fn grain__specks() -> f32 {
  return fract(52.9829189 * fract(dot(gl_FragCoord.xy + 17.0, vec2f(0.06711056, 0.00583715))));
}

fn partly(cover: f32) -> f32 {
  return cover + 0.25 * grain__specks() - 0.125;
}

fn stone_specks(at: vec3f, eye: vec3f, c: vec3f, n: vec3f, open_: f32, sky_: f32) -> vec3f {
  let to: vec3f = normalize(vec3f(eye.x - at.x, 0.0, eye.z - at.z));
  let sky: vec3f = normalize(to * 0.6 + vec3f(-0.2 * to.z, 0.8, 0.2 * to.x));
  let shade: f32 = clamp(1.04 + 0.95 * (dot(n, sky) - 0.6), 0.45, 1.35);
  let sun: f32 = clamp(1.0 + 1.0 * (dot(n, fr.u_sunTo) - 0.62), 0.55, 1.4);
  // (Its shade the sky's light alone, blue as the air makes it; the sun's added where it falls, as much as faces it straight at most: docs/real-sky-plan/05
  // phase 2. Before, the 2D's: the shade lit by all of the light, sun too, tinted blue by hand.)
  // (And the sunlit ground's, as much as it faces the ground: on an airless world all the shade has.)
  let shaded: vec3f = fr.u_ambient * shade * sky_ + fr.u_groundLight * (0.5 - 0.5 * n.y);
  return c * (shaded + fr.u_direct * 0.725 * sun * open_ * edge(dot(n, fr.u_sunTo) - 0.04, 0.02));
}

fn lampsOn_1_specks(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  if (gate_.lavaOn_.x > 0.0) {
    return lampsSeen(torchOn(rel, n, wrap), gate) + lavaLit(rel, n, wrap);
  }
  return lampsSeen(torchOn(rel, n, wrap), gate);
}

fn litLight_specks(col: vec3f, d: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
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

fn litBy_specks(col: vec3f, facing: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  return richer(litLight_specks(col, litFacing(facing, foliage), up, foliage, ao, through, open_));
}
