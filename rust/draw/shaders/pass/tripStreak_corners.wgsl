//! uses: bound, trip, made/pass_tripStreak_corners

@vertex
fn corners(@builtin(vertex_index) corner: u32, @builtin(instance_index) which: u32) -> TripStreak {
  gl_VertexID = i32(corner);
  gl_InstanceID = i32(which);
  main_();
  return TripStreak(tripPlaced(gl_Position), v_at, v_light_tripStreak);
}
var<private> gl_Position: vec4f;
var<private> gl_VertexID: i32;
var<private> gl_InstanceID: i32;
