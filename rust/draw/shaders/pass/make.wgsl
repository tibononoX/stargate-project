//! uses: bound, made/pass_maker, made/pieces

// A piece of land made, in three steps: its heights, its own and its parent's; its heights at twice its resolution, with its rivers; its slopes from those.
// Into `making`, from where it is copied to its slot.
var<private> gl_FragCoord: vec4f;
var<private> step_: i32;

fn made_(at: vec3u, side: i32, step: i32) -> bool {
  if (any(vec2i(at.xy) >= vec2i(side))) { return false; }
  step_ = step;
  gl_FragCoord = vec4f(vec2f(vec2i(at.xy) + fr.u_making) + 0.5, 0.0, 1.0);
  main_();
  return true;
}
@compute @workgroup_size(8, 8)
fn heights(@builtin(global_invocation_id) at: vec3u) {
  if (made_(at, HEIGHTS_, 0)) { making[makingAt_(vec2i(at.xy), HEIGHTS_, 0)] = o; }
}
@compute @workgroup_size(8, 8)
fn fine(@builtin(global_invocation_id) at: vec3u) {
  if (made_(at, FINE_, 1)) {
    making[makingAt_(vec2i(at.xy), FINE_, 1225)] = o;
    making[makingAt_(vec2i(at.xy), FINE_, 5714)] = rivers_;
  }
}
@compute @workgroup_size(8, 8)
fn slopes(@builtin(global_invocation_id) at: vec3u) {
  if (made_(at, SLOPES_, 2)) { making[makingAt_(vec2i(at.xy), SLOPES_, 10203)] = o; }
}
