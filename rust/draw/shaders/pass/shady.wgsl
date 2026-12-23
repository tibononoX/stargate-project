//! uses: bound, trees, shades, made/pass_shady

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: Shady) {
  gl_FragCoord = in.at;
  v_mat = in.v_mat;
  v_uv = in.v_uv;
  v_k_shady = in.v_k;
  v_h = in.v_h;
  tr = treesOf[in.which];
  main_();
}
