// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/airNear, made/blocks, made/crowns, made/flora, made/inputs, falls/lamps, specks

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

