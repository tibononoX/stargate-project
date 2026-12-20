//! uses: bound, horizon

// The kawoosh's picture over the view (today's `LAY`): its colour times its gain, its cover as it is.
@fragment
fn pixels(in: SquareSeen) -> @location(0) vec4f {
  return textureSampleLevel(u_picture, surfaced, in.v_p, 0.0) * vec4f(vec3f(lyd.x), 1.0);
}
