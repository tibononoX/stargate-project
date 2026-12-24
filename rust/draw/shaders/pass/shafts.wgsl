//! uses: bound, shafts

// The sun in the eye, laid over the view once all is drawn, today's end (screen: its blend, programs.rs). (In light: pass/tone.wgsl.)
@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  return vec4f(sunInEye_(at.xy / shafts.window), 1.0);
}
