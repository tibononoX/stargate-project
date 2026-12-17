//! uses: made/pass_air

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  gl_FragCoord = at;
  main_();
  return o;
}
