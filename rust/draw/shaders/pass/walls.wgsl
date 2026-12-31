//! uses: piece, made/pass_colour, walls, walls_far

// The paint of the walls of rock in view, and of the ground past the rings (walls.wgsl), just before the land's light reads it: one tile in nine is painted anew at each frame, by the land's own program; the others
// are kept (pass/walls_kept.wgsl).
var<private> gl_FragCoord: vec4f;
const NEW_COAT_: f32 = 0.3;

@fragment
fn pixels(@builtin(position) at: vec4f) -> Laid {
  gl_FragCoord = at;
  main_();
  let p: vec2i = vec2i(at.xy);
  let ahead: f32 = NEAREST_ / max(textureLoad(u_onceDepth, p, 0), 1e-30);
  var laid: Laid = Laid(wall0_, vec4f(wall1_.xy, aheadTold_(ahead)), wall2_, wall3_);
  // (Standing still, a new coat laid thin over the last: each is painted a hair aside from it, within its pixel, and one alone, held nine frames, came out harsher than the
  // paint of every frame smoothed. Nine, so that all sixteen of those places come in turn: smooth.rs PLACES.)
  let was: vec3f = wallWas_(at.xy, ahead, vec2f(textureDimensions(u_wallsWere)));
  let old: vec4f = textureLoad(u_wallsWere, p, 2, 0);
  let told: vec4f = textureLoad(u_wallsWere, p, 1, 0);
  if (wall2_.z > 0.9 && old.z > 0.9 && was.z > 0.0 && all(abs(was.xy - at.xy) < vec2f(0.01)) && abs(aheadOf_(told.zw) - was.z) < 0.02 * ahead) {
    laid.a = mix(textureLoad(u_wallsWere, p, 0, 0), laid.a, NEW_COAT_);
    laid.b = vec4f(mix(told.xy, laid.b.xy, NEW_COAT_), laid.b.zw);
    laid.c = vec4f(mix(old.xy, laid.c.xy, NEW_COAT_), 1.0, mix(old.w, laid.c.w, NEW_COAT_));
    laid.d = mix(textureLoad(u_wallsWere, p, 3, 0), laid.d, NEW_COAT_);
  }
  return laid;
}
