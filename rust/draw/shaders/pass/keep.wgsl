// The frame as it was smoothed, kept for the next one.
@group(3) @binding(1) var u_smoothed: texture_2d<f32>;

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  return textureLoad(u_smoothed, vec2i(at.xy), 0);
}
