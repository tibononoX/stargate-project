//! uses: bound, trip, made/pass_tripTube_corners

@vertex
fn corners(@location(0) at: vec2f) -> TripTube {
  a_at = at;
  main_();
  return TripTube(tripPlaced(gl_Position), v_rel, v_out, v_round, v_far, v_end);
}
var<private> gl_Position: vec4f;
