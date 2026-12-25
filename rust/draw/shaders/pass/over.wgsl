//! uses: bound, made/blocks, made/globe, northern

// The aurora over the land, from higher than it: its light added to what is there (`overLight`); through the eye's curve, laid as a screen (`over`).
var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(@builtin(position) at: vec4f, @location(0) window: vec2f) -> @location(0) vec4f {
  gl_FragCoord = at;
  let light: vec3f = textureSampleLevel(u_aurora, held, window * 0.5 + 0.5, 0.0).xyz * fr.u_auroraOn.x * fr.u_eye;
  if (max(light.x, max(light.y, light.z)) <= 0.0) { discard; }
  if (inLight()) { return vec4f(dithered(northernSeen_(light)), 1.0); }
  // (Held at white: what it covers is left by as much as it falls short of it.)
  return vec4f(min(northernSeen_(light), vec3f(1.0)), 1.0);
}
