//! uses: made/blocks

// What presses down what grows (draw/src/pressed.rs): the ships that stand or hover low near the eye, and the places they lay in. Each: where its foot is on the chart, which layer of the soles is
// its (the next is it with its way in open); its own three ways there, port, up and nose, and with them how far its way in is open, how much is left of its print (2: it is there itself), how far it
// reaches, m; its sole's first place in its own frame, how many places a metre. All of them lie round one place, so far.
struct Press { at: vec4f, port: vec4f, up: vec4f, nose: vec4f, sole: vec4f }
struct Presses { round: vec4f, many: vec4f, each: array<Press, 16> }
@group(3) @binding(150) var<uniform> presses_: Presses;
const SOLE_: vec2f = vec2f(128.0, 256.0);

// Where a place is on the sole of one of them, in its own places.
fn onSole_(p: Press, off: vec3f) -> vec2f {
  return (vec2f(dot(p.port.xyz, off), dot(p.nose.xyz, off)) - p.sole.xy) * p.sole.z;
}
// Whether any of them may press what grows there.
fn nearPress_(at: vec3f) -> bool {
  if (presses_.many.x < 0.5 || distance(at.xz, presses_.round.xy) > presses_.round.z) { return false; }
  for (var k: i32 = 0; k < i32(presses_.many.x); k++) {
    let off: vec3f = at - presses_.each[k].at.xyz;
    if (dot(off.xz, off.xz) > presses_.each[k].nose.w * presses_.each[k].nose.w) { continue; }
    let on: vec2f = onSole_(presses_.each[k], off);
    if (all(on >= vec2f(0.0)) && all(on < SOLE_)) { return true; }
  }
  return false;
}
