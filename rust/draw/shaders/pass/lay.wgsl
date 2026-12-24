//! uses: bound, horizon, made/globe

// The kawoosh's picture over the view (today's `LAY`): its colour times its gain, its cover as it is; at its nearest of the pixel, so that what
// the view has nearer hides it (today's draws all that again into the kawoosh's own depth).
@fragment
fn pixels(in: SquareSeen) -> LaidOut {
  let at = vec2i(in.v_p * vec2f(textureDimensions(u_plumeDeep)));
  var deep = 0.0;
  for (var s = 0; s < 4; s++) { deep = max(deep, textureLoad(u_plumeDeep, at, s)); }
  return LaidOut(paintedOver(textureSampleLevel(u_picture, surfaced, in.v_p, 0.0) * vec4f(vec3f(lyd.x), 1.0)), deep);
}
