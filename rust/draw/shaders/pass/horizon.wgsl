//! uses: bound, horizon, made/pass_horizon

@fragment
fn pixels(in: SquareSeen) -> @location(0) vec4f {
  v_p_horizon = in.v_p;
  main_();
  return o;
}
