//! uses: made/ring_paint

// The near ground painted from straight above, a tile of 512 points at a time, into the rings kept round whoever walks (draw/src/rings.rs).
var<private> gl_FragCoord: vec4f;

struct Kept { @location(0) colour: vec4f, @location(1) shape: vec4f, @location(2) more: vec4f }

@fragment
fn pixels(@builtin(position) at: vec4f) -> Kept {
  // (What `pack` laid for its tile is read by its place in that tile.)
  gl_FragCoord = vec4f(at.xy - 512.0 * floor(at.xy / 512.0), at.zw);
  main_();
  return Kept(ring0, ring1, ring2);
}
