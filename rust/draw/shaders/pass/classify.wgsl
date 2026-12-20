//! uses: bound, made/blocks, made/crowns, made/inputs

// Each square of four pixels that crosses an edge of the land is marked: those are drawn by their own triangles (today's, taken over by hand: the near
// land is no longer marked, it is coloured from the packed picture as the far land is).
var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(@builtin(position) at: vec4f) {
  gl_FragCoord = at;
  main_();
}

fn main_() {
  top_ = size_u_w() - 1;
  let s: vec2i = vec2i(gl_FragCoord.xy) & vec2i(~1);
  let w00: f32 = wAt(s);
  let w10: f32 = wAt(s + vec2i(1, 0));
  let w01: f32 = wAt(s + vec2i(0, 1));
  let w11: f32 = wAt(s + vec2i(1, 1));
  let edge: bool = jump(wAt(s + vec2i(-1, 0)), w00, w10, wAt(s + vec2i(2, 0))) || jump(wAt(s + vec2i(-1, 1)), w01, w11, wAt(s + vec2i(2, 1))) || jump(wAt(s + vec2i(0, -1)), w00, w01, wAt(s + vec2i(0, 2))) || jump(wAt(s + vec2i(1, -1)), w10, w11, wAt(s + vec2i(1, 2)));
  if (!edge) {
    discard;
  }
}
