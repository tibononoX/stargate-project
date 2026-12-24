//! uses: bound, glows, horizon, made/blocks, made/globe, made/light

// The kawoosh's picture over the view (today's `LAY`): its colour times its gain, its cover as it is; at its nearest of the pixel, so that what
// the view has nearer hides it (today's draws all that again into the kawoosh's own depth).
var<private> gl_FragCoord: vec4f;
var<private> mapped_: f32 = 0.0;

@fragment
fn pixels(in: SquareSeen) -> LaidOut {
  let at = vec2i(in.v_p * vec2f(textureDimensions(u_plumeDeep)));
  var deep = 0.0;
  for (var s = 0; s < 4; s++) { deep = max(deep, textureLoad(u_plumeDeep, at, s)); }
  let c = clamp(textureSampleLevel(u_picture, surfaced, in.v_p, 0.0) * vec4f(vec3f(lyd.x), 1.0), vec4f(0.0), vec4f(1.0));
  if (!inLight()) { return LaidOut(c, deep); }
  if (c.w <= 0.0) { return LaidOut(vec4f(0.0), deep); }
  // (Its foam by the day's light, the sun's as it falls on its middle, on a cloud's side as much as not; and what it glows, past the rods: it is far brighter than they
  // see by, whatever the night's own light.)
  let its = c.xyz / c.w;
  let middle = vec3f(0.0, gate_.gateOn_.w, gate_.gatePlume_.x);
  let falls = fr.u_ambient + 0.5 * fr.u_groundLight + 0.35 * fr.u_direct * openAt(middle, fr.u_sunTo) * landOpen(middle - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0));
  return LaidOut(vec4f(dithered(asSeen(reflects(its) * falls) + glows_(its, KAWOOSH_PAINTED_, KAWOOSH_CD_)) * c.w, c.w), deep);
}
