// Which squares of four cross an edge of the land (glLandOnce.ts FS_CLASSIFY).
// Made from the game's own shader by rust/tools/makeShaders.mjs; what it shares with the others: land.wgsl.

@group(3) @binding(1) var u_w: texture_2d<u32>;

fn size_u_w() -> vec2i { return vec2i(textureDimensions(u_w)); }

fn fetch_u_w(p: vec2i, lod: i32) -> vec4u { return textureLoad(u_w, p, lod); }

var<private> gl_FragCoord: vec4f;

var<private> top_: vec2i;

fn wAt(p: vec2i) -> f32 {
  if (any((p < vec2i(0))) || any((p > top_))) {
    return 0.0;
  }
  return bitcast<f32>(fetch_u_w(p, 0).x);
}

// (A line of four: whether its middle step, inside the square, is a jump.)
fn jump(a: f32, b: f32, c: f32, d: f32) -> bool {
  if (b <= 0.0 || c <= 0.0) {
    return true;
  }
  let side: f32 = max(select(0.0, abs(b - a), a > 0.0), select(0.0, abs(d - c), d > 0.0));
  return abs(c - b) > 4.0 * side + 1e-4 * max(b, c);
}

fn main_() {
  top_ = size_u_w() - 1;
  let s: vec2i = vec2i(gl_FragCoord.xy) & vec2i(~1);
  let w00: f32 = wAt(s);
  let w10: f32 = wAt(s + vec2i(1, 0));
  let w01: f32 = wAt(s + vec2i(0, 1));
  let w11: f32 = wAt(s + vec2i(1, 1));
  let edge: bool = jump(wAt(s + vec2i(-1, 0)), w00, w10, wAt(s + vec2i(2, 0))) || jump(wAt(s + vec2i(-1, 1)), w01, w11, wAt(s + vec2i(2, 1))) || jump(wAt(s + vec2i(0, -1)), w00, w01, wAt(s + vec2i(0, 2))) || jump(wAt(s + vec2i(1, -1)), w10, w11, wAt(s + vec2i(1, 2))) || max(max(w00, w10), max(w01, w11)) * fr.u_nearGround.y * 1.25 > 1.0;
  if (!edge) {
    discard;
  }
}

struct In {
  @builtin(position) at: vec4f,

}

@fragment
fn fs(in: In) {
  gl_FragCoord = in.at;
  main_();
}
