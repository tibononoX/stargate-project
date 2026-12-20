// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora

fn main_() {
  let is_: i32 = yearOf_plantshade(v_mat, v_k_plantshade);
  if (cutFlora_plantshade(v_mat, v_uv, is_)) {
    discard;
  }
  o = vec4f(0.0);
}

var<private> o: vec4f;
