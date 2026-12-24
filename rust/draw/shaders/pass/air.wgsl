//! uses: made/pass_air

var<private> gl_FragCoord: vec4f;

// The air before the far land, by the way round, how far and how high: its light, and what it lets through. Both come of one sum along the way, so
// both are drawn at once, each its own layer (one under the other in one picture, as today's, it was summed twice: 0.2 ms).
struct Air {
  @location(0) light: vec4f,
  @location(1) through: vec4f,
}
@fragment
fn pixels(@builtin(position) at: vec4f) -> Air {
  gl_FragCoord = at;
  main_();
  return Air(o, lets_);
}
