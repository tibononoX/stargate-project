//! uses: trip

// One triangle over the whole picture (today's `FULL_VS`).
@vertex
fn corners(@builtin(vertex_index) i: u32) -> TripWhole {
  let uv = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0;
  return TripWhole(tripPlaced(vec4f(uv * 2.0 - 1.0, 0.0, 1.0)), uv);
}
