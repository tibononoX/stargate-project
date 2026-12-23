//! uses: bound, trip, made/pass_tripStar_corners

@vertex
fn corners(@builtin(vertex_index) corner: u32, @builtin(instance_index) which: u32) -> TripStar {
  gl_VertexID = i32(corner);
  gl_InstanceID = i32(which);
  main_();
  return TripStar(tripPlaced(gl_Position), v_at, v_light_tripStar, v_kind_tripStar);
}
var<private> gl_Position: vec4f;
var<private> gl_VertexID: i32;
var<private> gl_InstanceID: i32;
