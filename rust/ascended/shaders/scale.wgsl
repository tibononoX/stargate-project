//! uses: bound, ground/clear, ground/drift, ground/ice_tones, ground/scale, made/inputs, textures/plates

// The colours of the proposed ground the game has not yet, a frozen lake's, over the scale of those it has (draw/shaders/ground/scale.wgsl).
// How much of clear ice's top is bare there, which shines as what is wet does: 0 where frost lies, or nothing of it is.
var<private> iceShine_: f32 = 0.0;
// Ice's colour by its tone `t`, 1 its mean, in the place of stained_ and scaled_: the game's own rule (draw/shaders/ground/ice_tones.wgsl), with what is seen into
// clear ice (`how` 2) and a frozen lake's (4) worked out here at every point, however far. `c`: its snow's colour, as its world lights it.
fn frozen_(c: vec3f, tone: f32, p: vec2f, px: f32, how: i32) -> vec3f {
  let sun_: vec2f = fr.u_sunTo.xz / max(length(fr.u_sunTo.xz), 1e-3);
  var into: vec3f = vec3f(0.0);
  if (how == 2) { into = clearIce_(p, v_rel, sun_, px); }
  if (how == 4) { into = platedIce_(p, v_rel, sun_, px); }
  var frost: f32 = 1.0;
  let to: vec3f = iceOf_(how, tone, p, px, into, &frost);
  iceShine_ = 0.85 * (1.0 - frost);
  // (Shown in grey: as light, no hue.)
  let hued: f32 = step(1e-3, max(abs(c.x - c.y), abs(c.y - c.z)));
  return c / 0.95 * mix(vec3f(dot(to, LIGHT_)), to, hued);
}
