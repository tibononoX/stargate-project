//! uses: bound, horizon, made/pass_horizonPhase

@fragment
fn pixels(in: SquareSeen) -> @location(0) vec4f {
  v_p_horizonPhase = in.v_p;
  main_();
  return o;
}
