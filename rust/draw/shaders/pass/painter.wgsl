//! uses: bound, things, painted, made/pass_painter

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: PaintedRock) -> Painting {
  gl_FragCoord = in.at;
  v_out = in.v_out;
  v_color = in.v_color;
  v_spot = in.v_spot;
  pn = paintsOf[in.side];
  main_();
  return Painting(o, o1);
}
