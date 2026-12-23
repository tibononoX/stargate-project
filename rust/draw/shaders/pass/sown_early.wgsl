//! uses: bound, plants, made/pass_plant

var<private> gl_FragCoord: vec4f;
// The first of the two passes of a thing of a world's own kind (a bush's leaves, thick as a tree's): its depth alone, as the trees' (trees_early.wgsl).
fn isEarly_() -> bool { return true; }

@fragment
fn pixels(in: Sprung) {
  gl_FragCoord = in.at;
  v_mat = in.v_mat;
  v_uv = in.v_uv;
  v_how = in.v_how;
  v_k_plant = in.v_k;
  v_h = in.v_h;
  tr = treesOf[in.which];
  main_();
}
