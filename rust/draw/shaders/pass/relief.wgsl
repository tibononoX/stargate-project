//! uses: made/pass_relief

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) u32 {
  gl_FragCoord = at;
  main_();
  return o;
}
