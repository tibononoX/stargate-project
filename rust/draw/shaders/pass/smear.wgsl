//! uses: bound, horizon, made/pass_smear

@fragment
fn pixels(in: SquareSeen) -> @location(0) vec4f {
  v_at = in.v_p;
  main_();
  return o;
}
