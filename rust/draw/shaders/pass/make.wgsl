//! uses: bound, made/pass_maker, made/pieces

// A piece of land made, in three steps: its heights, its own and its parent's (make_heights); its heights at twice its resolution, with its rivers (make_fine); its slopes
// from those (make_slopes). Into `making`, from where it is copied to its slot. Each step is drawn, a square as many pixels wide as it has points, whose colour nobody
// keeps: run (`dispatch`), each piece of a step waited for the one before it to be written, though none reads another's.
var<private> gl_FragCoord: vec4f;
var<private> step_: i32;

fn made_(at: vec2i, step: i32) {
  step_ = step;
  gl_FragCoord = vec4f(vec2f(at + fr.u_making) + 0.5, 0.0, 1.0);
  main_();
}
