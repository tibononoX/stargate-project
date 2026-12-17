//! uses: made/pass_grown

// What may grow or lie in a cell, as its land, its climate and its covers have it: four whole numbers (`o`), the last 0 where nothing does.
var<private> gl_FragCoord: vec4f;
fn grownCell(a: i32, b: i32) {
  gl_FragCoord = vec4f(f32(a) + 0.5, f32(b) + 0.5, 0.0, 1.0);
  main_();
}
