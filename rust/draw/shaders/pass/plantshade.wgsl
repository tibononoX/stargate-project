//! uses: bound, plants, shades, made/pass_plantshade

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: Shady) {
  gl_FragCoord = in.at;
  v_mat = in.v_mat;
  v_uv = in.v_uv;
  v_k_plantshade = in.v_k;
  v_h = in.v_h;
  tr = treesOf[in.which];
  main_();
}
