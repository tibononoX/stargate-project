//! uses: made/pass_classify

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(@builtin(position) at: vec4f) {
  gl_FragCoord = at;
  main_();
}
