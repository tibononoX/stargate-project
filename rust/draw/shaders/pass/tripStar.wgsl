//! uses: bound, trip, made/pass_tripStar

@fragment
fn pixels(in: TripStar) -> @location(0) vec4f {
  v_at = in.v_at;
  v_light_tripStar = in.v_light;
  v_kind_tripStar = in.v_kind;
  main_();
  return o;
}
