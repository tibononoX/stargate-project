//! uses: bound, smoothing

// Edges smoothed in light (smoothing.wgsl): what the last pass shows and the next frame goes on with, as `evened` has it; and how much of each pixel is open sky.
@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  return smoothed(at);
}
