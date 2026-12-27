// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora, made/painted, painted

fn main_() {
  // (What is under its ground is never seen.)
  if (v_high < -0.01) {
    discard;
  }
  let is_: i32 = yearOf_sprigged(v_mat, v_k_sprigged);
  if (cutFlora_sprigged(v_mat, v_uv, is_)) {
    discard;
  }
  var n: vec3f = normalize(v_normal);
  var foliage: f32;
  let col: vec3f = paintedFlora_sprigged(v_mat, v_uv, v_local, v_colour, vec3f(0.0, 1.0, 0.0), &n, &foliage, v_k_sprigged, is_);
  let leaf: f32 = select(0.0, 1.0, foliage > 0.5 && is_ == 0);
  let LUMA: vec3f = vec3f(0.3, 0.59, 0.11);
  o = vec4f(col * (1.0 - leaf), 1.0);
  o1 = vec4f(0.5 + 0.5 * dot(n, pn.u_right), 0.5 + 0.5 * dot(n, pn.u_up), 0.5 * leaf * dot(col, LUMA) / max(0.01, dot(pn.u_meanLeaf, LUMA)), select(0.0, 0.5 * length(v_normal), length(v_normal) < 0.995));
  // (A small plant's flowers' heads apart, as bright as they are and that they are there: coloured where they are seen by its plant's own sort, gone with their season:
  // made/pass_specks. All else of it takes its leaves' tone.)
  if (pn.u_bloom.w > 1.5) {
    let on_: bool = head(v_mat) && is_ == 1;
    o = select(vec4f(0.0, 0.0, 0.0, 1.0), vec4f(min(dot(col, LUMA), 1.0), 1.0, 0.0, 1.0), on_);
    o1.z = select(0.5 * dot(col, LUMA) / max(0.01, dot(pn.u_meanLeaf, LUMA)), 0.0, on_);
  }
}

var<private> o: vec4f;
