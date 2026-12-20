//! uses: bound, horizon, made/pass_foam

@fragment
fn pixels(in: SquareSeen) -> @location(0) vec4f {
  v_p_foam = in.v_p;
  main_();
  return o;
}
