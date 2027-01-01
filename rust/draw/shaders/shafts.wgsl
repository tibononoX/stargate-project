//! uses: bound, suns, halo, made/blocks, made/globe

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
  // How high the middle of the open gate's water stands, m; 0: none is drawn.
  pool: f32,
  // Each sun's glare in the eye, as the frame told it (`glareAt`: the first the sun's, held to how much of it is seen; the other suns' after); 1 where any is, or any's own out in space (halo.wgsl).
  glare: vec4f,
  suns: array<vec4f, 2>,
  // How much the range of light is squeezed (squeeze.wgsl): 1, as the game has it; 0: not.
  squeeze: f32,
}
@group(3) @binding(46) var<uniform> shafts: Shafts;
// Its light spread toward it, at a quarter of the size (pass/rays.wgsl).
@group(3) @binding(48) var u_shafts: texture_2d<f32>;

// 0 where one looks at the open gate's water, 1 round it: no light of the sun's comes through it, however white its own glints are (they were
// gathered into a ball where the sun stood behind it: 2026-12-25). Its disc as `pass_sheet_corners` lays it, 2.6005 m wide each way, across z = 0.
fn offPool_(uv: vec2f) -> f32 {
  if (shafts.pool <= 0.0) { return 1.0; }
  let d = fr.u_way * vec3f(uv * 2.0 - 1.0, 1.0) * vec3f(1.0, 1.0, -1.0);
  let far = -fr.u_eyeAt.z / select(d.z, 1e-6, abs(d.z) < 1e-6);
  let at = fr.u_eyeAt.xy + far * d.xy - vec2f(0.0, shafts.pool);
  return select(1.0, 0.0, far > 0.0 && dot(at, at) < 2.6005 * 2.6005);
}
// (`k`: which of the suns; in rays and held as `sunVeil_` has it.)
fn glareFrom_(k: i32, d: vec3f, way: vec3f, light: vec3f) -> vec3f {
  let far_ = degrees(acos(clamp(dot(d, way), -1.0, 1.0)));
  let off = max(0.3, far_);
  // (Its middle is as flat and round as a sun: with but the top of one over the world's edge it drew a whole one there, over the ground too; the owner, 2026-12-29: "it
  // shouldn't be round as only the top of the sun is above the horizon". It is a soft light round what is seen then, the disc's own shape left to be seen.)
  let soft_ = mix(off, length(vec2f(far_, 1.0)), suns_.sun[k].askew_rest.w);
  let g = light * (10.0 / (soft_ * soft_ * soft_) + 0.6 / (soft_ * soft_));
  let px = degrees(2.0 * length(fr.u_way[1]) / shafts.window.y);
  return g * sunVeil_(k, d, way, off, dot(g, vec3f(0.2126, 0.7152, 0.0722)), normalize(fr.u_way[0]), normalize(fr.u_way[1]), px);
}
// How much of a sun's own glare is seen through what covers a windshield, by that power of how much it leaves clear.
const THROUGH_DIRT_ = 0.8;
// Where a sun's own halo in space ends, as shown: a step of a screen's 255, so nothing past it; and from where on it is whole.
const HALO_ENDS_ = vec2f(0.0003, 0.001);
// What is laid over the view there, as `asSeen` gives it: its glare, the light scattered in the eye itself, so over all that is before it alike, at each
// point by its own way (the frame's `glareAt`, which the passes before are told as none: worked out at a thing's corners it was spread over each of its
// triangles, a leaf's card lit whole where a corner was near the sun); then its light through what stands before it, told as it is shown over black.
// `open`: how much of the pixel nothing solid covers (`openThere_`, smoothing.wgsl): a sun's own halo in space lies behind a ship's frame, the land, a world or a moon before it.
fn sunInEye_(uv: vec2f, clear: vec3f, open: f32) -> vec3f {
  var g = vec3f(0.0);
  if (shafts.glare.w > 0.5) {
    let d = normalize(fr.u_way * vec3f(uv * 2.0 - 1.0, 1.0));
    g = glareFrom_(0, d, fr.u_glareWay, shafts.glare.xyz);
    for (var i = 0; i < min(fr.u_sunCount, 2); i++) {
      g += glareFrom_(i + 1, d, suns_.sun[i + 1].seen.xyz, shafts.suns[i].xyz);
    }
    g = whitened_(asSeen(g));
    // (Dirt, moss and frost on a windshield, before a sun, hold its own: `clear`, how much of its light they leave.)
    if (open > 0.0) {
      var halo = vec3f(0.0);
      for (var k = 0; k <= min(fr.u_sunCount, 2); k++) { halo += pow(clear[k], THROUGH_DIRT_) * sunHalo_(k, d); }
      // (Its end is a fade: cut off where it is still three steps of a screen's 255, it had an edge, a faint disc on the black round every star.)
      let shows = smoothstep(HALO_ENDS_.x, HALO_ENDS_.y, max(halo.r, max(halo.g, halo.b)));
      if (shows > 0.0) { g += open * shows * worldsLeave_(d, 2.0 * length(fr.u_way[1]) / shafts.window.y) * halo; }
    }
  }
  var s = vec3f(0.0);
  if (shafts.on > 0.5) {
    s = beamsHeld_(paintedOn(min(vec3f(1.0), textureSampleLevel(u_shafts, held, uv, 0.0).r * whitened_(shafts.colour))), normalize(fr.u_way * vec3f(uv * 2.0 - 1.0, 1.0)));
  }
  return g + s;
}
