//! uses: made/pass_aurora

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(@builtin(position) at: vec4f, @location(0) window: vec2f) -> @location(0) vec4f {
  gl_FragCoord = at;
  v_at = window;
  main_();
  return o;
}
