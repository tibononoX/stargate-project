//! uses: bound, suns, made/blocks, made/globe

// The sun in the eye (draw/src/shafts.rs): what its two passes are told.
struct Shafts {
  // Where the sun falls on the window, 0 to 1 each way, its first row the lowest; the window's width over its height; how many window heights a radian is.
  sun: vec2f,
  aspect: f32,
  per_rad: f32,
  // Its light through what stands before it: its colour, as strong as it is laid; 1 where it is.
  colour: vec3f,
  on: f32,
  // The view's size, points.
  window: vec2f,
  // How much of the glow's picture is laid over the view (glow.rs); 0: none.
  glows: f32,
  pad: f32,
  // Each sun's glare in the eye, as the frame told it (`glareAt`: the first the sun's, held to how much of it is seen; the other suns' after); 1 where any is.
  glare: vec4f,
  suns: array<vec4f, 2>,
}
@group(3) @binding(46) var<uniform> shafts: Shafts;
// Its light spread toward it, at a quarter of the size (pass/rays.wgsl, pass/raysLight.wgsl).
@group(3) @binding(48) var u_shafts: texture_2d<f32>;

// (`k`: which of the suns. With the suns as they truly are, in rays and held as `sunVeil_` has it.)
fn glareFrom_(k: i32, d: vec3f, way: vec3f, light: vec3f) -> vec3f {
  let off = max(0.3, degrees(acos(clamp(dot(d, way), -1.0, 1.0))));
  let g = light * (10.0 / (off * off * off) + 0.6 / (off * off));
  if (!sunsTold_()) { return g; }
  let px = degrees(2.0 * length(fr.u_way[1]) / shafts.window.y);
  return g * sunVeil_(k, d, way, off, dot(g, vec3f(0.2126, 0.7152, 0.0722)), normalize(fr.u_way[0]), normalize(fr.u_way[1]), px);
}
// What is laid over the view there, as `asSeen` gives it: its glare, the light scattered in the eye itself, so over all that is before it alike, at each
// point by its own way (the frame's `glareAt`, which the passes before are told as none: worked out at a thing's corners it was spread over each of its
// triangles, a leaf's card lit whole where a corner was near the sun); then its light through what stands before it, told as it is shown over black.
fn sunInEye_(uv: vec2f) -> vec3f {
  var g = vec3f(0.0);
  if (shafts.glare.w > 0.5) {
    let d = normalize(fr.u_way * vec3f(uv * 2.0 - 1.0, 1.0));
    g = glareFrom_(0, d, fr.u_glareWay, shafts.glare.xyz);
    for (var i = 0; i < min(fr.u_sunCount, 2); i++) {
      g += glareFrom_(i + 1, d, fr.u_suns[i].xyz, shafts.suns[i].xyz);
    }
    g = whitened_(asSeen(g));
  }
  var s = vec3f(0.0);
  if (shafts.on > 0.5) {
    s = beamsHeld_(paintedOn(min(vec3f(1.0), textureSampleLevel(u_shafts, held, uv, 0.0).r * whitened_(shafts.colour))), normalize(fr.u_way * vec3f(uv * 2.0 - 1.0, 1.0)));
  }
  return lightOver(g, s);
}
