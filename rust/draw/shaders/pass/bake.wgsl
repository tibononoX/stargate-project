//! uses: bound, trees, bake, made/pass_bake

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: Baked) -> Pictures {
  gl_FragCoord = in.at;
  v_normal = in.v_normal;
  v_colour = in.v_colour;
  v_at = in.v_at;
  v_mat = in.v_mat;
  v_uv = in.v_uv;
  v_k_bake = in.v_k;
  bk = bakesOf[in.side];
  tr = treesOf[bk.which];
  main_();
  return Pictures(o, o1);
}
