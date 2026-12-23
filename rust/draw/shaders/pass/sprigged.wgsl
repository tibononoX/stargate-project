//! uses: bound, painted, made/pass_sprigged

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: PaintedPlant) -> Painting {
  gl_FragCoord = in.at;
  v_local = in.v_local;
  v_normal = in.v_normal;
  v_colour = in.v_colour;
  v_mat = in.v_mat;
  v_uv = in.v_uv;
  v_k_sprigged = in.v_k;
  v_high = in.v_high;
  pn = paintsOf[in.side];
  tr = treesOf[PLANTS_AT + pn.which];
  main_();
  return Painting(o, o1);
}
