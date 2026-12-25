//! uses: bound, made/blocks, made/globe, northern

// The aurora over the land, from higher than it: its light added to what is there.
var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(@builtin(position) at: vec4f, @location(0) window: vec2f) -> @location(0) vec4f {
  gl_FragCoord = at;
  let light: vec3f = textureSampleLevel(u_aurora, held, window * 0.5 + 0.5, 0.0).xyz * fr.u_auroraOn.x * fr.u_eye;
  if (max(light.x, max(light.y, light.z)) <= 0.0) { discard; }
  return vec4f(dithered(northernSeen_(light)), 1.0);
}
