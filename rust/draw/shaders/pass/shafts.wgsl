//! uses: bound, shafts, made/blocks, made/globe

// The sun in the eye, laid over the view once all is drawn (screen: its blend, programs.rs): its glare, the light scattered in the eye itself, so over all
// that is before it alike, at each point by its own way (the frame's `glareAt`, which the passes before are told as none: worked out at a thing's corners
// it was spread over each of its triangles, a leaf's card lit whole where a corner was near the sun); then its light through what stands before it.
@group(3) @binding(48) var u_shafts: texture_2d<f32>;

fn glareFrom_(d: vec3f, way: vec3f, light: vec3f) -> vec3f {
  let off = max(0.3, degrees(acos(clamp(dot(d, way), -1.0, 1.0))));
  return light * (10.0 / (off * off * off) + 0.6 / (off * off));
}

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let uv = at.xy / shafts.window;
  var g = vec3f(0.0);
  if (shafts.glare.w > 0.5) {
    let d = normalize(fr.u_way * vec3f(uv * 2.0 - 1.0, 1.0));
    g = glareFrom_(d, fr.u_glareWay, shafts.glare.xyz);
    for (var i = 0; i < min(fr.u_sunCount, 2); i++) {
      g += glareFrom_(d, fr.u_suns[i].xyz, shafts.suns[i].xyz);
    }
    g = min(asSeen(g), vec3f(1.0));
  }
  var s = vec3f(0.0);
  if (shafts.on > 0.5) {
    s = min(vec3f(1.0), textureSampleLevel(u_shafts, held, uv, 0.0).r * shafts.colour);
  }
  return vec4f(1.0 - (1.0 - g) * (1.0 - s), 1.0);
}
