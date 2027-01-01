//! uses: bound, made/pass_maker, made/pieces, pass/make

@fragment
fn pixels(@builtin(position) at: vec4f) {
  let p: vec2i = vec2i(at.xy);
  made_(p, 1);
  making[makingAt_(p, FINE_, 1225)] = o;
  making[makingAt_(p, FINE_, 5714)] = rivers_;
}
