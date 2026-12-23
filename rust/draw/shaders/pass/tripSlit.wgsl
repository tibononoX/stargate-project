//! uses: bound, trip, made/pass_tripSlit

@fragment
fn pixels(in: TripSlit) -> @location(0) vec4f {
  v_at = in.v_at;
  v_long = in.v_long;
  v_light_tripSlit = in.v_light;
  main_();
  return o;
}
