//! uses: piece, made/pass_colour, walls, walls_far

// The paint of the walls of rock in view (walls.wgsl), just before the land's light reads it: one tile in eight is painted anew at each frame, by the land's own program; the others
// are kept (pass/walls_kept.wgsl).
var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(@builtin(position) at: vec4f) -> Laid {
  gl_FragCoord = at;
  main_();
  return Laid(wall0_, vec4f(wall1_.xy, aheadTold_(NEAREST_ / max(textureLoad(u_onceDepth, vec2i(at.xy), 0), 1e-30))), wall2_);
}
