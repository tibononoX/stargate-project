//! uses: bound, made/pass_maker, made/pieces, pass/make

@fragment
fn pixels(@builtin(position) at: vec4f) {
  let p: vec2i = vec2i(at.xy);
  made_(p, 2);
  making[makingAt_(p, SLOPES_, 10203)] = o;
}
