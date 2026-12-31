//! uses: bound, made/pass_maker, made/pieces, pass/make

@fragment
fn pixels(@builtin(position) at: vec4f) {
  let p: vec2i = vec2i(at.xy);
  made_(p, 0);
  making[makingAt_(p, HEIGHTS_, 0)] = o;
}
