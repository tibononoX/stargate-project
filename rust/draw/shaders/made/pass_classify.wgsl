// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/blocks, made/crowns, made/inputs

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
