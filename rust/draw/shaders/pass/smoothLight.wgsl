//! uses: bound, smoothing

// Edges smoothed in light (list.rs `When::NewLight`): what the last pass shows and the next frame goes on with, as `evened` has it.
@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  return vec4f(smoothed(at), 1.0);
}
