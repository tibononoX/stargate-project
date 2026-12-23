struct Packed {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_at: vec3f,
  @location(1) v_out: vec3f,
  @location(2) v_way: vec3f,
  @location(3) v_q: vec3f,
  @location(4) v_depth: f32,
  @location(5) @interpolate(flat) v_slots: vec4i,
  @location(6) v_abk: vec3f,
  @location(7) @interpolate(flat) v_along: vec3f,
  @location(8) v_climate: vec2f,
  @location(9) v_shape: vec3f,
  @location(10) v_k: vec3f,
  @location(11) v_lie: vec3f,
  @location(12) v_north: vec3f,
  // Its pages, and which quarter of its piece it is.
  @location(13) @interpolate(flat) pages: vec3u,
}
