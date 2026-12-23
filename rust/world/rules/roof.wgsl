//! uses: made/pass_roof

// Of the roof's trees, those none that comes before crowds; the lower storey's left as they are.
var<private> gl_FragCoord: vec4f;
fn roofCell(a: i32, b: i32) {
  gl_FragCoord = vec4f(f32(a) + 0.5, f32(b) + 0.5, 0.0, 1.0);
  main_();
}
