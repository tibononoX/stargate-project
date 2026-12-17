//! uses: made/pass_lies

// Of what may lie big in a block's cells, what is clear of every tree's place and of its like that comes before.
var<private> gl_FragCoord: vec4f;
fn liesCell(a: i32, b: i32) {
  gl_FragCoord = vec4f(f32(a) + 0.5, f32(b) + 0.5, 0.0, 1.0);
  main_();
}
