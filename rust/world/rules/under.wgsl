//! uses: made/pass_under

// Then the lower storey's: under a crown or in a gap, as each may, none too near another that comes before.
var<private> gl_FragCoord: vec4f;
fn underCell(a: i32, b: i32) {
  gl_FragCoord = vec4f(f32(a) + 0.5, f32(b) + 0.5, 0.0, 1.0);
  main_();
}
