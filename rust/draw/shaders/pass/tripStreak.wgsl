//! uses: bound, trip, made/pass_tripStreak

@fragment
fn pixels(in: TripStreak) -> @location(0) vec4f {
  v_at = in.v_at;
  v_light_tripStreak = in.v_light;
  main_();
  return o;
}
