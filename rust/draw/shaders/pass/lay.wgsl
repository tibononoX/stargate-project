//! uses: bound, glows, horizon, made/blocks, made/globe

// The kawoosh's picture over the view (today's `LAY`): its colour times its gain, its cover as it is; at its nearest of the pixel, so that what
// the view has nearer hides it (today's draws all that again into the kawoosh's own depth).
var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: SquareSeen) -> LaidOut {
  let at = vec2i(in.v_p * vec2f(textureDimensions(u_plumeDeep)));
  var deep = 0.0;
  for (var s = 0; s < 4; s++) { deep = max(deep, textureLoad(u_plumeDeep, at, s)); }
  let c = clamp(textureSampleLevel(u_picture, surfaced, in.v_p, 0.0) * vec4f(vec3f(lyd.x), 1.0), vec4f(0.0), vec4f(1.0));
  if (!inLight()) { return LaidOut(c, deep); }
  if (c.w <= 0.0) { return LaidOut(vec4f(0.0), deep); }
  // (Its own light, never lit from outside (docs/LOOK_RULES.md), past the rods: it is far brighter than they see by, whatever the night's own light.)
  return LaidOut(vec4f(dithered(glows_(c.xyz / c.w)) * wholly_(c.w), wholly_(c.w)), deep);
}
