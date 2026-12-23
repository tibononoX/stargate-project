//! uses: bound, trip, made/pass_tripTube

@fragment
fn pixels(in: TripTube) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  v_rel = in.v_rel;
  v_out = in.v_out;
  v_round = in.v_round;
  v_far = in.v_far;
  v_end = in.v_end;
  main_();
  return o;
}
var<private> gl_FragCoord: vec4f;
