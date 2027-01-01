//! uses: bound, near_there, smoothing_told

// The depth at the window's size, where the frame is drawn at fewer points: what is laid over the view goes by it, behind the cockpit's frame (list.rs, `near`).
@group(3) @binding(1) var u_view: texture_2d<f32>;

@fragment
fn pixels(@builtin(position) at: vec4f) -> @builtin(frag_depth) f32 {
  return nearThere_(vec2i(at.xy), vec2i(textureDimensions(u_view)));
}
