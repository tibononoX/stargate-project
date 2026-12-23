// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora

fn main_() {
  let is_: i32 = yearOf_shady(v_mat, v_k_shady);
  // (A bare twig as much of a pixel as it covers: some of its pixels, the same in both passes.)
  var t1_: bool;
  if (v_mat == 20) {
    t1_ = twigCover_shady(v_uv) < 0.06 + 0.88 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2f(0.06711056, 0.00583715))));
  } else {
    t1_ = cutFlora_shady(v_mat, v_uv, is_);
  }
  if (t1_) {
    discard;
  }
  o = vec4f(0.0);
}

var<private> o: vec4f;
