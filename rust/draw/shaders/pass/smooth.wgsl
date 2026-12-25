//! uses: bound, smoothing, made/globe

// Edges smoothed, today's end (list.rs `When::Today`): the picture shown written with what is kept for the next frame, in the screen's numbers.
struct Smoothed { @location(0) view: vec4f, @location(1) kept: vec4f }

// The screen's numbers back to light, and light to them (made/globe.wgsl `shown`, near enough: what is no brighter than a day).
fn lightOf(c: vec3f) -> vec3f { return -log(1.0 - min(c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878), vec3f(0.98))); }
fn seenOf(x: vec3f) -> vec3f { return pow(1.0 - exp(-max(x, vec3f(0.0))), vec3f(1.0 / 2.2)); }

var<private> gl_FragCoord: vec4f;

// (What is shown takes its noise here, not what is kept: put in before the frames are averaged, it was averaged away as one looked round, and a soft sky came out in bands
// (the owner, 2026-12-25). Standing still nothing moves by it: a whole step of the screen, and under half a step more.)
@fragment
fn pixels(@builtin(position) at: vec4f) -> Smoothed {
  gl_FragCoord = at;
  let kept = vec4f(smoothed(at), 1.0);
  if (fr.u_seaWaves.w > 0.0) {
    let size = vec2f(textureDimensions(u_onceColor));
    // (Not in what is kept for the next frame.)
    return Smoothed(vec4f(noised(seenOf(throughWater(lightOf(kept.rgb), deep(vec2i(at.xy), vec2i(size) - 1), 2.0 * at.xy / size - 1.0))), 1.0), kept);
  }
  return Smoothed(vec4f(noised(kept.rgb), 1.0), kept);
}
