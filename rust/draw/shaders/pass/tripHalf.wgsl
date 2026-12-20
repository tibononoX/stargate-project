//! uses: bound, trip

// A picture at another size: each point the mean of those it covers.
@fragment
fn pixels(in: TripWhole) -> @location(0) vec4f {
  return textureSampleLevel(u_halved, walled, in.v_uv, 0.0);
}
