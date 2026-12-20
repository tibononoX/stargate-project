//! uses: bound, trees, made/pass_trees

var<private> gl_FragCoord: vec4f;
// The first of a tree's two passes: its depth alone, its cut-outs and its share of the dither as the second has them, so that the second lights each pixel
// once, the nearest leaf's.
fn isEarly_() -> bool { return true; }

@fragment
fn pixels(in: Leafed) {
  gl_FragCoord = in.at;
  v_mat = in.v_mat;
  v_uv = in.v_uv;
  v_how = in.v_how;
  v_k_trees = in.v_k;
  v_h = in.v_h;
  tr = treesOf[in.which];
  main_();
}
