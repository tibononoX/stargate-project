//! uses: fires, tiles, made/fire, made/pass_colour

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  gl_FragCoord = at;
  fireMask_ = i32(burning[(u32(at.y) / 8u) * across() + u32(at.x) / 8u]);
  main_();
  return o;
}
